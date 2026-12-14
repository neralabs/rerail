//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ib8d64d8da8a8de81(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v304: u64;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v312: u64;
	let mut v314: u64;
	let mut v315: u64;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v337: u64;
	let mut v339: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v355: bool;
	let mut v411: u64;
	let mut v413: u64;
	let mut v414: u32;
	let mut v415: bool;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v167: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v423: bool;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v370: u64;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v375: R<2>;
	let mut v426: R<2>;
	let mut v204: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v387: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v448: R<4>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v459: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v408: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v500: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v508: bool;
	let mut v565: u64;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v576: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v286: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v579: R<4>;
	let mut v580: u64;
	let mut v581: u64;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v577: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v594: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v612: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v680: bool;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v687: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: bool;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v695: R<4>;
	let mut v696: u64;
	let mut v697: u64;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v706: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v721: bool;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v837: R<2>;
	let mut v838: u32;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v735: u64;
	let mut v736: u64;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v746: R<2>;
	let mut v747: u32;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v842: bool;
	let mut v751: bool;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v860: R<2>;
	let mut v769: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: bool;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v873: R<2>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v785: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v790: R<2>;
	let mut v792: R<2>;
	let mut v795: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: bool;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v823: R<2>;
	let mut v826: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v920: u32;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v832: u32;
	'b3: {
		v3 = k;
		v18 = 0u32;
		v35 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i05ad92b8f2721b41(cx, fp.wrapping_add(39424), v3[0], v3[1], v35, v43[0], v43[1]);
		if a6 {
			v46 = add_r(a2, splat(8u32 as u32));
			v49 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v3, v46), 1);
			v50 = sub_r(v49, splat(1u32 as u32));
			v53 = v50;
			break 'b3;
		} else {
			v53 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v55 = ceq_r(v44, splat(4294967295u32 as u32));
		v56 = and_r(v3, v55);
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			'b11: {
				v60 = add_r(a2, splat(12u32 as u32));
				v62 = add64(splat64(v37 as u64), cat_w(v60, R([vdupq_n_u32(0); 2])));
				v63 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v60), 1);
				v67 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v68, v60), 1);
						v76 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v77 = v39.wrapping_add(324u64);
						v78 = (((v77 as u64)) as *const u32).read_unaligned();
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v78 as u32), a1), splat(2u32 as u32))));
						v85 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v68, v82), 1);
						v87 = i9eb6c95c85e1876d(cx, fp.wrapping_add(39424), v68[0], v68[1], a0, a1[0], a1[1], v44[0], v44[1], v76[0], v76[1], v85[0], v85[1]);
						v88 = a0.wrapping_add(200u64);
						v89 = i86241acc8073d2db(cx, fp.wrapping_add(39424), v68[0], v68[1], v35, v88, v44[0], v44[1]);
						v91 = ceq_r(v87, splat(4294967295u32 as u32));
						v92 = and_r(v68, v91);
						v93 = any(&v92);
						if v93 {
							'b17: {
								v103 = cne_r(v89, splat(4294967295u32 as u32));
								v104 = and_r(v92, v103);
								v105 = bic_r(v92, v103);
								v106 = any(&v104);
								if v106 {
									v114 = i322742244a04cf16(cx, fp.wrapping_add(39424), v104[0], v104[1], a0, a1[0], a1[1], a2[0], a2[1], v89[0], v89[1], a3, a4, a5[0], a5[1], 0u32);
									v117 = v114;
									break 'b17;
								} else {
									v117 = splat(v18 as u32);
									break 'b17;
								}
							}
							v119 = bsl_r(v92, bsl_r(v105, splat(0u32 as u32), v117), splat(0u32 as u32));
							v120 = orr_r(v56, v92);
							(v109, v110) = (v120, v119);
							break 'b14;
						} else {
							(v109, v110) = (v56, splat(0u32 as u32));
							break 'b14;
						}
					}
					v111 = bic_r(v68, v109);
					v112 = any(&v111);
					if v112 {
						v122 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v111, v60), 1);
						v125 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v122.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v132 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v111, v129), 1);
						v133 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v125, v133);
						v136 = and_r(v111, v135);
						v137 = bsl_r(v136, splat(0u32 as u32), v110);
						v138 = orr_r(v109, v136);
						v139 = bic_r(v111, v138);
						v140 = any(&v139);
						if v140 {
							'b34: {
								v143 = v125;
								v144 = and_r(v139, v143);
								v145 = bic_r(v139, v143);
								v146 = any(&v144);
								if v146 {
									v149 = v133;
									v150 = bic_r(v144, v149);
									v151 = any(&v150);
									if v151 {
										v165 = fla((fp as u64).wrapping_add(45312), 80);
										v166 = (fp as u64).wrapping_add(45312);
										v167 = (fp as u64).wrapping_add(57344);
										ifb83bfaadca1cf06(cx, fp.wrapping_add(48640), v150[0], v150[1], a0, v132[0], v132[1], v166.wrapping_sub(v167));
										v171 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v172 = bsl_r(v150, v171, splat(0u32 as u32));
										v154 = v172;
										break 'b34;
									} else {
										v154 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v154 = splat(v18 as u32);
									break 'b34;
								}
							}
							'b45: {
								v155 = bsl_r(v145, splat(0u32 as u32), v154);
								v156 = i86241acc8073d2db(cx, fp.wrapping_add(39424), v139[0], v139[1], v35, v88, v44[0], v44[1]);
								v157 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v139, v60), 1);
								v160 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v139, v161);
								v163 = any(&v162);
								if v163 {
									v175 = (((v77 as u64)) as *const u32).read_unaligned();
									v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), a1), splat(2u32 as u32))));
									v182 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v162, v179), 1);
									v185 = bsl_r(v162, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v160);
									v188 = v185;
									break 'b45;
								} else {
									v188 = v160;
									break 'b45;
								}
							}
							v189 = fla((fp as u64).wrapping_add(13568), 384);
							v190 = fla((fp as u64).wrapping_add(25856), 384);
							v191 = (fp as u64).wrapping_add(25856);
							v192 = (fp as u64).wrapping_add(75776);
							i15969cefc38dd5dc(cx, fp.wrapping_add(39424), v139[0], v139[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v87[0], v87[1], v191.wrapping_sub(v192));
							cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v139, 384);
							{ let c0: R<4> = splat64(a0 as u64); i8e630ae540965135(cx, fp.wrapping_add(39424), v139[0], v139[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v189[0], v189[1], v189[2], v189[3], a2[0], a2[1], v44[0], v44[1], v156[0], v156[1]) };
							v197 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v139[0], v139[1], v189[0], v189[1], v189[2], v189[3]);
							(v199, v200, v201, v202, v203) = (v139, v197, v138, splat(0u32 as u32), v137);
							'l50: loop {
								'b62: {
									v204 = any(&v199);
									if v204 {
										v213 = cne_r(v200, splat(4294967295u32 as u32));
										v214 = and_r(v199, v213);
										v215 = any(&v214);
										if v215 {
											'b77: {
												v218 = and_r(v214, v143);
												v219 = any(&v218);
												if v219 {
													'b83: {
														v222 = cge_r(v200, v155);
														v223 = v222;
														v224 = bic_r(v218, v223);
														v225 = any(&v224);
														if v225 {
															v235 = i31f5f3c5adacb548(cx, fp.wrapping_add(39424), v224[0], v224[1], a0, v132[0], v132[1], v200[0], v200[1]);
															v237 = bsl_r(v224, ceq_r(v235, R([vdupq_n_u32(0); 2])), v222);
															v240 = v237;
															break 'b83;
														} else {
															v240 = v222;
															break 'b83;
														}
													}
													v241 = bsl_r(v218, v240, v125);
													v228 = v241;
													break 'b77;
												} else {
													v228 = v125;
													break 'b77;
												}
											}
											'b92: {
												v229 = v228;
												v230 = and_r(v214, v229);
												v231 = bic_r(v214, v230);
												v232 = bic_r(v231, v201);
												v233 = any(&v232);
												if v233 {
													v243 = { let c0: R<2> = splat(4294967295u32 as u32); i17070769053446ad(cx, fp.wrapping_add(50688), v232[0], v232[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v87[0], v87[1], v200[0], v200[1], c0[0], c0[1]) };
													v245 = ceq_r(v243, R([vdupq_n_u32(0); 2]));
													v246 = and_r(v232, v245);
													v247 = orr_r(v230, v246);
													v248 = bic_r(v232, v247);
													v249 = bic_r(v248, v201);
													v250 = any(&v249);
													if v250 {
														'b107: {
															v259 = cne_r(v156, splat(4294967295u32 as u32));
															v260 = v259;
															v261 = and_r(v249, v260);
															v262 = any(&v261);
															if v262 {
																v265 = i79f5e5b98a8ce6a0(cx, fp.wrapping_add(39424), v261[0], v261[1], a0, v35, v88, v44[0], v44[1], v156[0], v156[1], v87[0], v87[1], v200[0], v200[1], v188[0], v188[1]);
																v267 = bsl_r(v261, ceq_r(v265, R([vdupq_n_u32(0); 2])), v259);
																v270 = v267;
																break 'b107;
															} else {
																v270 = v259;
																break 'b107;
															}
														}
														v271 = v270;
														v272 = and_r(v249, v271);
														v273 = orr_r(v247, v272);
														v274 = bic_r(v249, v273);
														v275 = bic_r(v274, v201);
														v276 = any(&v275);
														if v276 {
															v278 = { let c0: R<2> = splat((1i64 as i32) as u32); idf30e65690ece755(cx, fp.wrapping_add(39424), v275[0], v275[1], a0, a1[0], a1[1], a2[0], a2[1], v200[0], v200[1], c0[0], c0[1], a4, a5[0], a5[1], v202[0], v202[1]) };
															v279 = bsl_r(v275, v278, v202);
															if a3 {
																v282 = bsl_r(v275, v278, v203);
																v283 = orr_r(v201, v275);
																(v253, v254, v255) = (v283, v279, v282);
																break 'b92;
															} else {
																(v253, v254, v255) = (v201, v279, v203);
																break 'b92;
															}
														} else {
															(v253, v254, v255) = (v201, v202, v203);
															break 'b92;
														}
													} else {
														(v253, v254, v255) = (v201, v202, v203);
														break 'b92;
													}
												} else {
													(v253, v254, v255) = (v201, v202, v203);
													break 'b92;
												}
											}
											v256 = bic_r(v214, v253);
											v257 = any(&v256);
											if v257 {
												v286 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v256[0], v256[1], v189[0], v189[1], v189[2], v189[3]);
												(v199, v200, v201, v202, v203) = (v256, v286, v253, v254, v255);
												continue 'l50;
											} else {
												(v206, v207, v208) = (v253, v254, v255);
												break 'b62;
											}
										} else {
											(v206, v207, v208) = (v201, v202, v203);
											break 'b62;
										}
									} else {
										(v206, v207, v208) = (v201, v202, v203);
										break 'b62;
									}
								}
								v209 = bic_r(v139, v206);
								v210 = any(&v209);
								if v210 {
									'b86: {
										v290 = cne_r(v156, splat(4294967295u32 as u32));
										v291 = and_r(v209, v290);
										v292 = bic_r(v209, v290);
										v293 = any(&v291);
										if v293 {
											v296 = ia4fcbe91b5d203a5(cx, fp.wrapping_add(39424), v291[0], v291[1], a0, a1[0], a1[1], a2[0], a2[1], v156[0], v156[1], a3, a4, a5[0], a5[1], v207[0], v207[1]);
											v299 = v296;
											break 'b86;
										} else {
											v299 = splat(v18 as u32);
											break 'b86;
										}
									}
									v301 = bsl_r(v209, bsl_r(v292, v207, v299), v208);
									v302 = orr_r(v206, v209);
									(v96, v97, v98) = (v302, v301, v207);
									break 'b11;
								} else {
									(v96, v97, v98) = (v206, v208, v207);
									break 'b11;
								}
							}
						} else {
							(v96, v97, v98) = (v138, v137, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v96, v97, v98) = (v109, v110, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v96, v97, v98) = (v56, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v99 = bic_r(v57, v96);
			v100 = any(&v99);
			if v100 {
				'b26: {
					v304 = a0.wrapping_add(200u64);
					v305 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(39424), v99[0], v99[1], v35, v304, v44[0], v44[1]);
					v307 = cne_r(v305, splat(4294967295u32 as u32));
					v308 = and_r(v99, v307);
					v309 = any(&v308);
					if v309 {
						v312 = (fp as u64).wrapping_add(39424);
						core::ptr::copy((v304 as u64) as *const u8, (v312 as u64) as *mut u8, 56);
						v314 = (fp as u64).wrapping_add(39432);
						v315 = (((v314 as u64)) as *const u64).read_unaligned();
						v317 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v305));
						v320 = ldg_u32_o((0u64.wrapping_add((v315 as u64))) as *const u8, ix_on(v308, v317), 1);
						v321 = i737ba284632ba81a(cx, fp.wrapping_add(39424), v308[0], v308[1], v304, v305[0], v305[1]);
						v323 = cge_r(v320, v321);
						v324 = and_r(v308, v323);
						v325 = bsl_r(v324, splat(0u32 as u32), v97);
						v326 = orr_r(v96, v324);
						v327 = bic_r(v308, v326);
						v328 = any(&v327);
						if v328 {
							v337 = (fp as u64).wrapping_add(45056);
							core::ptr::copy((v304 as u64) as *const u8, (v337 as u64) as *mut u8, 56);
							v339 = (((v337 as u64)) as *const u64).read_unaligned();
							v340 = (fp as u64).wrapping_add(45088);
							v341 = (((v340 as u64)) as *const u32).read_unaligned();
							v342 = add_r(splat(v341 as u32), v305);
							v346 = ldg_u32_o((0u64.wrapping_add((v339 as u64))) as *const u8, ix_on(v327, v342), 4);
							v347 = if29bf7ac1a461212(cx, fp.wrapping_add(47616), v327[0], v327[1], a0, v346[0], v346[1]);
							(v350, v351, v352, v353, v354) = (v327, v320, v326, v98, v325);
							'l29: loop {
								'b43: {
									v355 = any(&v350);
									if v355 {
										v365 = clt_r(v351, v321);
										v366 = and_r(v350, v365);
										v367 = any(&v366);
										if v367 {
											'b51: {
												v370 = i8de33ad058794304(cx, fp.wrapping_add(39424), v366[0], v366[1], a0);
												if ((v370 != 0u64)) {
													{ let b = bits(&v366); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v370.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b51;
												} else {
													break 'b51;
												}
											}
											'b65: {
												v378 = { let c0: R<4> = splat64(a0 as u64); i10f57ebe734ee3be(cx, fp.wrapping_add(39424), v366[0], v366[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v347[0], v347[1], v347[2], v347[3], v351[0], v351[1]) };
												v380 = ceq_r(v378, R([vdupq_n_u32(0); 2]));
												v381 = and_r(v366, v380);
												v382 = bic_r(v366, v381);
												v383 = bic_r(v382, v352);
												v384 = any(&v383);
												if v384 {
													v387 = lda_u64(add64(v347, splat64(600u64 as u64)), v383);
													v393 = lda_u32(add64(v347, add64(v387, mul64(splat64(4u64 as u64), cat_w(v351, R([vdupq_n_u32(0); 2]))))), v383);
													v394 = idf30e65690ece755(cx, fp.wrapping_add(39424), v383[0], v383[1], a0, a1[0], a1[1], a2[0], a2[1], v351[0], v351[1], v393[0], v393[1], a4, a5[0], a5[1], v353[0], v353[1]);
													v395 = bsl_r(v383, v394, v353);
													if a3 {
														v404 = bsl_r(v383, v394, v354);
														v405 = orr_r(v352, v383);
														(v398, v399, v400) = (v405, v395, v404);
														break 'b65;
													} else {
														(v398, v399, v400) = (v352, v395, v354);
														break 'b65;
													}
												} else {
													(v398, v399, v400) = (v352, v353, v354);
													break 'b65;
												}
											}
											v401 = bic_r(v366, v398);
											v402 = any(&v401);
											if v402 {
												v408 = add_r(v351, splat(1u32 as u32));
												(v350, v351, v352, v353, v354) = (v401, v408, v398, v399, v400);
												continue 'l29;
											} else {
												(v357, v358, v359) = (v398, v399, v400);
												break 'b43;
											}
										} else {
											(v357, v358, v359) = (v352, v353, v354);
											break 'b43;
										}
									} else {
										(v357, v358, v359) = (v352, v353, v354);
										break 'b43;
									}
								}
								v360 = bic_r(v327, v357);
								v361 = bsl_r(v360, v358, v359);
								v362 = orr_r(v357, v360);
								(v331, v332, v333) = (v362, v361, v358);
								break 'b26;
							}
						} else {
							(v331, v332, v333) = (v326, v325, v98);
							break 'b26;
						}
					} else {
						(v331, v332, v333) = (v96, v97, v98);
						break 'b26;
					}
				}
				v334 = bic_r(v99, v331);
				v335 = any(&v334);
				if v335 {
					'b44: {
						v411 = (fp as u64).wrapping_add(39424);
						core::ptr::copy((v304 as u64) as *const u8, (v411 as u64) as *mut u8, 56);
						v413 = (fp as u64).wrapping_add(39464);
						v414 = (((v413 as u64)) as *const u32).read_unaligned();
						v415 = (v414 <= 1u32);
						if v415 {
							v423 = v415;
							break 'b44;
						} else {
							v419 = (fp as u64).wrapping_add(39468);
							v420 = (((v419 as u64)) as *const u32).read_unaligned();
							v421 = (v420 == 2u32);
							v423 = v421;
							break 'b44;
						}
					}
					if ((!v423)) {
						v426 = bsl_r(v334, splat(0u32 as u32), v332);
						v72 = v426;
						break 'b8;
					} else {
						if v335 {
							'b66: {
								v429 = mul_r(splat(8u32 as u32), v44);
								v432 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								v435 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v334, v432), 1);
								v438 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								v441 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v334, v438), 1);
								v442 = ceq_r(v435, splat(4294967295u32 as u32));
								v443 = v442;
								v444 = bic_r(v334, v443);
								v445 = any(&v444);
								if v445 {
									v448 = fla((fp as u64).wrapping_add(45312), 80);
									v449 = (fp as u64).wrapping_add(45312);
									v450 = (fp as u64).wrapping_add(57344);
									ifb83bfaadca1cf06(cx, fp.wrapping_add(48640), v444[0], v444[1], a0, v435[0], v435[1], v449.wrapping_sub(v450));
									v454 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v455 = bsl_r(v444, v454, splat(0u32 as u32));
									v458 = v455;
									break 'b66;
								} else {
									v458 = splat(0u32 as u32);
									break 'b66;
								}
							}
							'b82: {
								v459 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v334, v60), 1);
								v463 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v459.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v464 = bic_r(v334, v463);
								v466 = bsl_r(v464, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v467 = i0717ed94535b3aed(cx, fp.wrapping_add(39424), v334[0], v334[1], a0, a1[0], a1[1]);
								v468 = v466;
								v469 = ief2e172a2250b6f4(cx, fp.wrapping_add(39424), v334[0], v334[1], v304, v468[0], v468[1], v467[0], v467[1]);
								v470 = sub_r(R([vdupq_n_u32(0); 2]), v468);
								v471 = ief2e172a2250b6f4(cx, fp.wrapping_add(39424), v334[0], v334[1], v304, v470[0], v470[1], v467[0], v467[1]);
								v473 = ceq_r(v441, splat(4294967295u32 as u32));
								v474 = and_r(v334, v473);
								v475 = any(&v474);
								if v475 {
									v479 = orr_r(v442, ceq_r(v471, R([vdupq_n_u32(0); 2])));
									v480 = and_r(v474, v479);
									v481 = bsl_r(v480, splat(0u32 as u32), v332);
									v482 = orr_r(v331, v480);
									v483 = bic_r(v474, v482);
									v484 = any(&v483);
									if v484 {
										v493 = fla((fp as u64).wrapping_add(13824), 384);
										v494 = fla((fp as u64).wrapping_add(26112), 384);
										v495 = (fp as u64).wrapping_add(26112);
										v496 = (fp as u64).wrapping_add(57856);
										iff83f045f382973f(cx, fp.wrapping_add(39424), v483[0], v483[1], a0, v435[0], v435[1], v495.wrapping_sub(v496));
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v483, 384);
										v500 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v483[0], v483[1], v493[0], v493[1], v493[2], v493[3]);
										(v503, v504, v505, v506, v507) = (v483, v500, v482, v333, v481);
										'l87: loop {
											'b103: {
												v508 = any(&v503);
												if v508 {
													v518 = cne_r(v504, splat(4294967295u32 as u32));
													v519 = and_r(v503, v518);
													v520 = any(&v519);
													if v520 {
														'b113: {
															v523 = i17070769053446ad(cx, fp.wrapping_add(39424), v519[0], v519[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v435[0], v435[1], v504[0], v504[1], v53[0], v53[1]);
															v524 = ceq_r(v523, R([vdupq_n_u32(0); 2]));
															v525 = v524;
															v526 = bic_r(v519, v525);
															v527 = any(&v526);
															if v527 {
																v530 = id3dcca11b34dd02e(cx, fp.wrapping_add(39424), v526[0], v526[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v504[0], v504[1], (-1i64 as i32));
																v532 = bsl_r(v526, ceq_r(v530, R([vdupq_n_u32(0); 2])), v524);
																v535 = v532;
																break 'b113;
															} else {
																v535 = v524;
																break 'b113;
															}
														}
														'b125: {
															v536 = v535;
															v537 = and_r(v519, v536);
															v538 = bic_r(v519, v537);
															v539 = bic_r(v538, v505);
															v540 = any(&v539);
															if v540 {
																'b130: {
																	v542 = i881a79bda24c12c7(cx, fp.wrapping_add(39424), v539[0], v539[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], a6, v504[0], v504[1], v470[0], v470[1], v435[0], v435[1], a4, a5[0], a5[1], v506[0], v506[1]);
																	v543 = bsl_r(v539, v542, v506);
																	if a3 {
																		v553 = bsl_r(v539, cgt_r(v543, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v556 = v553;
																		break 'b130;
																	} else {
																		v556 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b130;
																	}
																}
																v557 = v556;
																v558 = and_r(v539, v557);
																v559 = bsl_r(v558, v543, v507);
																v560 = orr_r(v505, v558);
																(v546, v547, v548) = (v560, v543, v559);
																break 'b125;
															} else {
																(v546, v547, v548) = (v505, v506, v507);
																break 'b125;
															}
														}
														v549 = bic_r(v519, v546);
														v550 = any(&v549);
														if v550 {
															v562 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v549[0], v549[1], v493[0], v493[1], v493[2], v493[3]);
															(v503, v504, v505, v506, v507) = (v549, v562, v546, v547, v548);
															continue 'l87;
														} else {
															(v510, v511, v512) = (v546, v547, v548);
															break 'b103;
														}
													} else {
														(v510, v511, v512) = (v505, v506, v507);
														break 'b103;
													}
												} else {
													(v510, v511, v512) = (v505, v506, v507);
													break 'b103;
												}
											}
											v513 = bic_r(v483, v510);
											v514 = bsl_r(v513, v511, v512);
											v515 = orr_r(v510, v513);
											(v487, v488, v489) = (v515, v511, v514);
											break 'b82;
										}
									} else {
										(v487, v488, v489) = (v482, v333, v481);
										break 'b82;
									}
								} else {
									(v487, v488, v489) = (v331, v333, v332);
									break 'b82;
								}
							}
							v490 = bic_r(v334, v487);
							v491 = any(&v490);
							if v491 {
								'b106: {
									v565 = i8de33ad058794304(cx, fp.wrapping_add(39424), v490[0], v490[1], a0);
									v566 = v469;
									v567 = and_r(v490, v566);
									v568 = bic_r(v490, v566);
									v569 = any(&v567);
									if v569 {
										v572 = bic_r(v567, v473);
										v573 = any(&v572);
										if v573 {
											v579 = fla((fp as u64).wrapping_add(45312), 80);
											v580 = (fp as u64).wrapping_add(45312);
											v581 = (fp as u64).wrapping_add(57344);
											ifb83bfaadca1cf06(cx, fp.wrapping_add(48640), v572[0], v572[1], a0, v441[0], v441[1], v580.wrapping_sub(v581));
											v585 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v586 = bsl_r(v572, v585, splat(0u32 as u32));
											v576 = v586;
											break 'b106;
										} else {
											v576 = splat(0u32 as u32);
											break 'b106;
										}
									} else {
										v576 = splat(v18 as u32);
										break 'b106;
									}
								}
								v577 = bsl_r(v568, v458, v576);
								(v589, v590, v591, v592, v593) = (v490, v458, v487, v488, v489);
								'l110: loop {
									'b122: {
										v594 = any(&v589);
										if v594 {
											v603 = clt_r(v590, v577);
											v604 = and_r(v589, v603);
											v605 = any(&v604);
											if v605 {
												'b133: {
													if ((v565 != 0u64)) {
														{ let b = bits(&v604); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b133;
													} else {
														break 'b133;
													}
												}
												'b139: {
													v615 = i31f5f3c5adacb548(cx, fp.wrapping_add(39424), v604[0], v604[1], a0, v441[0], v441[1], v590[0], v590[1]);
													v616 = ceq_r(v615, R([vdupq_n_u32(0); 2]));
													v617 = v616;
													v618 = bic_r(v604, v617);
													v619 = any(&v618);
													if v619 {
														v621 = i17070769053446ad(cx, fp.wrapping_add(39424), v618[0], v618[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v441[0], v441[1], v590[0], v590[1], v53[0], v53[1]);
														v623 = bsl_r(v618, ceq_r(v621, R([vdupq_n_u32(0); 2])), v616);
														v626 = v623;
														break 'b139;
													} else {
														v626 = v616;
														break 'b139;
													}
												}
												'b147: {
													v627 = v626;
													v628 = bic_r(v604, v627);
													v629 = any(&v628);
													if v629 {
														v631 = id3dcca11b34dd02e(cx, fp.wrapping_add(39424), v628[0], v628[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v590[0], v590[1], (1i64 as i32));
														v633 = bsl_r(v628, ceq_r(v631, R([vdupq_n_u32(0); 2])), v626);
														v636 = v633;
														break 'b147;
													} else {
														v636 = v626;
														break 'b147;
													}
												}
												'b156: {
													v637 = v636;
													v638 = and_r(v604, v637);
													v639 = bic_r(v604, v638);
													v640 = bic_r(v639, v591);
													v641 = any(&v640);
													if v641 {
														'b161: {
															v643 = i881a79bda24c12c7(cx, fp.wrapping_add(39424), v640[0], v640[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], a6, v590[0], v590[1], v468[0], v468[1], v441[0], v441[1], a4, a5[0], a5[1], v592[0], v592[1]);
															v644 = bsl_r(v640, v643, v592);
															if a3 {
																v654 = bsl_r(v640, cgt_r(v644, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v657 = v654;
																break 'b161;
															} else {
																v657 = splat(if a3 { u32::MAX } else { 0 });
																break 'b161;
															}
														}
														v658 = v657;
														v659 = and_r(v640, v658);
														v660 = bsl_r(v659, v644, v593);
														v661 = orr_r(v591, v659);
														(v647, v648, v649) = (v661, v644, v660);
														break 'b156;
													} else {
														(v647, v648, v649) = (v591, v592, v593);
														break 'b156;
													}
												}
												v650 = bic_r(v604, v647);
												v651 = any(&v650);
												if v651 {
													v663 = add_r(v590, splat(1u32 as u32));
													(v589, v590, v591, v592, v593) = (v650, v663, v647, v648, v649);
													continue 'l110;
												} else {
													(v596, v597, v598) = (v647, v648, v649);
													break 'b122;
												}
											} else {
												(v596, v597, v598) = (v591, v592, v593);
												break 'b122;
											}
										} else {
											(v596, v597, v598) = (v591, v592, v593);
											break 'b122;
										}
									}
									v599 = bic_r(v490, v596);
									v600 = any(&v599);
									if v600 {
										v668 = orr_r(v442, ceq_r(v471, R([vdupq_n_u32(0); 2])));
										v669 = and_r(v599, v668);
										v670 = bsl_r(v669, v597, v598);
										v671 = orr_r(v596, v669);
										v672 = bic_r(v599, v671);
										v673 = any(&v672);
										if v673 {
											(v678, v679) = (v672, v441);
											'l138: loop {
												'b146: {
													v680 = any(&v678);
													if v680 {
														v687 = cne_r(v679, splat(4294967295u32 as u32));
														v690 = and_r(v687, cne_r(v679, v435));
														v691 = and_r(v678, v690);
														v692 = any(&v691);
														if v692 {
															v695 = fla((fp as u64).wrapping_add(14336), 80);
															v696 = (fp as u64).wrapping_add(14336);
															v697 = (fp as u64).wrapping_add(48128);
															ifb83bfaadca1cf06(cx, fp.wrapping_add(39424), v691[0], v691[1], a0, v679[0], v679[1], v696.wrapping_sub(v697));
															v701 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v702 = bsl_r(v691, v701, v679);
															v703 = bic_r(v691, v671);
															(v678, v679) = (v703, v702);
															continue 'l138;
														} else {
															break 'b146;
														}
													} else {
														break 'b146;
													}
												}
												'b153: {
													v683 = ceq_r(v679, v435);
													v684 = and_r(v672, v683);
													v685 = any(&v684);
													if v685 {
														v706 = bsl_r(v684, v441, v679);
														(v715, v716, v717, v718, v719, v720) = (v684, v706, splat(v18 as u32), v671, v597, v670);
														'l152: loop {
															'b166: {
																v721 = any(&v715);
																if v721 {
																	v728 = cne_r(v716, v435);
																	v729 = and_r(v715, v728);
																	v730 = any(&v729);
																	if v730 {
																		v733 = fla((fp as u64).wrapping_add(14336), 80);
																		v734 = fla((fp as u64).wrapping_add(16896), 80);
																		v735 = (fp as u64).wrapping_add(16896);
																		v736 = (fp as u64).wrapping_add(48128);
																		ifb83bfaadca1cf06(cx, fp.wrapping_add(39424), v729[0], v729[1], a0, v716[0], v716[1], v735.wrapping_sub(v736));
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v729, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v729, v741, v717);
																		v743 = ibdef143e38c1715e(cx, fp.wrapping_add(39424), v729[0], v729[1], v733[0], v733[1], v733[2], v733[3]);
																		(v746, v747, v748, v749, v750) = (v729, 0u32, v718, v719, v720);
																		'l168: loop {
																			'b178: {
																				v751 = any(&v746);
																				if v751 {
																					v760 = clt_r(splat(v747 as u32), v743);
																					v761 = and_r(v746, v760);
																					v762 = any(&v761);
																					if v762 {
																						'b184: {
																							if ((v565 != 0u64)) {
																								{ let b = bits(&v761); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v772 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v747 as u32); i9b8564ce482d98fa(cx, fp.wrapping_add(39424), v761[0], v761[1], c0[0], c0[1], c0[2], c0[3], v733[0], v733[1], v733[2], v733[3], c1[0], c1[1]) };
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v458));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								v780 = i31f5f3c5adacb548(cx, fp.wrapping_add(39424), v777[0], v777[1], a0, v742[0], v742[1], v772[0], v772[1]);
																								v782 = bsl_r(v777, ceq_r(v780, R([vdupq_n_u32(0); 2])), v775);
																								v785 = v782;
																								break 'b190;
																							} else {
																								v785 = v775;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v786 = v785;
																							v787 = bic_r(v761, v786);
																							v788 = any(&v787);
																							if v788 {
																								v790 = i17070769053446ad(cx, fp.wrapping_add(39424), v787[0], v787[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v435[0], v435[1], v772[0], v772[1], v53[0], v53[1]);
																								v792 = bsl_r(v787, ceq_r(v790, R([vdupq_n_u32(0); 2])), v785);
																								v795 = v792;
																								break 'b196;
																							} else {
																								v795 = v785;
																								break 'b196;
																							}
																						}
																						'b202: {
																							v796 = v795;
																							v797 = bic_r(v761, v796);
																							v798 = any(&v797);
																							if v798 {
																								v800 = id3dcca11b34dd02e(cx, fp.wrapping_add(39424), v797[0], v797[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v772[0], v772[1], (-1i64 as i32));
																								v802 = bsl_r(v797, ceq_r(v800, R([vdupq_n_u32(0); 2])), v795);
																								v805 = v802;
																								break 'b202;
																							} else {
																								v805 = v795;
																								break 'b202;
																							}
																						}
																						'b212: {
																							v806 = v805;
																							v807 = and_r(v761, v806);
																							v808 = bic_r(v761, v807);
																							v809 = bic_r(v808, v748);
																							v810 = any(&v809);
																							if v810 {
																								'b216: {
																									v812 = i881a79bda24c12c7(cx, fp.wrapping_add(39424), v809[0], v809[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], a6, v772[0], v772[1], v470[0], v470[1], v435[0], v435[1], a4, a5[0], a5[1], v749[0], v749[1]);
																									v813 = bsl_r(v809, v812, v749);
																									if a3 {
																										v823 = bsl_r(v809, cgt_r(v813, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v826 = v823;
																										break 'b216;
																									} else {
																										v826 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b216;
																									}
																								}
																								v827 = v826;
																								v828 = and_r(v809, v827);
																								v829 = bsl_r(v828, v813, v750);
																								v830 = orr_r(v748, v828);
																								(v816, v817, v818) = (v830, v813, v829);
																								break 'b212;
																							} else {
																								(v816, v817, v818) = (v748, v749, v750);
																								break 'b212;
																							}
																						}
																						v819 = bic_r(v761, v816);
																						v820 = any(&v819);
																						if v820 {
																							v832 = v747.wrapping_add(1u32);
																							(v746, v747, v748, v749, v750) = (v819, v832, v816, v817, v818);
																							continue 'l168;
																						} else {
																							(v753, v754, v755) = (v816, v817, v818);
																							break 'b178;
																						}
																					} else {
																						(v753, v754, v755) = (v748, v749, v750);
																						break 'b178;
																					}
																				} else {
																					(v753, v754, v755) = (v748, v749, v750);
																					break 'b178;
																				}
																			}
																			v756 = bic_r(v729, v753);
																			v757 = bsl_r(v756, v742, v716);
																			(v715, v716, v717, v718, v719, v720) = (v756, v757, v742, v753, v754, v755);
																			continue 'l152;
																		}
																	} else {
																		break 'b166;
																	}
																} else {
																	break 'b166;
																}
															}
															v723 = bic_r(v684, v718);
															v724 = bsl_r(v723, v719, v720);
															v725 = orr_r(v718, v723);
															(v709, v710, v711) = (v725, v719, v724);
															break 'b153;
														}
													} else {
														(v709, v710, v711) = (v671, v597, v670);
														break 'b153;
													}
												}
												v712 = bic_r(v672, v709);
												v713 = any(&v712);
												if v713 {
													(v837, v838, v839, v840, v841) = (v712, 0u32, v709, v710, v711);
													'l167: loop {
														'b175: {
															v842 = any(&v837);
															if v842 {
																v851 = clt_r(splat(v838 as u32), v458);
																v852 = and_r(v837, v851);
																v853 = any(&v852);
																if v853 {
																	'b183: {
																		if ((v565 != 0u64)) {
																			{ let b = bits(&v852); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v565.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b183;
																		} else {
																			break 'b183;
																		}
																	}
																	'b189: {
																		v863 = iea74d0aee89b5693(cx, fp.wrapping_add(39424), v852[0], v852[1], a0, v435[0], v435[1], v838);
																		v864 = ceq_r(v863, R([vdupq_n_u32(0); 2]));
																		v865 = v864;
																		v866 = bic_r(v852, v865);
																		v867 = any(&v866);
																		if v867 {
																			v869 = iea74d0aee89b5693(cx, fp.wrapping_add(39424), v866[0], v866[1], a0, v441[0], v441[1], v838);
																			v870 = bsl_r(v866, v869, v864);
																			v873 = v870;
																			break 'b189;
																		} else {
																			v873 = v864;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v874 = v873;
																		v875 = bic_r(v852, v874);
																		v876 = any(&v875);
																		if v876 {
																			v878 = i3d5a380aaa18eec8(cx, fp.wrapping_add(39424), v875[0], v875[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v435[0], v435[1], v838, v53[0], v53[1]);
																			v880 = bsl_r(v875, ceq_r(v878, R([vdupq_n_u32(0); 2])), v873);
																			v883 = v880;
																			break 'b195;
																		} else {
																			v883 = v873;
																			break 'b195;
																		}
																	}
																	'b201: {
																		v884 = v883;
																		v885 = bic_r(v852, v884);
																		v886 = any(&v885);
																		if v886 {
																			v888 = i754a29d582c2fa26(cx, fp.wrapping_add(39424), v885[0], v885[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], v838, (-1i64 as i32));
																			v890 = bsl_r(v885, ceq_r(v888, R([vdupq_n_u32(0); 2])), v883);
																			v893 = v890;
																			break 'b201;
																		} else {
																			v893 = v883;
																			break 'b201;
																		}
																	}
																	'b209: {
																		v894 = v893;
																		v895 = and_r(v852, v894);
																		v896 = bic_r(v852, v895);
																		v897 = bic_r(v896, v839);
																		v898 = any(&v897);
																		if v898 {
																			'b213: {
																				v900 = ib3e9fe815b157f71(cx, fp.wrapping_add(39424), v897[0], v897[1], a0, a1[0], a1[1], a2[0], a2[1], v44[0], v44[1], a6, v838, v470[0], v470[1], v435[0], v435[1], a4, a5[0], a5[1], v840[0], v840[1]);
																				v901 = bsl_r(v897, v900, v840);
																				if a3 {
																					v911 = bsl_r(v897, cgt_r(v901, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v914 = v911;
																					break 'b213;
																				} else {
																					v914 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b213;
																				}
																			}
																			v915 = v914;
																			v916 = and_r(v897, v915);
																			v917 = bsl_r(v916, v901, v841);
																			v918 = orr_r(v839, v916);
																			(v904, v905, v906) = (v918, v901, v917);
																			break 'b209;
																		} else {
																			(v904, v905, v906) = (v839, v840, v841);
																			break 'b209;
																		}
																	}
																	v907 = bic_r(v852, v904);
																	v908 = any(&v907);
																	if v908 {
																		v920 = v838.wrapping_add(1u32);
																		(v837, v838, v839, v840, v841) = (v907, v920, v904, v905, v906);
																		continue 'l167;
																	} else {
																		(v844, v845, v846) = (v904, v905, v906);
																		break 'b175;
																	}
																} else {
																	(v844, v845, v846) = (v839, v840, v841);
																	break 'b175;
																}
															} else {
																(v844, v845, v846) = (v839, v840, v841);
																break 'b175;
															}
														}
														v847 = bic_r(v712, v844);
														v848 = bsl_r(v847, v845, v846);
														v72 = v848;
														break 'b8;
													}
												} else {
													v72 = v711;
													break 'b8;
												}
											}
										} else {
											v72 = v670;
											break 'b8;
										}
									} else {
										v72 = v598;
										break 'b8;
									}
								}
							} else {
								v72 = v489;
								break 'b8;
							}
						} else {
							v72 = v332;
							break 'b8;
						}
					}
				} else {
					v72 = v332;
					break 'b8;
				}
			} else {
				v72 = v97;
				break 'b8;
			}
		} else {
			v72 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v72;
}

