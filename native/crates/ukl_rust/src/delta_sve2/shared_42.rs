//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78c1112cdb9861f3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: bool) -> R<2> {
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
		v44 = i99181a855574700e(cx, fp.wrapping_add(39424), v3, v35, v43);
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
						v87 = id382f0521f170d20(cx, fp.wrapping_add(39424), v68, a0, a1, v44, v76, v85);
						v88 = a0.wrapping_add(200u64);
						v89 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(39424), v68, v35, v88, v44);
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
									v114 = i6209f1cd9ce9ed21(cx, fp.wrapping_add(39424), v104, a0, a1, a2, v89, a3, a4, a5, 0u32);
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
										ib96f4408062a99c9(cx, fp.wrapping_add(48640), v150, a0, v132, v166.wrapping_sub(v167));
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
								v156 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(39424), v139, v35, v88, v44);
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
							i5a4a4db453099a2e(cx, fp.wrapping_add(39424), v139, a0, a1, a2, v44, v87, v191.wrapping_sub(v192));
							cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v139, 384);
							i1975512f57c11dea(cx, fp.wrapping_add(39424), v139, splat64(a0 as u64), a1, v189, a2, v44, v156);
							v197 = i94256fa14f289fee(cx, fp.wrapping_add(39424), v139, v189);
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
															v235 = i699ad5f3b49d2364(cx, fp.wrapping_add(39424), v224, a0, v132, v200);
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
													v243 = i6e9b7fff822a414c(cx, fp.wrapping_add(50688), v232, a0, a1, a2, v44, v87, v200, splat(4294967295u32 as u32));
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
																v265 = i0bb83db7e331200c(cx, fp.wrapping_add(39424), v261, a0, v35, v88, v44, v156, v87, v200, v188);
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
															v278 = i0453f3373f3d64a4(cx, fp.wrapping_add(39424), v275, a0, a1, a2, v200, splat((1i64 as i32) as u32), a4, a5, v202);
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
												v286 = i94256fa14f289fee(cx, fp.wrapping_add(39424), v256, v189);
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
											v296 = icca575baa6263721(cx, fp.wrapping_add(39424), v291, a0, a1, a2, v156, a3, a4, a5, v207);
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
					v305 = i34d4f18d5acc9d2f(cx, fp.wrapping_add(39424), v99, v35, v304, v44);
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
						v321 = i274addb51d01e067(cx, fp.wrapping_add(39424), v308, v304, v305);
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
							v346 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v339 as u64))) as *const u32, v342.0[r], v327.0[r]); r += 1; } R(_o) };
							v347 = ie57194e366189d18(cx, fp.wrapping_add(47616), v327, a0, v346);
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
												v370 = ia238f23fa9a9e89a(cx, fp.wrapping_add(39424), v366, a0);
												if ((v370 != 0u64)) {
													{ let b = bits(&v366); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v370.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b51;
												} else {
													break 'b51;
												}
											}
											'b65: {
												v378 = i5587f4da7dd8e1e7(cx, fp.wrapping_add(39424), v366, splat64(a0 as u64), a1, a2, v347, v351);
												v380 = ceq_r(v378, R([vdupq_n_u32(0); 2]));
												v381 = and_r(v366, v380);
												v382 = bic_r(v366, v381);
												v383 = bic_r(v382, v352);
												v384 = any(&v383);
												if v384 {
													v387 = lda_u64(add64(v347, splat64(600u64 as u64)), v383);
													v393 = lda_u32(add64(v347, add64(v387, mul64(splat64(4u64 as u64), cat_w(v351, R([vdupq_n_u32(0); 2]))))), v383);
													v394 = i0453f3373f3d64a4(cx, fp.wrapping_add(39424), v383, a0, a1, a2, v351, v393, a4, a5, v353);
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
									ib96f4408062a99c9(cx, fp.wrapping_add(48640), v444, a0, v435, v449.wrapping_sub(v450));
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
								v467 = i9db91934806a9221(cx, fp.wrapping_add(39424), v334, a0, a1);
								v468 = v466;
								v469 = i710cc2bcdc05281a(cx, fp.wrapping_add(39424), v334, v304, v468, v467);
								v470 = sub_r(R([vdupq_n_u32(0); 2]), v468);
								v471 = i710cc2bcdc05281a(cx, fp.wrapping_add(39424), v334, v304, v470, v467);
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
										i0fe57e9ecf0dca34(cx, fp.wrapping_add(39424), v483, a0, v435, v495.wrapping_sub(v496));
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v483, 384);
										v500 = i94256fa14f289fee(cx, fp.wrapping_add(39424), v483, v493);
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
															v523 = i6e9b7fff822a414c(cx, fp.wrapping_add(39424), v519, a0, a1, a2, v44, v435, v504, v53);
															v524 = ceq_r(v523, R([vdupq_n_u32(0); 2]));
															v525 = v524;
															v526 = bic_r(v519, v525);
															v527 = any(&v526);
															if v527 {
																v530 = icb23d6c77ae1b35b(cx, fp.wrapping_add(39424), v526, a0, a1, a2, v44, v504, (-1i64 as i32));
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
																	v542 = i8f00d7d6fa753f0e(cx, fp.wrapping_add(39424), v539, a0, a1, a2, v44, a6, v504, v470, v435, a4, a5, v506);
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
															v562 = i94256fa14f289fee(cx, fp.wrapping_add(39424), v549, v493);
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
									v565 = ia238f23fa9a9e89a(cx, fp.wrapping_add(39424), v490, a0);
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
											ib96f4408062a99c9(cx, fp.wrapping_add(48640), v572, a0, v441, v580.wrapping_sub(v581));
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
													v615 = i699ad5f3b49d2364(cx, fp.wrapping_add(39424), v604, a0, v441, v590);
													v616 = ceq_r(v615, R([vdupq_n_u32(0); 2]));
													v617 = v616;
													v618 = bic_r(v604, v617);
													v619 = any(&v618);
													if v619 {
														v621 = i6e9b7fff822a414c(cx, fp.wrapping_add(39424), v618, a0, a1, a2, v44, v441, v590, v53);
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
														v631 = icb23d6c77ae1b35b(cx, fp.wrapping_add(39424), v628, a0, a1, a2, v44, v590, (1i64 as i32));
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
															v643 = i8f00d7d6fa753f0e(cx, fp.wrapping_add(39424), v640, a0, a1, a2, v44, a6, v590, v468, v441, a4, a5, v592);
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
															ib96f4408062a99c9(cx, fp.wrapping_add(39424), v691, a0, v679, v696.wrapping_sub(v697));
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
																		ib96f4408062a99c9(cx, fp.wrapping_add(39424), v729, a0, v716, v735.wrapping_sub(v736));
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v729, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v729, v741, v717);
																		v743 = ib43c08829b080cd1(cx, fp.wrapping_add(39424), v729, v733);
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
																							v772 = i3103c55e1a3b05a0(cx, fp.wrapping_add(39424), v761, splat64(a0 as u64), v733, splat(v747 as u32));
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v458));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								v780 = i699ad5f3b49d2364(cx, fp.wrapping_add(39424), v777, a0, v742, v772);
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
																								v790 = i6e9b7fff822a414c(cx, fp.wrapping_add(39424), v787, a0, a1, a2, v44, v435, v772, v53);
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
																								v800 = icb23d6c77ae1b35b(cx, fp.wrapping_add(39424), v797, a0, a1, a2, v44, v772, (-1i64 as i32));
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
																									v812 = i8f00d7d6fa753f0e(cx, fp.wrapping_add(39424), v809, a0, a1, a2, v44, a6, v772, v470, v435, a4, a5, v749);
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
																		v863 = ie4a38e78d7389d6e(cx, fp.wrapping_add(39424), v852, a0, v435, v838);
																		v864 = ceq_r(v863, R([vdupq_n_u32(0); 2]));
																		v865 = v864;
																		v866 = bic_r(v852, v865);
																		v867 = any(&v866);
																		if v867 {
																			v869 = ie4a38e78d7389d6e(cx, fp.wrapping_add(39424), v866, a0, v441, v838);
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
																			v878 = if80e050b1aaba7c1(cx, fp.wrapping_add(39424), v875, a0, a1, a2, v44, v435, v838, v53);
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
																			v888 = iea1f5a1d7e9d74c0(cx, fp.wrapping_add(39424), v885, a0, a1, a2, v44, v838, (-1i64 as i32));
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
																				v900 = ie27d229110d7e268(cx, fp.wrapping_add(39424), v897, a0, a1, a2, v44, a6, v838, v470, v435, a4, a5, v840);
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

/// `clif_f16_side`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78e51d07fa00a125(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v21: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v55: u32;
	let mut v59: u64;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v69: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v167: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v172: u32;
	let mut v176: u32;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v246: R<2>;
	let mut v249: u64;
	let mut v256: u64;
	let mut v254: u64;
	let mut v258: R<4>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = 0u64;
		v31 = 4u32.wrapping_mul(a3);
		v37 = (((a1.wrapping_add((((44u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add((((60u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v45 = mul_r(v44, splat(4u32 as u32));
		v46 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v6, a0, v43, v45, 4u32);
		v47 = lo::<2, 4>(v46);
		v49 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v6, a0, v43, add_r(v45, splat(4u32 as u32)), 4u32);
		v50 = lo::<2, 4>(v49);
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
				v92 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v94 = lt64(v92, splat64(v90 as u64));
				v95 = and_r(v64, v94);
				v96 = bic_r(v64, v94);
				v97 = any(&v95);
				if v97 {
					v102 = sub64(splat64(v90 as u64), v92);
					v104 = lt64(splat64(4u64 as u64), v102);
					v105 = bic_r(v95, v104);
					v107 = lo::<2, 4>(bsl_w(v105, v102, splat64(4u64 as u64)));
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
					v120 = cat_w(v67, R([vdupq_n_u32(0); 2]));
					v121 = cat_w(v68, R([vdupq_n_u32(0); 2]));
					v123 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
					v125 = ceq_r(v123, splat(0u32 as u32));
					v126 = bic_r(v117, v125);
					v127 = any(&v126);
					if v127 {
						v133 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v123, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v135 = lt64(v133, v121);
						v136 = bic_r(v126, v135);
						v139 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v126, a0, v37, (lo::<2, 4>(bsl_w(v136, v121, v133))), 2u32);
						v141 = bsl_r(v126, (lo::<2, 4>(v139)), splat(0u32 as u32));
						v144 = v141;
						break 'b16;
					} else {
						v144 = splat(0u32 as u32);
						break 'b16;
					}
				}
				v147 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v123, R([vdupq_n_u32(0); 2]))));
				v149 = lt64(v147, v121);
				v150 = bic_r(v117, v149);
				v153 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<2, 4>(bsl_w(v150, v121, v147))), 2u32);
				v154 = lo::<2, 4>(v153);
				v157 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v111, R([vdupq_n_u32(0); 2]))));
				v160 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
				(v162, v163, v164) = (v117, v144, v144);
				'l17: loop {
					'b22: {
						v165 = any(&v162);
						if v165 {
							v203 = clt_r(v163, v154);
							v204 = and_r(v162, v203);
							v205 = any(&v204);
							if v205 {
								v209 = add64(v157, cat_w(v163, R([vdupq_n_u32(0); 2])));
								v211 = lt64(v209, v121);
								v212 = bic_r(v204, v211);
								v215 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v204, a0, v37, (lo::<2, 4>(bsl_w(v212, v121, v209))), 8u32);
								v216 = orr_r(v215, splat64(9259542123273814144u64 as u64));
								v219 = sub64(v216, and_r(v160, splat64(((!9259542123273814144u64)) as u64)));
								v221 = and_r(mvn_r(v215), v160);
								v223 = mvn_r(eor_r(v215, v160));
								v227 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v221, and_r(v223, mvn_r(v219))));
								v228 = sub_r(v154, v163);
								v230 = cge_r(v228, splat(8u32 as u32));
								v231 = bic_r(v204, v230);
								v237 = bsl_w(v231, and_r(v227, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v228), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v227);
								v238 = { let w0 = l64(v237); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
								v241 = bsl_r(v204, add_r(v164, (lo::<2, 4>(v238))), v164);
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
						v180 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v111, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v182 = lt64(v180, v121);
						v183 = bic_r(v117, v182);
						v186 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<2, 4>(bsl_w(v183, v121, v180))), 2u32);
						v189 = add64(v157, cat_w((lo::<2, 4>(v186)), R([vdupq_n_u32(0); 2])));
						v190 = cat_w(v167, R([vdupq_n_u32(0); 2]));
						v193 = add64(v189, mul64(v190, splat64(((v176 as u64)) as u64)));
						v195 = lt64(v193, v121);
						v196 = bic_r(v117, v195);
						v199 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<2, 4>(bsl_w(v196, v121, v193))), 8u32);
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

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79072f3530155410(cx: Cx) {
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
	iaa199237a771ae20(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79088809ef29924d(cx: Cx) {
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
	ib855990929e9b578(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i791675972c4423ea(cx: Cx) {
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
	i567f2927d696af2e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_of2`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7924c5dd9e25e76a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>, a6: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	'b3: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = (fp as u64).wrapping_add(6912);
			v17 = (fp as u64).wrapping_add(62464);
			i03a8f3bba63350a2(cx, fp.wrapping_add(44032), v1, a0, splat(a1 as u32), v16.wrapping_sub(v17));
			break 'b3;
		} else {
			v21 = (fp as u64).wrapping_add(6912);
			v22 = (fp as u64).wrapping_add(62464);
			icdbe312720d96d66(cx, fp.wrapping_add(44032), v1, v10, a1, v21.wrapping_sub(v22));
			break 'b3;
		}
	}
	v26 = fla((fp as u64).wrapping_add(7216), 384);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7216)).wrapping_add(j as u64 * 384)) as *mut u8);
	v28 = fla((fp as u64).wrapping_add(7192), 384);
	v29 = (a2 as u64);
	stj_u64(v1, splat64(((v29 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 384)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(7176), 384);
	stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 384)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(7184), 384);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 384)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(6912), 384);
	v39 = fla((fp as u64).wrapping_add(31744), 384);
	cpyb((fp as u64).wrapping_add(31744).wrapping_add((a6 as u64)), (fp as u64).wrapping_add(6912), &v1, 384);
	return ;
}

/// `wv_xcount`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79312a6f84a1b1b1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = i01d8f52be31e905e(cx, fp.wrapping_add(11264), v1, a0, a1, a2);
		v18 = cne_r(v17, splat(0u32 as u32));
		v21 = and_r(v18, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a2, splat(24u32 as u32));
			v28 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v22, v25), 1);
			iabcd19ad191e94f1(cx, fp.wrapping_add(11264), v22, v14, a1, a3, a4, splat((1i64 as i32) as u32), v28, v17);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v32 = v18;
	v33 = bic_r(v1, v32);
	return bsl_r(v33, splat(0u32 as u32), splat(1u32 as u32));
}

/// `house_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7936eea588e683af(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v125: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v130: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u32;
	let mut v144: u64;
	let mut v148: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v36, v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v36) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v95 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v96 = ia215259217eebe44(cx, fp.wrapping_add(20480), v36, a27);
	if ((v96 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v100 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v36, v96);
			v104 = a1.wrapping_add((((v96.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v107 = a2.wrapping_add(((v96.wrapping_mul(v85) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = a4.wrapping_add(v113);
			v115 = a5.wrapping_add(v113);
			v117 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v118 = (v117 != 0u32);
			if v118 {
				v125 = v118;
				break 'b5;
			} else {
				v122 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v123 = (v122 != 0u32);
				v125 = v123;
				break 'b5;
			}
		}
		if v125 {
			return ;
		} else {
			v130 = add_r(splat(a27.wrapping_sub(v100).wrapping_mul(8u32) as u32), a28);
			v135 = (((v114.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v137 = cge_r(v130, splat(v135 as u32));
			v138 = and_r(v36, v137);
			v139 = bic_r(v36, v138);
			v140 = any(&v139);
			if v140 {
				v143 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v143);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v139, v144, v107.wrapping_add(16u64), 16u32);
				v148 = (((v107.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v154 = v104.wrapping_add(8u64);
					v155 = (((v154 as u64)) as *const u32).read_unaligned();
					v156 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v155);
					(((v156.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v159 = (((v154 as u64)) as *const u32).read_unaligned();
					v160 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v159);
					(((v160.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v163 = (((v154 as u64)) as *const u32).read_unaligned();
					v164 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v163);
					(((v164.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v167 = (((v154 as u64)) as *const u32).read_unaligned();
					v168 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v167);
					(((v168.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v171 = (((v154 as u64)) as *const u32).read_unaligned();
					v172 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v171);
					(((v172.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v154 as u64)) as *const u32).read_unaligned();
					v176 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v175);
					(((v176.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v154 as u64)) as *const u32).read_unaligned();
					v180 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v179);
					(((v180.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v154 as u64)) as *const u32).read_unaligned();
					v184 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v183);
					(((v184.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v154 as u64)) as *const u32).read_unaligned();
					v188 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v187);
					(((v188.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v191 = (((v154 as u64)) as *const u32).read_unaligned();
					v192 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v191);
					(((v192.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v195 = (((v154 as u64)) as *const u32).read_unaligned();
					v196 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v195);
					(((v196.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v154 as u64)) as *const u32).read_unaligned();
					v200 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v199);
					(((v200.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v154 as u64)) as *const u32).read_unaligned();
					v204 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v203);
					(((v204.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v207 = (((v154 as u64)) as *const u32).read_unaligned();
					v208 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v207);
					(((v208.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v211 = (((v154 as u64)) as *const u32).read_unaligned();
					v212 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v211);
					(((v212.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v215 = (((v154 as u64)) as *const u32).read_unaligned();
					v216 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v215);
					(((v216.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v219 = (((v154 as u64)) as *const u32).read_unaligned();
					v220 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v219);
					(((v220.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v154 as u64)) as *const u32).read_unaligned();
					v224 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v223);
					(((v224.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v154 as u64)) as *const u32).read_unaligned();
					v228 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v227);
					(((v228.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v154 as u64)) as *const u32).read_unaligned();
					v232 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v231);
					(((v232.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v154 as u64)) as *const u32).read_unaligned();
					v236 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v235);
					(((v236.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v154 as u64)) as *const u32).read_unaligned();
					v240 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v239);
					(((v240.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v154 as u64)) as *const u32).read_unaligned();
					v244 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v243);
					(((v244.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v154 as u64)) as *const u32).read_unaligned();
					v248 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v247);
					(((v248.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v154 as u64)) as *const u32).read_unaligned();
					v252 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v251);
					(((v252.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v154 as u64)) as *const u32).read_unaligned();
					v256 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v255);
					(((v256.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v154 as u64)) as *const u32).read_unaligned();
					v260 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v259);
					(((v260.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v154 as u64)) as *const u32).read_unaligned();
					v264 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v263);
					(((v264.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v154 as u64)) as *const u32).read_unaligned();
					v268 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v267);
					(((v268.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v154 as u64)) as *const u32).read_unaligned();
					v272 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v271);
					(((v272.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v154 as u64)) as *const u32).read_unaligned();
					v276 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v275);
					(((v276.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v154 as u64)) as *const u32).read_unaligned();
					v280 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v279);
					(((v280.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v154 as u64)) as *const u32).read_unaligned();
					v284 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v139, v87, v283);
					v285 = (((v154 as u64)) as *const u32).read_unaligned();
					v286 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v139, v95, v285);
					v288 = (((v286.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v139, v284, v288);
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

/// `clif_f17_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79b004c4ccd5f653(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: bool;
	let mut v29: u64;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v65: u32;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v1 = k;
		v12 = 0u32;
		v20 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = (v25 as u64);
		v27 = (v26 != 0u64);
		if v27 {
			v29 = (v20 as u64);
			v33 = lt64(splat64(v26 as u64), add64(add64(splat64(v29 as u64), cat_w(a3, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64)));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(if v27 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b8: {
		v37 = v36;
		v38 = and_r(v1, v37);
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = ia034b7bbbed71350(cx, fp.wrapping_add(2560), v39, a0, v20, a3, 1u32);
			v43 = lo::<2, 4>(v42);
			v48 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v50 = clt_r(v43, splat(v48 as u32));
			v51 = and_r(v39, v50);
			v52 = bsl_r(v51, v43, splat(0u32 as u32));
			v53 = orr_r(v38, v51);
			v54 = bic_r(v39, v53);
			v55 = any(&v54);
			if v55 {
				v60 = sub_r(v43, splat(v48 as u32));
				v65 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v67 = add_r(splat(v48 as u32), mul_r(v60, splat(v65 as u32)));
				(v70, v71, v72) = (v54, v54, splat(v12 as u32));
				'l9: loop {
					v73 = any(&v70);
					if v73 {
						v75 = iota(cx.lid0 % 32);
						v76 = (words2(v75)[first(&v70) & 7] as u32);
						v78 = ceq_r(v75, splat(v76 as u32));
						v79 = and_r(v70, v78);
						v80 = (words2(a3)[first(&v79) & 7] as u32);
						v81 = ic1c2e4f38e6dc6de(cx, fp.wrapping_add(2560), v79, a0, a1, a2, 0u32, v80);
						v82 = bsl_r(v79, splat(v81 as u32), v72);
						v83 = bic_r(v70, v79);
						(v70, v71, v72) = (v83, v79, v82);
						continue 'l9;
					} else {
						v86 = bsl_r(v54, add_r(v67, v72), v52);
						v58 = v86;
						break 'b8;
					}
				}
			} else {
				v58 = v52;
				break 'b8;
			}
		} else {
			v58 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v58;
}

/// `rr_view`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79e1958c736f8aa0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v25: R<2>;
	let mut v52: u32;
	let mut v57: bool;
	let mut v62: u32;
	let mut v59: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v88: u32;
	let mut v90: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: bool;
	let mut v126: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u64;
	let mut v100: u8;
	let mut v101: u32;
	let mut v103: u8;
	let mut v104: u32;
	let mut v106: u8;
	let mut v107: u32;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u8;
	let mut v116: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v156: u32;
	let mut v198: u8;
	let mut v199: u32;
	let mut v203: u32;
	let mut v158: u64;
	let mut v229: u32;
	let mut v162: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v221: u64;
	let mut v224: u64;
	let mut v226: u32;
	let mut v237: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v241: u64;
	let mut v246: u32;
	let mut v176: u32;
	let mut v256: u32;
	let mut v180: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v254: u32;
	let mut v150: u32;
	let mut v184: u32;
	let mut v151: u64;
	let mut v188: u32;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: bool;
	let mut v272: bool;
	let mut v275: bool;
	let mut v277: u32;
	let mut v280: u32;
	v25 = k;
	v52 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v52 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v57 = any(&v25);
			if v57 {
				v62 = v52.wrapping_add(1u32);
				if v57 {
					if ((v62 < 35u32)) {
						v52 = v62;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v59 = a2.wrapping_add(136u64);
			if ((a1 > 4294967295u64)) {
				v72 = 4294967295u64;
				break 'b11;
			} else {
				v72 = a1;
				break 'b11;
			}
		}
		(((v59 as u64)) as *mut u32).write_unaligned(((v72 as u32)));
		if ((a1 < 128u64)) {
			return ;
		} else {
			'b48: {
				'b18: {
					v78 = a2.wrapping_add(4u64);
					v80 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					(((v78 as u64)) as *mut u32).write_unaligned(v80);
					(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
					(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
					v86 = a2.wrapping_add(92u64);
					v88 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(v88);
					v90 = a2.wrapping_add(100u64);
					v92 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					(((v90 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(1u32));
					v96 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v96 == 1414548820u32)) {
						v119 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v119 == 927092801u32)) {
							'b22: {
								v124 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v125 = (v124 == 1u32);
								v126 = (v125 as u32);
								(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
								v129 = a2.wrapping_add(20u64);
								v131 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v131);
								v133 = a2.wrapping_add(24u64);
								v135 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v135);
								v137 = a2.wrapping_add(28u64);
								v139 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								(((v137 as u64)) as *mut u32).write_unaligned(v139);
								(((a2.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v126);
								v143 = a2.wrapping_add(36u64);
								v145 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
								(((v143 as u64)) as *mut u32).write_unaligned(v145);
								v147 = a2.wrapping_add(40u64);
								if v125 {
									v156 = 12u32;
									break 'b22;
								} else {
									v156 = 15u32;
									break 'b22;
								}
							}
							'b30: {
								(((v147 as u64)) as *mut u32).write_unaligned(v156);
								v158 = a2.wrapping_add(44u64);
								if v125 {
									v162 = 2863311531u32;
									break 'b30;
								} else {
									v162 = 2290649225u32;
									break 'b30;
								}
							}
							'b38: {
								(((v158 as u64)) as *mut u32).write_unaligned(v162);
								v164 = a2.wrapping_add(96u64);
								v166 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								(((v164 as u64)) as *mut u32).write_unaligned(v166);
								v169 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v170 = (((v129 as u64)) as *const u32).read_unaligned();
								if ((v170 > v169)) {
									break 'b38;
								} else {
									v176 = (((v133 as u64)) as *const u32).read_unaligned();
									if ((v176 > v169)) {
										break 'b38;
									} else {
										v180 = (((v137 as u64)) as *const u32).read_unaligned();
										if ((v180 > v169)) {
											break 'b38;
										} else {
											v184 = (((v143 as u64)) as *const u32).read_unaligned();
											if ((v184 > v169)) {
												break 'b38;
											} else {
												v188 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v188 > v169)) {
													break 'b38;
												} else {
													v150 = v169;
													break 'b48;
												}
											}
										}
									}
								}
							}
							(((v78 as u64)) as *mut u32).write_unaligned(0u32);
							return ;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v100 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
				v101 = (v100 as u32);
				v103 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
				v104 = (v103 as u32);
				v106 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
				v107 = (v106 as u32);
				v109 = (v101 | v104.wrapping_shl(4u32 as u32));
				v111 = (v109 | v107.wrapping_shl(8u32 as u32));
				v113 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
				v116 = (v111 | (((v113 as u32)).wrapping_shl(12u32 as u32)));
				(v193, v194) = (0u32, v116);
				'l21: loop {
					'b29: {
						v198 = (((a0.wrapping_add(((32u32.wrapping_add(v193) as u64))) as u64)) as *const u8).read_unaligned();
						v199 = (v198 as u32);
						v203 = (v194 | v199.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v193)) as u32));
						if v57 {
							v229 = v193.wrapping_add(1u32);
							if v57 {
								if ((v229 < 4u32)) {
									(v193, v194) = (v229, v203);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
					(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v203);
					v209 = a2.wrapping_add(20u64);
					v211 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					(((v209 as u64)) as *mut u32).write_unaligned(v211);
					(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
					v215 = a2.wrapping_add(28u64);
					v216 = 1u32.wrapping_add(v101);
					(((v215 as u64)) as *mut u32).write_unaligned(v216);
					v218 = a2.wrapping_add(32u64);
					v219 = v216.wrapping_add(v104);
					(((v218 as u64)) as *mut u32).write_unaligned(v219);
					v221 = a2.wrapping_add(36u64);
					(((v221 as u64)) as *mut u32).write_unaligned(v219.wrapping_add(v107));
					v224 = a2.wrapping_add(40u64);
					v226 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v224 as u64)) as *mut u32).write_unaligned(v226);
					v237 = 0u32;
					'l33: loop {
						'b43: {
							v241 = a2.wrapping_add((((11u32.wrapping_add(v237) as u64)).wrapping_mul(4u64)));
							v246 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v237)) as u64))) as u64)) as *const u32).read_unaligned();
							(((v241 as u64)) as *mut u32).write_unaligned(v246);
							if v57 {
								v256 = v237.wrapping_add(1u32);
								if v57 {
									if ((v256 < 8u32)) {
										v237 = v256;
										continue 'l33;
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
						v249 = a2.wrapping_add(96u64);
						v251 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
						(((v249 as u64)) as *mut u32).write_unaligned(v251);
						v254 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
						v150 = v254;
						break 'b48;
					}
				}
			}
			v151 = (v150 as u64);
			if ((v151 > a1)) {
				(((v78 as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				'b57: {
					v266 = v151.wrapping_add(7u64);
					v268 = (v266 & ((!7u64)));
					v269 = a2.wrapping_add(120u64);
					v270 = (a1 > v151);
					if v270 {
						v272 = (v268 <= 4294967295u64);
						v275 = v272;
						break 'b57;
					} else {
						v275 = v270;
						break 'b57;
					}
				}
				'b60: {
					if v275 {
						v277 = (v268 as u32);
						v280 = v277;
						break 'b60;
					} else {
						v280 = 0u32;
						break 'b60;
					}
				}
				(((v269 as u64)) as *mut u32).write_unaligned(v280);
				return ;
			}
		}
	}
}

/// `wn_regroup`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7a403bbc7671e180(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v60: u32;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: R<2>;
	v3 = k;
	v14 = add_r(a1, splat(8u32 as u32));
	v15 = a0.wrapping_add(384u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = 8u32.wrapping_mul(v16);
	v19 = add_r(add_r(v14, splat(v17 as u32)), splat(16u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v19), 1);
	v23 = v15.wrapping_add(48u64);
	{ let mut b = bits(&v3); if b != 0 { let a = [(v23 as u64); 8]; let xs = words2(sub_r(splat(0u32 as u32), mul_r(splat(8u32 as u32), v22)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	v27 = (((v15 as u64)) as *const u32).read_unaligned();
	v28 = 8u32.wrapping_mul(v27);
	v30 = add_r(add_r(v14, splat(v28 as u32)), splat(12u32 as u32));
	v32 = add64(splat64(a0 as u64), cat_w(v30, R([vdupq_n_u32(0); 2])));
	v33 = mul_r(splat(2u32 as u32), a2);
	v34 = v15.wrapping_add(44u64);
	v35 = mul_r(splat(8u32 as u32), v33);
	v36 = { let mut b = bits(&v3); let mut o = [0; 8]; if b != 0 { let a = [(v34 as u64); 8]; let xs = words2(v35);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	{ let mut b = bits(&v3); if b != 0 { let a = [(v23 as u64); 8]; let xs = words2(v35);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v30, 1, v3, v36);
	v39 = (((v15 as u64)) as *const u32).read_unaligned();
	v40 = 8u32.wrapping_mul(v39);
	v42 = add_r(add_r(v14, splat(v40 as u32)), splat(16u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v42, 1, v3, v33);
	v46 = (((v15 as u64)) as *const u32).read_unaligned();
	v47 = 8u32.wrapping_mul(v46);
	v49 = add_r(add_r(v14, splat(v47 as u32)), splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v3, splat(0u32 as u32));
	v53 = (((v15 as u64)) as *const u32).read_unaligned();
	v54 = 8u32.wrapping_mul(v53);
	v56 = add_r(add_r(v14, splat(v54 as u32)), splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v56, 1, v3, a2);
	v60 = (((v15 as u64)) as *const u32).read_unaligned();
	v61 = 8u32.wrapping_mul(v60);
	v63 = add_r(add_r(v14, splat(v61 as u32)), splat(0u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v63, 1, v3, splat(0u32 as u32));
	v67 = (((v15 as u64)) as *const u32).read_unaligned();
	v68 = 8u32.wrapping_mul(v67);
	v70 = add_r(add_r(v14, splat(v68 as u32)), splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v70, 1, v3, splat(0u32 as u32));
	return ;
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7a7000004b7d723e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })));
				v35 = { let mut b = bits(&v27); let mut o = [0; 8]; if b != 0 { let _ix = words2(v11); let _ab: u64 = 0u64.wrapping_add((v9 as u64)); let xs = words2(v19); let ys = words2(orr_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `delta_group_scan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7ab0585da0637198(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v30: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = (fp as u64).wrapping_add(2560);
					v25 = (fp as u64).wrapping_add(6656);
					i3781a9c4516f6cdc(cx, fp.wrapping_add(3584), v0, v23, a3, a4, a5, v24.wrapping_sub(v25));
					v28 = any(&v16);
					if v28 {
						v34 = fla((fp as u64).wrapping_add(2560), 8);
						v35 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v35), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v40 = fla((fp as u64).wrapping_add(2564), 8);
				v41 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v42 = add_r(v12, v41);
				v43 = any(&v0);
				if v43 {
					v45 = v11.wrapping_add(a4);
					if v43 {
						if ((v45 < a2)) {
							(v11, v12) = (v45, v42);
							continue 'l3;
						} else {
							v30 = v42;
							break 'b4;
						}
					} else {
						v30 = v42;
						break 'b4;
					}
				} else {
					v30 = v42;
					break 'b4;
				}
			}
		} else {
			v30 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v30;
}

/// `ch_pv_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7ab4b9df984d170e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b5: {
		v3 = k;
		v10 = (l64(a0)[first(&v3) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a1)[first(&v3) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v3) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v3) & 7] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i81a5f757b1009c40(cx, fp.wrapping_add(10752), v3, a0, a1, a2, a3, a4, a5);
				v32 = i508db79e0b10ef90(cx, fp.wrapping_add(10752), v3, a0, a1, a2, a3, a4, a5, v31);
				v34 = lda_u32(add64(a1, splat64(424u64 as u64)), v3);
				v36 = ne64(v32, cat_w(v34, R([vdupq_n_u32(0); 2])));
				v37 = v36;
				v38 = and_r(v3, v37);
				v39 = any(&v38);
				if v39 {
					v46 = lda_u32(add64(a1, splat64(420u64 as u64)), v38);
					v49 = bsl_r(v38, ne64(v32, cat_w(v46, R([vdupq_n_u32(0); 2]))), v36);
					v52 = v49;
					break 'b6;
				} else {
					v52 = v36;
					break 'b6;
				}
			}
			v53 = v52;
			v54 = and_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				v58 = lda_u32(add64(a1, splat64(428u64 as u64)), v54);
				v61 = bsl_r(v54, ne64(v32, cat_w(v58, R([vdupq_n_u32(0); 2]))), v52);
				v43 = v61;
				break 'b5;
			} else {
				v43 = v52;
				break 'b5;
			}
		} else {
			v41 = i982bec50169d87c1(cx, fp.wrapping_add(0), v3, v10, v14, v19, v24, a4, a5);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7ae1d3d9fffc9097(cx: Cx) {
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
	i9468ed5e1c0f513e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `i128_min`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7b0b8638aaf88014(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<2>;
	let mut v7: i64;
	let mut v9: i64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v17: bool;
	let mut v15: bool;
	let mut v19: bool;
	let mut v24: u64;
	let mut v28: i64;
	let mut v29: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: u64;
	'b3: {
		v0 = k;
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		v12 = (v7 < v9);
		if v12 {
			v17 = v12;
			break 'b3;
		} else {
			v15 = (v7 == v9);
			if v15 {
				v19 = (v10 < v11);
				v17 = v19;
				break 'b3;
			} else {
				v17 = v15;
				break 'b3;
			}
		}
	}
	'b8: {
		if v17 {
			v24 = v10;
			break 'b8;
		} else {
			v24 = v11;
			break 'b8;
		}
	}
	'b11: {
		if v17 {
			v28 = v7;
			break 'b11;
		} else {
			v28 = v9;
			break 'b11;
		}
	}
	v29 = (fp as u64).wrapping_add(4096);
	(((v29.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v24);
	(((v29.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v28);
	v34 = (fp as u64).wrapping_add(1024);
	v36 = (fp as u64).wrapping_add(1536);
	v37 = a2.wrapping_add(v36);
	core::ptr::copy((v29 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
	return ;
}