/// `phase_bloom_set`, called.
pub(super) unsafe extern "C" fn ib91fb90516308662(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(24u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = { let w0 = words2(a3); let w1 = words2(v18); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i412eecac046176e0(cx, fp.wrapping_add(18944), v3[0], v3[1], v21[0], v21[1], v21[2], v21[3], v19[0], v19[1]);
	v23 = lda_u32(v17, v3);
	v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(40u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = { let c0: R<2> = ({ let w0 = words2(a3); let w1 = words2(v34); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }); i0428b217e9b91e90(cx, fp.wrapping_add(18944), v3[0], v3[1], v32[0], v32[1], v32[2], v32[3], v33[0], v33[1], v33[2], v33[3], v22[0], v22[1], c0[0], c0[1]) };
			v37 = { let c0: R<2> = splat(0u32 as u32); ic8942f42a3753fd5(cx, fp.wrapping_add(18944), v3[0], v3[1], 0u64, c0[0], c0[1], v36[0], v36[1], v36[2], v36[3]) };
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = { let c0: R<2> = add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))); i71f9411c6a30b034(cx, fp.wrapping_add(18944), v3[0], v3[1], a1[0], a1[1], a1[2], a1[3], v38[0], v38[1], v38[2], v38[3], v29[0], v29[1], c0[0], c0[1]) };
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn ib942ec8444602145(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v19: u8;
	let mut v34: R<4>;
	v0 = k;
	v15 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v19 as u32)) != 0u32)) {
		sta_u64_o(add64(splat64(a0 as u64), add64(splat64(v15 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v0, a3);
		return ;
	} else {
		v34 = add64(splat64(a0 as u64), add64(splat64(v15 as u64), mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])))));
		sta_u32_o(v34, v0, (lo::<2, 4>(a3)));
		return ;
	}
}

/// `merge_digests_items`'s chunk of every lane.
pub(super) unsafe fn ib9b81dfbf0103544(cx: Cx) {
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
	i913593a4660f97eb(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `po_waits_on`, called.
pub(super) unsafe extern "C" fn iba284147ff8d3e95(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: bool, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v26: R<2>;
	let mut v42: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v129: u32;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	(v18, v19, v20, v21) = (v4, 0u32, v13, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = lda_u32(add64(a1, splat64(52u64 as u64)), v18);
				v32 = clt_r(splat(v19 as u32), v30);
				v33 = and_r(v18, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ceq_r(splat(v19 as u32), a2);
						v38 = v37;
						v39 = bic_r(v33, v38);
						if a4 {
							v42 = (v19 as u64);
							v46 = bsl_r(v39, eq64(and_r(shr64(a3, (v42 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v49 = v46;
							break 'b9;
						} else {
							v49 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v50 = orr_r(v37, v49);
						v51 = v50;
						v52 = bic_r(v33, v51);
						v53 = any(&v52);
						if v53 {
							v55 = { let c0: R<2> = splat(v19 as u32); i3d784a9d3f163ac6(cx, fp.wrapping_add(13824), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
							v57 = bsl_r(v52, ceq_r(v55, R([vdupq_n_u32(0); 2])), v50);
							v60 = v57;
							break 'b12;
						} else {
							v60 = v50;
							break 'b12;
						}
					}
					'b17: {
						v61 = v60;
						v62 = and_r(v33, v61);
						v63 = bic_r(v33, v62);
						v64 = bic_r(v63, v20);
						v65 = any(&v64);
						if v65 {
							'b18: {
								v67 = a5;
								v68 = and_r(v64, v67);
								v69 = any(&v68);
								if v69 {
									v77 = { let c0: R<2> = splat(v19 as u32); ia2557692da787d1f(cx, fp.wrapping_add(13824), v68[0], v68[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
									v79 = eq64(v77, a6);
									v80 = and_r(v68, v79);
									v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v21);
									v82 = orr_r(v20, v80);
									v83 = bic_r(v68, v62);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v62, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b18;
								} else {
									(v88, v89, v90) = (v62, v20, v21);
									break 'b18;
								}
							}
							v91 = bic_r(v64, v88);
							v92 = bic_r(v91, v89);
							v93 = any(&v92);
							if v93 {
								v95 = { let c0: R<2> = splat(v19 as u32); i53e3d274b8282a1a(cx, fp.wrapping_add(13824), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
								(v98, v99, v100, v101) = (v92, 0u32, v90, v89);
								'l23: loop {
									v102 = any(&v98);
									if v102 {
										v105 = clt_r(splat(v99 as u32), v95);
										v106 = and_r(v98, v105);
										v107 = any(&v106);
										if v107 {
											v110 = fla((fp as u64).wrapping_add(13056), 8);
											v111 = { let c0: R<2> = splat(v19 as u32); i475f8bf791389513(cx, fp.wrapping_add(13824), v106[0], v106[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v99, v110[0], v110[1], v110[2], v110[3]) };
											v112 = ceq_r(v111, splat(1u32 as u32));
											v113 = v112;
											v114 = and_r(v106, v113);
											v115 = ld64n((fp as u64).wrapping_add(13056) as u64);
											v118 = and_r(v112, eq64(v115, a6));
											v119 = and_r(v106, v118);
											v120 = bsl_r(v119, splat(if true { u32::MAX } else { 0 }), v100);
											v121 = orr_r(v101, v119);
											v122 = bic_r(v106, v121);
											v123 = any(&v122);
											if v123 {
												v126 = v99.wrapping_add(1u32);
												(v98, v99, v100, v101) = (v122, v126, v120, v121);
												continue 'l23;
											} else {
												(v72, v73) = (v121, v120);
												break 'b17;
											}
										} else {
											(v72, v73) = (v101, v100);
											break 'b17;
										}
									} else {
										(v72, v73) = (v101, v100);
										break 'b17;
									}
								}
							} else {
								(v72, v73) = (v89, v90);
								break 'b17;
							}
						} else {
							(v72, v73) = (v20, v21);
							break 'b17;
						}
					}
					v74 = bic_r(v33, v72);
					v75 = any(&v74);
					if v75 {
						v129 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v74, v129, v72, v73);
						continue 'l1;
					} else {
						(v24, v25) = (v72, v73);
						break 'b6;
					}
				} else {
					(v24, v25) = (v20, v21);
					break 'b6;
				}
			} else {
				(v24, v25) = (v20, v21);
				break 'b6;
			}
		}
		v26 = bic_r(v4, v24);
		return bsl_r(v26, splat(if false { u32::MAX } else { 0 }), v25);
	}
}

/// `chains_scan_items`'s chunk of every lane.
pub(super) unsafe fn iba2e99706e654c41(cx: Cx) {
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
	ib3aee301a7aa2eee(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `rg_of`, called.
pub(super) unsafe extern "C" fn iba502414155bfe6b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v28: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v62 = fla((fp as u64).wrapping_add(0), 4);
		v63 = (fp as u64).wrapping_add(0);
		v64 = a2.wrapping_sub(v63);
		v65 = add64(v62, splat64(v64 as u64));
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v69 = add64(v66, splat64(a3.wrapping_sub(v67) as u64));
		v70 = fla((fp as u64).wrapping_add(0), 4);
		v71 = (fp as u64).wrapping_add(0);
		v73 = add64(v70, splat64(a4.wrapping_sub(v71) as u64));
		v17 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v19 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v17, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			(v30, v31, v32) = (v23, 0u32, a1);
			'l3: loop {
				'b9: {
					v33 = any(&v30);
					if v33 {
						v41 = clt_r(splat(v31 as u32), v19);
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v49 = lda_u32(add64(a0, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v42);
							v54 = bsl_r(v42, add_r(v32, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v49)))), v32);
							v55 = bic_r(v42, v22);
							v56 = any(&v55);
							if v56 {
								v59 = v31.wrapping_add(1u32);
								(v30, v31, v32) = (v55, v59, v54);
								continue 'l3;
							} else {
								v35 = v54;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				{ let v = v35; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v23, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v37 = i227d82f113c72e9c(cx, fp.wrapping_add(2560), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v35[0], v35[1], a3, a4);
				v38 = bsl_r(v23, v37, splat(if false { u32::MAX } else { 0 }));
				v28 = v38;
				break 'b4;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v28;
}

/// `st_grouped`, called.
pub(super) unsafe extern "C" fn iba7d5b6a6325eb48(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v26: bool;
	'b5: {
		v0 = k;
		v12 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v14 = ((v12 & 234881024u32)).wrapping_shr(25u32 as u32);
		v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 == 6u32);
		if v18 {
			v20 = (v14 == 1u32);
			if v20 {
				v23 = v20;
				break 'b5;
			} else {
				v26 = (v14 == 2u32);
				v23 = v26;
				break 'b5;
			}
		} else {
			v23 = v18;
			break 'b5;
		}
	}
	return v23;
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn iba8aa90b6360e46e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	v2 = k;
	v33 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	v35 = fla((fp as u64).wrapping_add(18432), 384);
	v36 = add64(splat64(a2 as u64), v35);
	v37 = add64(v36, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 384), [(v33.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(65u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(368u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(376u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	return ;
}

/// `wv_proposed`, called.
pub(super) unsafe extern "C" fn ibab5b53d6081d999(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: u32;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v116: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v133: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v134: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v200: R<2>;
	'b5: {
		v2 = k;
		v21 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = add_r(a3, splat(4u32 as u32));
		v32 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = i05ad92b8f2721b41(cx, fp.wrapping_add(66560), v2[0], v2[1], v24, v32[0], v32[1]);
		v34 = add_r(a3, splat(12u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v34), 1);
		v39 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v37.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v40 = add_r(a2, splat(24u32 as u32));
		v42 = add64(splat64(v26 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
		v43 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v40), 1);
		v44 = fla((fp as u64).wrapping_add(66560), 296);
		cpy(at((fp as u64).wrapping_add(66560), iota(0), 296), [(a0 as u64); 8], &v2, 296);
		v46 = fla((fp as u64).wrapping_add(66816), 296);
		stj_u32(v2, v43, |j| (((fp as u64).wrapping_add(66816)).wrapping_add(j as u64 * 296)) as *mut u8);
		v48 = fla((fp as u64).wrapping_add(66820), 296);
		stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66820)).wrapping_add(j as u64 * 296)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(66824), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66824)).wrapping_add(j as u64 * 296)) as *mut u8);
		v52 = fla((fp as u64).wrapping_add(66828), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66828)).wrapping_add(j as u64 * 296)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(66832), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66832)).wrapping_add(j as u64 * 296)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(66836), 296);
		stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66836)).wrapping_add(j as u64 * 296)) as *mut u8);
		v58 = fla((fp as u64).wrapping_add(11520), 296);
		cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(66560), &v2, 296);
		v61 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v61 as u32), a1), splat(2u32 as u32))));
		v68 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v2, v65), 1);
		v70 = ia95489696ae03493(cx, fp.wrapping_add(66560), v2[0], v2[1], v58[0], v58[1], v58[2], v58[3], a1[0], a1[1], v33[0], v33[1], v39[0], v39[1], v68[0], v68[1]);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v2, v72);
		v74 = bic_r(v2, v73);
		v75 = any(&v74);
		if v75 {
			v77 = ceq_r(v39, splat(4u32 as u32));
			v81 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32))));
			v84 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v74, v81), 1);
			v85 = ceq_r(v84, splat(4294967295u32 as u32));
			v87 = and_r(v77, v85);
			v88 = and_r(v74, v87);
			v89 = orr_r(v73, v88);
			v90 = bic_r(v74, v89);
			v91 = any(&v90);
			if v91 {
				'b10: {
					v96 = v77;
					v97 = and_r(v90, v96);
					v98 = bic_r(v90, v96);
					v99 = any(&v97);
					if v99 {
						v102 = v85;
						v103 = bic_r(v97, v102);
						v104 = any(&v103);
						if v104 {
							v118 = fla((fp as u64).wrapping_add(72448), 80);
							v119 = (fp as u64).wrapping_add(72448);
							v120 = (fp as u64).wrapping_add(84480);
							ifb83bfaadca1cf06(cx, fp.wrapping_add(75776), v103[0], v103[1], a0, v84[0], v84[1], v119.wrapping_sub(v120));
							v124 = ld_u32(((fp as u64).wrapping_add(72448).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v125 = bsl_r(v103, v124, splat(0u32 as u32));
							v107 = v125;
							break 'b10;
						} else {
							v107 = splat(0u32 as u32);
							break 'b10;
						}
					} else {
						v107 = splat(v21 as u32);
						break 'b10;
					}
				}
				v108 = bsl_r(v98, splat(0u32 as u32), v107);
				v109 = fla((fp as u64).wrapping_add(31488), 384);
				v110 = fla((fp as u64).wrapping_add(43776), 384);
				v111 = (fp as u64).wrapping_add(43776);
				v112 = (fp as u64).wrapping_add(102912);
				i859989464fc06d7b(cx, fp.wrapping_add(66560), v90[0], v90[1], v58[0], v58[1], v58[2], v58[3], a1[0], a1[1], a3[0], a3[1], v33[0], v33[1], v70[0], v70[1], v111.wrapping_sub(v112));
				cpyb((fp as u64).wrapping_add(31488), (fp as u64).wrapping_add(43776), &v90, 384);
				v116 = i287fc33d2de4e71c(cx, fp.wrapping_add(66560), v90[0], v90[1], v109[0], v109[1], v109[2], v109[3]);
				(v128, v129, v130) = (v90, v116, splat(0u32 as u32));
				'l11: loop {
					'b16: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b21: {
									v142 = and_r(v138, v96);
									v143 = any(&v142);
									if v143 {
										'b22: {
											v146 = cge_r(v129, v108);
											v147 = v146;
											v148 = bic_r(v142, v147);
											v149 = any(&v148);
											if v149 {
												v159 = i31f5f3c5adacb548(cx, fp.wrapping_add(66560), v148[0], v148[1], a0, v84[0], v84[1], v129[0], v129[1]);
												v161 = bsl_r(v148, ceq_r(v159, R([vdupq_n_u32(0); 2])), v146);
												v164 = v161;
												break 'b22;
											} else {
												v164 = v146;
												break 'b22;
											}
										}
										v165 = bsl_r(v142, v164, v77);
										v152 = v165;
										break 'b21;
									} else {
										v152 = v77;
										break 'b21;
									}
								}
								'b27: {
									v153 = v152;
									v154 = and_r(v138, v153);
									v155 = bic_r(v138, v154);
									v156 = bic_r(v155, v89);
									v157 = any(&v156);
									if v157 {
										cpyb((fp as u64).wrapping_add(66560), (fp as u64).wrapping_add(11520), &v156, 296);
										v168 = { let c0: R<2> = splat(4294967295u32 as u32); i88548afb31be7c00(cx, fp.wrapping_add(77824), v156[0], v156[1], v44[0], v44[1], v44[2], v44[3], a1[0], a1[1], a3[0], a3[1], v33[0], v33[1], v70[0], v70[1], v129[0], v129[1], c0[0], c0[1]) };
										v170 = ceq_r(v168, R([vdupq_n_u32(0); 2]));
										v171 = and_r(v156, v170);
										v172 = orr_r(v154, v171);
										v173 = bic_r(v156, v172);
										v174 = bic_r(v173, v89);
										v175 = any(&v174);
										if v175 {
											v182 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v174, v40), 1);
											cpy(at((fp as u64).wrapping_add(66560), iota(0), 296), [(a0 as u64); 8], &v174, 296);
											stj_u32(v174, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66816)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, a3, |j| (((fp as u64).wrapping_add(66820)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v33, |j| (((fp as u64).wrapping_add(66824)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v70, |j| (((fp as u64).wrapping_add(66828)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v129, |j| (((fp as u64).wrapping_add(66832)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v182, |j| (((fp as u64).wrapping_add(66836)).wrapping_add(j as u64 * 296)) as *mut u8);
											v190 = fla((fp as u64).wrapping_add(77824), 4);
											v192 = fla((fp as u64).wrapping_add(56320), 296);
											cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(66560), &v174, 296);
											v195 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = add_r(a5, v130); i235526b13a34b3da(cx, fp.wrapping_add(66560), v174[0], v174[1], v192[0], v192[1], v192[2], v192[3], a1[0], a1[1], a2[0], a2[1], false, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
											v197 = bsl_r(v174, add_r(v130, v195), v130);
											v178 = v197;
											break 'b27;
										} else {
											v178 = v130;
											break 'b27;
										}
									} else {
										v178 = v130;
										break 'b27;
									}
								}
								v179 = bic_r(v138, v89);
								v180 = any(&v179);
								if v180 {
									v200 = i287fc33d2de4e71c(cx, fp.wrapping_add(66560), v179[0], v179[1], v109[0], v109[1], v109[2], v109[3]);
									(v128, v129, v130) = (v179, v200, v178);
									continue 'l11;
								} else {
									v133 = v178;
									break 'b16;
								}
							} else {
								v133 = v130;
								break 'b16;
							}
						} else {
							v133 = v130;
							break 'b16;
						}
					}
					v134 = bsl_r(v90, v133, splat(0u32 as u32));
					v94 = v134;
					break 'b5;
				}
			} else {
				v94 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v94 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v94;
}

/// `rr_entry`, called.
pub(super) unsafe extern "C" fn ibabf8ff036133476(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v10 = a0.wrapping_add(8u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = a0.wrapping_add(40u64);
		v13 = (((v10 as u64)) as *const u64).read_unaligned();
		v14 = i79529806351f034e(cx, fp.wrapping_add(1536), v1[0], v1[1], v11, v12, v13, a1);
		v15 = a0.wrapping_add(24u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = (((v16.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v18)) {
			v21 = (((v15 as u64)) as *const u64).read_unaligned();
			v26 = (((v21.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = 0u32;
			break 'b3;
		}
	}
	return v29;
}

/// `own_live`, called.
pub(super) unsafe extern "C" fn ibb292b4e1f840f3c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v16 = i909012abab1d64d7(cx, fp.wrapping_add(15360), v3[0], v3[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1]);
		v18 = ceq_r(v16, R([vdupq_n_u32(0); 2]));
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = add64(a3, splat64(60u64 as u64));
				v24 = lda_u32(v23, v20);
				v26 = ceq_r(v24, splat(4294967295u32 as u32));
				v27 = bic_r(v20, v26);
				v28 = any(&v27);
				if v28 {
					v33 = lda_u32(v23, v27);
					v34 = ief75dd37d7f8eca2(cx, fp.wrapping_add(18944), v27[0], v27[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v33[0], v33[1]);
					v35 = bsl_w(v27, v34, splat64((0i64 as i64) as u64));
					v38 = v35;
					break 'b6;
				} else {
					v38 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v40, v41, v42, v43, v44, v45) = (v20, a1, 0u32, splat(v15 as u32), splat(if false { u32::MAX } else { 0 }), v19);
			'l7: loop {
				'b12: {
					v46 = any(&v40);
					if v46 {
						v53 = cne_r(v41, a2);
						v55 = and_r(v53, cne_r(v41, splat(4294967295u32 as u32)));
						v58 = and_r(v55, splat(if ((v42 < 65u32)) { u32::MAX } else { 0 }));
						v59 = and_r(v40, v58);
						v60 = any(&v59);
						if v60 {
							'b15: {
								v63 = fla((fp as u64).wrapping_add(9728), 80);
								v64 = (l64(a0)[first(&v59) & 7] as u64);
								v66 = eq64(a0, splat64(v64 as u64));
								v67 = bic_r(v59, v66);
								v68 = any(&v67);
								if v68 {
									v71 = (fp as u64).wrapping_add(9728);
									v72 = (fp as u64).wrapping_add(24064);
									ie6602ad39e268666(cx, fp.wrapping_add(15360), v59[0], v59[1], a0[0], a0[1], a0[2], a0[3], v41[0], v41[1], v71.wrapping_sub(v72));
									break 'b15;
								} else {
									v76 = (fp as u64).wrapping_add(9728);
									v77 = (fp as u64).wrapping_add(24064);
									ifb83bfaadca1cf06(cx, fp.wrapping_add(15360), v59[0], v59[1], v64, v41[0], v41[1], v76.wrapping_sub(v77));
									break 'b15;
								}
							}
							v82 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v83 = bsl_r(v59, v82, v43);
							v84 = id54214a3e83007db(cx, fp.wrapping_add(15360), v59[0], v59[1], v63[0], v63[1], v63[2], v63[3], a3[0], a3[1], a3[2], a3[3], v38[0], v38[1], v38[2], v38[3], a4[0], a4[1]);
							v85 = v84;
							v86 = and_r(v59, v85);
							v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v44);
							v88 = orr_r(v45, v86);
							v89 = bic_r(v59, v88);
							v90 = bsl_r(v89, v83, v41);
							v91 = any(&v89);
							if v91 {
								v93 = v42.wrapping_add(1u32);
								(v40, v41, v42, v43, v44, v45) = (v89, v90, v93, v83, v87, v88);
								continue 'l7;
							} else {
								(v48, v49) = (v88, v87);
								break 'b12;
							}
						} else {
							(v48, v49) = (v45, v44);
							break 'b12;
						}
					} else {
						(v48, v49) = (v45, v44);
						break 'b12;
					}
				}
				v50 = bic_r(v20, v48);
				v51 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), v49);
				v31 = v51;
				break 'b5;
			}
		} else {
			v31 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v31;
}

/// `wv_find`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibb4825ab1f561092(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i3494bf89eee9b0ff(cx, fp.wrapping_add(11776), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = { let c0: R<2> = splat(a8 as u32); let c1: R<2> = splat(a9 as u32); let c2: R<2> = splat(a10 as u32); let c3: R<2> = sub_r(v40, splat(1u32 as u32)); i8e5ea8520e4b11ea(cx, fp.wrapping_add(11776), v46[0], v46[1], a0, a1, a2, a3, a4, a5, a6, c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], a11, a12) };
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `phase_sketch`, called.
pub(super) unsafe extern "C" fn ibb759df92b63bdff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u64, a7: u64, a8: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v6: R<2>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v162: u64;
	let mut v163: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v157: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v185: u32;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v194: i64;
	let mut v197: i32;
	let mut v201: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = iac68457e1027d9d1(cx, fp.wrapping_add(19456), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v39[0], v39[1]);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64_o(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<2, 4>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 2]))), v36);
				v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32_o(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32_o(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v94 = lda_u32_o(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 2]))), v86);
				v99 = bsl_r(v86, (lo::<2, 4>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32_o(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words2(v67)[first(&v72) & 7] as u32);
			v110 = (words2(v69)[first(&v72) & 7] as u32);
			i159689817850f91e(cx, fp.wrapping_add(19456), v72[0], v72[1], v31, v108, v109, v110, a4[0], a4[1], a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				i4d453f075af469d0(cx, fp.wrapping_add(19456), v123[0], v123[1], v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words2(v67)[first(&v127) & 7] as u32);
						v141 = (words2(v69)[first(&v127) & 7] as u32);
						v142 = i3e9533408415130b(cx, fp.wrapping_add(21504), v127[0], v127[1], v31, v139, v140, v141, true);
						v143 = ceq_r(v142, R([vdupq_n_u32(0); 2]));
						v144 = v143;
						v145 = and_r(v127, v144);
						v146 = any(&v145);
						if v146 {
							i4d453f075af469d0(cx, fp.wrapping_add(21504), v145[0], v145[1], v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, v143, v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				i4d453f075af469d0(cx, fp.wrapping_add(19456), v151[0], v151[1], v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			v162 = (fp as u64).wrapping_add(10496);
			v163 = (fp as u64).wrapping_add(36864);
			{ let c0: R<4> = splat64(a1 as u64); i3cc8fc6f58bd703d(cx, fp.wrapping_add(19456), v6[0], v6[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v162.wrapping_sub(v163)) };
			break 'b25;
		} else {
			v167 = (fp as u64).wrapping_add(10496);
			v168 = (fp as u64).wrapping_add(36864);
			i3e9ffc84448d4dc9(cx, fp.wrapping_add(19456), v6[0], v6[1], v133, a1, v167.wrapping_sub(v168));
			break 'b25;
		}
	}
	'b28: {
		i836dab111e3c256c(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, v132[0], v132[1], v132[2], v132[3], a3, a4[0], a4[1], a5, a6);
		v173 = lda_u32(v32, v6);
		v174 = (words2(v173)[first(&v6) & 7] as u32);
		ie61a6b4e34dc34a8(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, a0[0], a0[1], a0[2], a0[3], v174, a1, v120, a3, a4[0], a4[1], a5, a6);
		v176 = iafd1a3eaa18f83c5(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, 0u64, 0u32, a4[0], a4[1], a5, a6);
		if v124 {
			v178 = a7.wrapping_add(0u64);
			v179 = ia62b900859d25473(cx, fp.wrapping_add(19456), v123[0], v123[1], a8, 1u32, v176[0], v176[1], 8u32);
			(((v178 as u64)) as *mut u32).write_unaligned((words2(v179)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v185 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v185 == 4294967295u32)) {
		return ;
	} else {
		v189 = iafd1a3eaa18f83c5(cx, fp.wrapping_add(19456), v6[0], v6[1], v31, a1, v185, a4[0], a4[1], a5, a6);
		if v124 {
			v191 = v117.wrapping_add(216u32);
			v194 = (((v191 & ((!0u32)))) as i64);
			v197 = (((a1.wrapping_add(((v191 as u64))) as u64)) as *const i32).read_unaligned();
			v201 = (v194.wrapping_add((((v197 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			{ let c0: R<2> = splat(v185 as u32); ie93a93e75340710b(cx, fp.wrapping_add(19456), v123[0], v123[1], a1, v201.wrapping_add(8u32.wrapping_mul(a3)), c0[0], c0[1], v176[0], v176[1], 1u32) };
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_xdoc`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibb81236558649555(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(192u64 as u64));
				v23 = lda_u64(v22, v1);
				v24 = lda_u64(v22, v1);
				v26 = lda_u32_o(add64(v24, splat64(324u64 as u64)), v1);
				v33 = lda_u32_o(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v26, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v34 = fla((fp as u64).wrapping_add(10240), 184);
				v35 = add64(a0, splat64(280u64 as u64));
				v36 = lda_u64(v35, v1);
				v38 = lda_u64(add64(a0, splat64(288u64 as u64)), v1);
				v40 = lda_u64(add64(a0, splat64(224u64 as u64)), v1);
				v41 = fla((fp as u64).wrapping_add(16128), 184);
				v42 = (l64(v36)[first(&v1) & 7] as u64);
				v44 = eq64(v36, splat64(v42 as u64));
				v45 = bic_r(v1, v44);
				v46 = orr_r(v19, v45);
				v47 = (l64(v38)[first(&v1) & 7] as u64);
				v49 = eq64(v38, splat64(v47 as u64));
				v50 = bic_r(v1, v49);
				v51 = orr_r(v46, v50);
				v52 = (l64(v40)[first(&v1) & 7] as u64);
				v54 = eq64(v40, splat64(v52 as u64));
				v55 = bic_r(v1, v54);
				v56 = orr_r(v51, v55);
				v57 = any(&v56);
				if v57 {
					v63 = (fp as u64).wrapping_add(16128);
					v64 = (fp as u64).wrapping_add(40960);
					i0670c7524f51ae7a(cx, fp.wrapping_add(22528), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v36[0], v36[1], v36[2], v36[3], v33[0], v33[1], v38[0], v38[1], v38[2], v38[3], v40[0], v40[1], v40[2], v40[3], v63.wrapping_sub(v64));
					break 'b6;
				} else {
					v68 = (fp as u64).wrapping_add(16128);
					v69 = (fp as u64).wrapping_add(40960);
					ie4f5a600354e3e9c(cx, fp.wrapping_add(22528), v1[0], v1[1], v16, v42, v33[0], v33[1], v47, v52, v68.wrapping_sub(v69));
					break 'b6;
				}
			}
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(16128), &v1, 184);
			v75 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v76 = lda_u64(v35, v1);
			v83 = lda_u64_o(add64(v76, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v84 = v83;
			v85 = lda_u64(v22, v1);
			v86 = i84a41a5e9ff379ae(cx, fp.wrapping_add(22528), v1[0], v1[1], v75[0], v75[1], v75[2], v75[3], v34[0], v34[1], v34[2], v34[3], v84[0], v84[1], v84[2], v84[3], v85[0], v85[1], v85[2], v85[3], a1[0], a1[1], a2[0], a2[1]);
			v61 = v86;
			break 'b5;
		} else {
			v59 = i66e929c059e6b1c9(cx, fp.wrapping_add(0), v1[0], v1[1], v16, a1[0], a1[1], a2[0], a2[1]);
			v61 = v59;
			break 'b5;
		}
	}
	return v61;
}

