//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddce23a347a7147b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: bool) -> R<2> {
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
		v44 = ib9c49b678a185de4(cx, fp.wrapping_add(39424), v3, v35, v43);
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
						v87 = i56d1215936816878(cx, fp.wrapping_add(39424), v68, a0, a1, v44, v76, v85);
						v88 = a0.wrapping_add(200u64);
						v89 = if00f545094da7add(cx, fp.wrapping_add(39424), v68, v35, v88, v44);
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
									v114 = ibb1db32e260fdf8e(cx, fp.wrapping_add(39424), v104, a0, a1, a2, v89, a3, a4, a5, 0u32);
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
										i24fd5690fc2e3f96(cx, fp.wrapping_add(48640), v150, a0, v132, v166.wrapping_sub(v167));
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
								v156 = if00f545094da7add(cx, fp.wrapping_add(39424), v139, v35, v88, v44);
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
							i2a9d60733cd8a800(cx, fp.wrapping_add(39424), v139, a0, a1, a2, v44, v87, v191.wrapping_sub(v192));
							cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v139, 384);
							i3319521662b89231(cx, fp.wrapping_add(39424), v139, splat64(a0 as u64), a1, v189, a2, v44, v156);
							v197 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v139, v189);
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
															v235 = ia23709d09755f644(cx, fp.wrapping_add(39424), v224, a0, v132, v200);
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
													v243 = ic77ede918cccaea0(cx, fp.wrapping_add(50688), v232, a0, a1, a2, v44, v87, v200, splat(4294967295u32 as u32));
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
																v265 = i2343920a30a613f1(cx, fp.wrapping_add(39424), v261, a0, v35, v88, v44, v156, v87, v200, v188);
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
															v278 = id4f31eefebceb068(cx, fp.wrapping_add(39424), v275, a0, a1, a2, v200, splat((1i64 as i32) as u32), a4, a5, v202);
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
												v286 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v256, v189);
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
											v296 = ie4202c5aa9631b1e(cx, fp.wrapping_add(39424), v291, a0, a1, a2, v156, a3, a4, a5, v207);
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
					v305 = i982e8219f6a9b79f(cx, fp.wrapping_add(39424), v99, v35, v304, v44);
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
						v321 = ia2a2cc97e7eb1a01(cx, fp.wrapping_add(39424), v308, v304, v305);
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
							v347 = i84933b8803f657d7(cx, fp.wrapping_add(47616), v327, a0, v346);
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
												v370 = i4405edcdb8ec60ea(cx, fp.wrapping_add(39424), v366, a0);
												if ((v370 != 0u64)) {
													{ let b = bits(&v366); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v370.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b51;
												} else {
													break 'b51;
												}
											}
											'b65: {
												v378 = i080583d0a6723c00(cx, fp.wrapping_add(39424), v366, splat64(a0 as u64), a1, a2, v347, v351);
												v380 = ceq_r(v378, R([vdupq_n_u32(0); 2]));
												v381 = and_r(v366, v380);
												v382 = bic_r(v366, v381);
												v383 = bic_r(v382, v352);
												v384 = any(&v383);
												if v384 {
													v387 = lda_u64(add64(v347, splat64(600u64 as u64)), v383);
													v393 = lda_u32(add64(v347, add64(v387, mul64(splat64(4u64 as u64), cat_w(v351, R([vdupq_n_u32(0); 2]))))), v383);
													v394 = id4f31eefebceb068(cx, fp.wrapping_add(39424), v383, a0, a1, a2, v351, v393, a4, a5, v353);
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
									i24fd5690fc2e3f96(cx, fp.wrapping_add(48640), v444, a0, v435, v449.wrapping_sub(v450));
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
								v467 = ia21ef03dcb062649(cx, fp.wrapping_add(39424), v334, a0, a1);
								v468 = v466;
								v469 = i904b9bcac7a6f2e4(cx, fp.wrapping_add(39424), v334, v304, v468, v467);
								v470 = sub_r(R([vdupq_n_u32(0); 2]), v468);
								v471 = i904b9bcac7a6f2e4(cx, fp.wrapping_add(39424), v334, v304, v470, v467);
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
										i5e56dafe18d4ec34(cx, fp.wrapping_add(39424), v483, a0, v435, v495.wrapping_sub(v496));
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v483, 384);
										v500 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v483, v493);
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
															v523 = ic77ede918cccaea0(cx, fp.wrapping_add(39424), v519, a0, a1, a2, v44, v435, v504, v53);
															v524 = ceq_r(v523, R([vdupq_n_u32(0); 2]));
															v525 = v524;
															v526 = bic_r(v519, v525);
															v527 = any(&v526);
															if v527 {
																v530 = idf39202b1a66f8bb(cx, fp.wrapping_add(39424), v526, a0, a1, a2, v44, v504, (-1i64 as i32));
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
																	v542 = ib9f450eb72a599ca(cx, fp.wrapping_add(39424), v539, a0, a1, a2, v44, a6, v504, v470, v435, a4, a5, v506);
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
															v562 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v549, v493);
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
									v565 = i4405edcdb8ec60ea(cx, fp.wrapping_add(39424), v490, a0);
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
											i24fd5690fc2e3f96(cx, fp.wrapping_add(48640), v572, a0, v441, v580.wrapping_sub(v581));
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
													v615 = ia23709d09755f644(cx, fp.wrapping_add(39424), v604, a0, v441, v590);
													v616 = ceq_r(v615, R([vdupq_n_u32(0); 2]));
													v617 = v616;
													v618 = bic_r(v604, v617);
													v619 = any(&v618);
													if v619 {
														v621 = ic77ede918cccaea0(cx, fp.wrapping_add(39424), v618, a0, a1, a2, v44, v441, v590, v53);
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
														v631 = idf39202b1a66f8bb(cx, fp.wrapping_add(39424), v628, a0, a1, a2, v44, v590, (1i64 as i32));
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
															v643 = ib9f450eb72a599ca(cx, fp.wrapping_add(39424), v640, a0, a1, a2, v44, a6, v590, v468, v441, a4, a5, v592);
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
															i24fd5690fc2e3f96(cx, fp.wrapping_add(39424), v691, a0, v679, v696.wrapping_sub(v697));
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
																		i24fd5690fc2e3f96(cx, fp.wrapping_add(39424), v729, a0, v716, v735.wrapping_sub(v736));
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v729, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v729, v741, v717);
																		v743 = i19b045b2055f7c62(cx, fp.wrapping_add(39424), v729, v733);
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
																							v772 = i30e9219355adec9f(cx, fp.wrapping_add(39424), v761, splat64(a0 as u64), v733, splat(v747 as u32));
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v458));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								v780 = ia23709d09755f644(cx, fp.wrapping_add(39424), v777, a0, v742, v772);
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
																								v790 = ic77ede918cccaea0(cx, fp.wrapping_add(39424), v787, a0, a1, a2, v44, v435, v772, v53);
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
																								v800 = idf39202b1a66f8bb(cx, fp.wrapping_add(39424), v797, a0, a1, a2, v44, v772, (-1i64 as i32));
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
																									v812 = ib9f450eb72a599ca(cx, fp.wrapping_add(39424), v809, a0, a1, a2, v44, a6, v772, v470, v435, a4, a5, v749);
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
																		v863 = i23f6ee9bee4b1fd0(cx, fp.wrapping_add(39424), v852, a0, v435, v838);
																		v864 = ceq_r(v863, R([vdupq_n_u32(0); 2]));
																		v865 = v864;
																		v866 = bic_r(v852, v865);
																		v867 = any(&v866);
																		if v867 {
																			v869 = i23f6ee9bee4b1fd0(cx, fp.wrapping_add(39424), v866, a0, v441, v838);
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
																			v878 = i8f002250178e1036(cx, fp.wrapping_add(39424), v875, a0, a1, a2, v44, v435, v838, v53);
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
																			v888 = ib6025980cfe1b9d8(cx, fp.wrapping_add(39424), v885, a0, a1, a2, v44, v838, (-1i64 as i32));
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
																				v900 = i90228b01681e5255(cx, fp.wrapping_add(39424), v897, a0, a1, a2, v44, a6, v838, v470, v435, a4, a5, v840);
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

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idde3926e3f8d1b58(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = a3.wrapping_shl(12u32 as u32);
			v72 = v69;
			break 'b9;
		} else {
			v72 = 0u32;
			break 'b9;
		}
	}
	'b14: {
		if v67 {
			v74 = v36.wrapping_sub(v72);
			if ((4096u32 < v74)) {
				v78 = 4096u32;
				break 'b14;
			} else {
				v78 = v74;
				break 'b14;
			}
		} else {
			v78 = v36;
			break 'b14;
		}
	}
	v79 = v72.checked_div(128u32).unwrap_or(0);
	v85 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), splat(v79 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v86 = fla((fp as u64).wrapping_add(5120), 32);
	v87 = add64(splat64(a4 as u64), v86);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v72 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v78 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v85, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idde75b1633790ba9(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i8171b139c4df69cc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wn_relayout`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddea97540504f13f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) {
	let mut v8: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: bool;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v71: u64;
	let mut v72: R<2>;
	let mut v76: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: R<2>;
	let mut v89: u64;
	let mut v93: u64;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v115: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v146: bool;
	let mut v141: u32;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v183: u32;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v194: bool;
	let mut v486: R<2>;
	let mut v201: bool;
	let mut v198: bool;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v337: u32;
	let mut v207: bool;
	let mut v348: u32;
	let mut v340: u32;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v241: R<4>;
	let mut v243: u64;
	let mut v493: u64;
	let mut v244: R<4>;
	let mut v209: u32;
	let mut v210: R<2>;
	let mut v214: u32;
	let mut v215: R<4>;
	let mut v491: u64;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v224: u32;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v462: bool;
	let mut v248: u32;
	let mut v253: i64;
	let mut v256: i64;
	let mut v262: u32;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v269: u32;
	let mut v275: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v282: u32;
	let mut v286: u32;
	let mut v287: u32;
	let mut v288: u32;
	let mut v449: u32;
	let mut v374: bool;
	let mut v472: u32;
	let mut v475: u64;
	let mut v479: u64;
	let mut v259: u32;
	let mut v292: u32;
	let mut v452: u32;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v483: u32;
	let mut v300: u32;
	let mut v313: R<2>;
	let mut v317: u32;
	let mut v320: u32;
	let mut v417: R<4>;
	let mut v419: u64;
	let mut v496: u64;
	let mut v420: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v381: u32;
	let mut v382: R<4>;
	let mut v494: u64;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v393: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v402: R<4>;
	let mut v407: u32;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v310: i64;
	let mut v424: u32;
	let mut v429: i64;
	let mut v443: R<4>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v440: i64;
	let mut v441: R<4>;
	let mut v329: u32;
	let mut v446: u32;
	'b3: {
		v8 = k;
		v32 = a0.wrapping_add(352u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v34 = (v33 != 0u64);
		v35 = (((v32 as u64)) as *const u64).read_unaligned();
		if ((v35 != 0u64)) {
			v38 = (((v32 as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(7u32);
			v42 = (v40 & ((!7u32)));
			v45 = v42;
			break 'b3;
		} else {
			v45 = 0u32;
			break 'b3;
		}
	}
	v46 = 384u32.wrapping_add(v45);
	v47 = lda_u32(a1, v8);
	v50 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), v47)), splat(48u32 as u32));
	v51 = lda_u32(a1, v8);
	v55 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), add_r(v51, splat(1u32 as u32)))), splat(8u32 as u32));
	v56 = add64(a1, splat64(4u64 as u64));
	v57 = lda_u32(v56, v8);
	v59 = add_r(splat(64u32 as u32), mul_r(v57, v50));
	v60 = add64(a1, splat64(8u64 as u64));
	v61 = lda_u32(v60, v8);
	v63 = add_r(v59, mul_r(v61, v55));
	v66 = a0.wrapping_add(((v46.wrapping_add(0u32) as u64)));
	v67 = lda_u32(a1, v8);
	(((v66 as u64)) as *mut u32).write_unaligned((words2(v67)[last(&v8)] as u32));
	v71 = a0.wrapping_add(((v46.wrapping_add(4u32) as u64)));
	v72 = lda_u32(v56, v8);
	(((v71 as u64)) as *mut u32).write_unaligned((words2(v72)[last(&v8)] as u32));
	v76 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
	(((v76 as u64)) as *mut u32).write_unaligned(0u32);
	v80 = a0.wrapping_add(((v46.wrapping_add(12u32) as u64)));
	(((v80 as u64)) as *mut u32).write_unaligned(0u32);
	v84 = a0.wrapping_add(((v46.wrapping_add(16u32) as u64)));
	v85 = lda_u32(v60, v8);
	(((v84 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v8)] as u32));
	v89 = a0.wrapping_add(((v46.wrapping_add(20u32) as u64)));
	(((v89 as u64)) as *mut u32).write_unaligned(0u32);
	v93 = a0.wrapping_add(((v46.wrapping_add(24u32) as u64)));
	(((v93 as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(((v46.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(64u32);
	(((a0.wrapping_add(((v46.wrapping_add(32u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v59)[last(&v8)] as u32));
	(((a0.wrapping_add(((v46.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v8)] as u32));
	v109 = a0.wrapping_add(((v46.wrapping_add(40u32) as u64)));
	v111 = lda_u32(add64(a1, splat64(12u64 as u64)), v8);
	(((v109 as u64)) as *mut u32).write_unaligned((words2(v111)[last(&v8)] as u32));
	v115 = a0.wrapping_add(((v46.wrapping_add(44u32) as u64)));
	(((v115 as u64)) as *mut u32).write_unaligned(0u32);
	v119 = a0.wrapping_add(((v46.wrapping_add(48u32) as u64)));
	(((v119 as u64)) as *mut u32).write_unaligned(0u32);
	(v122, v123) = (v8, 0u32);
	'l4: loop {
		'b9: {
			v124 = any(&v122);
			if v124 {
				v126 = lda_u32(v56, v122);
				v128 = clt_r(splat(v123 as u32), v126);
				v129 = and_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					v133 = v46.wrapping_add(64u32);
					v135 = add_r(splat(v133 as u32), mul_r(splat(v123 as u32), v50));
					{ let i = words2(v135); stj_u32(v129, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v130 {
						v141 = v123.wrapping_add(1u32);
						(v122, v123) = (v129, v141);
						continue 'l4;
					} else {
						(v144, v145) = (v8, 0u32);
						break 'b9;
					}
				} else {
					(v144, v145) = (v8, 0u32);
					break 'b9;
				}
			} else {
				(v144, v145) = (v8, 0u32);
				break 'b9;
			}
		}
		'l9: loop {
			'b16: {
				v146 = any(&v144);
				if v146 {
					v149 = lda_u32(v60, v144);
					v151 = clt_r(splat(v145 as u32), v149);
					v152 = and_r(v144, v151);
					v153 = any(&v152);
					if v153 {
						v156 = add_r(splat(v46 as u32), v59);
						v158 = add_r(v156, mul_r(splat(v145 as u32), v55));
						{ let i = words2(v158); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v153 {
							v164 = v145.wrapping_add(1u32);
							(v144, v145) = (v152, v164);
							continue 'l9;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				} else {
					break 'b16;
				}
			}
			'b23: {
				if v34 {
					'b25: {
						v168 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
						v169 = 8u32.wrapping_mul(v168);
						v171 = 8u32.wrapping_add(v169).wrapping_add(48u32);
						v173 = 8u32.wrapping_mul(v168.wrapping_add(1u32));
						v175 = 8u32.wrapping_add(v173).wrapping_add(8u32);
						v176 = a0.wrapping_add(388u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						if ((0u32 < v177)) {
							v183 = 0u32;
							'l24: loop {
								'b32: {
									v185 = (((a0.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
									v186 = 384u32.wrapping_add(v185);
									v188 = v186.wrapping_add(v183.wrapping_mul(v171));
									v191 = (((a0.wrapping_add(((v188 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v191 != 1u32)) {
										break 'b32;
									} else {
										v201 = any(&v8);
										if v201 {
											(v205, v206) = (v8, 0u32);
											'l39: loop {
												'b54: {
													v207 = any(&v205);
													if v207 {
														v234 = lda_u32(a1, v205);
														v236 = clt_r(splat(v206 as u32), v234);
														v237 = and_r(v205, v236);
														v238 = any(&v237);
														if v238 {
															'b67: {
																v241 = fla((fp as u64).wrapping_add(3328), 4);
																v243 = ((v206 as u64)).wrapping_mul(8u64);
																v493 = v243.wrapping_shl(5u64 as u32);
																v244 = add64(v241, splat64(v493 as u64));
																if ((v206 < v168)) {
																	v248 = v188.wrapping_add(8u32);
																	v253 = (((a0.wrapping_add(((v248.wrapping_add(8u32.wrapping_mul(v206)) as u64))) as u64)) as *const i64).read_unaligned();
																	v256 = v253;
																	break 'b67;
																} else {
																	v256 = (0i64 as i64);
																	break 'b67;
																}
															}
															{ let v: R<4> = splat64(v256 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v237, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v237, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
															if v238 {
																v259 = v206.wrapping_add(1u32);
																(v205, v206) = (v237, v259);
																continue 'l39;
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
												'b69: {
													v209 = v46.wrapping_add(64u32);
													v210 = lda_u32(v56, v8);
													v214 = (((a0.wrapping_add(((v188.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v215 = fla((fp as u64).wrapping_add(3328), 4);
													v491 = (fp as u64).wrapping_add(3328);
													v216 = lda_u32(a1, v8);
													v217 = (words2(v210)[first(&v8) & 7] as u32);
													v218 = (words2(v50)[first(&v8) & 7] as u32);
													v219 = (words2(v216)[first(&v8) & 7] as u32);
													v220 = i2e797ffda5c45f01(cx, fp.wrapping_add(10752), v8, a0, v209, v217, v218, v214, v491, v219);
													v221 = (((v76 as u64)) as *const u32).read_unaligned();
													(((v76 as u64)) as *mut u32).write_unaligned(v221.wrapping_add(1u32));
													v224 = (((v80 as u64)) as *const u32).read_unaligned();
													(((v80 as u64)) as *mut u32).write_unaligned(v224.wrapping_add(1u32));
													v228 = v188.wrapping_add(8u32).wrapping_add(v169);
													v229 = add_r(v220, splat(8u32 as u32));
													v230 = lda_u32(a1, v8);
													v232 = add_r(v229, mul_r(splat(8u32 as u32), v230));
													if v201 {
														v262 = 0u32;
														'l68: loop {
															v263 = add_r(v232, splat(v262 as u32));
															v265 = add64(splat64(a0 as u64), cat_w(v263, R([vdupq_n_u32(0); 2])));
															v269 = (((a0.wrapping_add(((v228.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words2(v263); stj_u32(v8, splat(v269 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v201 {
																v292 = v262.wrapping_add(4u32);
																if v201 {
																	if ((v292 < 48u32)) {
																		v262 = v292;
																		continue 'l68;
																	} else {
																		break 'b69;
																	}
																} else {
																	break 'b69;
																}
															} else {
																break 'b69;
															}
														}
													} else {
														break 'b69;
													}
												}
												'b91: {
													v275 = (((a0.wrapping_add(((v228.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
													v279 = (((a0.wrapping_add(((v228.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
													v281 = (((a0.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
													v282 = 384u32.wrapping_add(v281);
													v286 = (((a0.wrapping_add(((v228.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v287 = v282.wrapping_add(v286);
													v288 = (((v115 as u64)) as *const u32).read_unaligned();
													if v201 {
														if ((0u32 < v279)) {
															v300 = 0u32;
															'l99: loop {
																v302 = add_r(add_r(splat(v46 as u32), v63), splat(v288 as u32));
																v303 = 8u32.wrapping_mul(v300);
																v304 = add_r(v302, splat(v303 as u32));
																v306 = add64(splat64(a0 as u64), cat_w(v304, R([vdupq_n_u32(0); 2])));
																v310 = (((a0.wrapping_add(((v287.wrapping_add(v303) as u64))) as u64)) as *const i64).read_unaligned();
																{ let i = words2(v304); stj_u64(v8, splat64(v310 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v201 {
																	v329 = v300.wrapping_add(1u32);
																	if v201 {
																		if ((v329 < v279)) {
																			v300 = v329;
																			continue 'l99;
																		} else {
																			break 'b91;
																		}
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															}
														} else {
															break 'b91;
														}
													} else {
														break 'b91;
													}
												}
												v313 = add_r(v232, splat(12u32 as u32));
												{ let i = words2(v313); stj_u32(v8, splat(v288 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v317 = 8u32.wrapping_mul(v275);
												(((v115 as u64)) as *mut u32).write_unaligned(v288.wrapping_add(v317));
												v320 = (((v119 as u64)) as *const u32).read_unaligned();
												(((v119 as u64)) as *mut u32).write_unaligned(v320.wrapping_add(v317));
												break 'b32;
											}
										} else {
											break 'b32;
										}
									}
								}
								v198 = any(&v8);
								if v198 {
									v337 = v183.wrapping_add(1u32);
									if v198 {
										v340 = (((v176 as u64)) as *const u32).read_unaligned();
										if ((v337 < v340)) {
											v183 = v337;
											continue 'l24;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
						} else {
							break 'b25;
						}
					}
					v194 = any(&v8);
					if v194 {
						'b42: {
							if v194 {
								v360 = a0.wrapping_add(400u64);
								v361 = (((v360 as u64)) as *const u32).read_unaligned();
								if ((0u32 < v361)) {
									v348 = 0u32;
									'l47: loop {
										'b62: {
											v350 = (((a0.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
											v351 = 384u32.wrapping_add(v350);
											v353 = v351.wrapping_add(v348.wrapping_mul(v175));
											v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u32).read_unaligned();
											if ((v356 != 1u32)) {
												break 'b62;
											} else {
												if v194 {
													(v372, v373) = (v8, 0u32);
													'l72: loop {
														'b96: {
															v374 = any(&v372);
															if v374 {
																v410 = lda_u32(a1, v372);
																v412 = cle_r(splat(v373 as u32), v410);
																v413 = and_r(v372, v412);
																v414 = any(&v413);
																if v414 {
																	'b104: {
																		v417 = fla((fp as u64).wrapping_add(3328), 4);
																		v419 = ((v373 as u64)).wrapping_mul(8u64);
																		v496 = v419.wrapping_shl(5u64 as u32);
																		v420 = add64(v417, splat64(v496 as u64));
																		if ((v373 < v168)) {
																			v424 = v353.wrapping_add(8u32);
																			v429 = (((a0.wrapping_add(((v424.wrapping_add(8u32.wrapping_mul(v373)) as u64))) as u64)) as *const i64).read_unaligned();
																			v443 = splat64(v429 as u64);
																			break 'b104;
																		} else {
																			v431 = lda_u32(a1, v413);
																			v433 = ceq_r(splat(v373 as u32), v431);
																			v434 = and_r(v413, v433);
																			v435 = bic_r(v413, v433);
																			v440 = (((base_on(&v434, (a0.wrapping_add(((v353.wrapping_add(8u32).wrapping_add(v169) as u64))) as u64)) as u64)) as *const i64).read_unaligned();
																			v441 = bsl_w(v435, splat64((0i64 as i64) as u64), splat64(v440 as u64));
																			v443 = v441;
																			break 'b104;
																		}
																	}
																	{ let v: R<4> = v443; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v413, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v413, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																	if v414 {
																		v446 = v373.wrapping_add(1u32);
																		(v372, v373) = (v413, v446);
																		continue 'l72;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
														v376 = add_r(splat(v46 as u32), v59);
														v377 = lda_u32(v60, v8);
														v381 = (((a0.wrapping_add(((v353.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v382 = fla((fp as u64).wrapping_add(3328), 4);
														v494 = (fp as u64).wrapping_add(3328);
														v383 = lda_u32(a1, v8);
														v384 = add_r(v383, splat(1u32 as u32));
														v385 = (words2(v376)[first(&v8) & 7] as u32);
														v386 = (words2(v377)[first(&v8) & 7] as u32);
														v387 = (words2(v55)[first(&v8) & 7] as u32);
														v388 = (words2(v384)[first(&v8) & 7] as u32);
														v389 = i2e797ffda5c45f01(cx, fp.wrapping_add(10752), v8, a0, v385, v386, v387, v381, v494, v388);
														v390 = (((v89 as u64)) as *const u32).read_unaligned();
														(((v89 as u64)) as *mut u32).write_unaligned(v390.wrapping_add(1u32));
														v393 = (((v93 as u64)) as *const u32).read_unaligned();
														(((v93 as u64)) as *mut u32).write_unaligned(v393.wrapping_add(1u32));
														v396 = add_r(v389, splat(8u32 as u32));
														v397 = lda_u32(a1, v8);
														v400 = add_r(v396, mul_r(splat(8u32 as u32), add_r(v397, splat(1u32 as u32))));
														v402 = add64(splat64(a0 as u64), cat_w(v400, R([vdupq_n_u32(0); 2])));
														v407 = (((a0.wrapping_add(((v353.wrapping_add(8u32).wrapping_add(v173) as u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(v400); stj_u32(v8, splat(v407 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b62;
													}
												} else {
													break 'b62;
												}
											}
										}
										if v194 {
											v449 = v348.wrapping_add(1u32);
											if v194 {
												v452 = (((v360 as u64)) as *const u32).read_unaligned();
												if ((v449 < v452)) {
													v348 = v449;
													continue 'l47;
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									}
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						}
						if v194 {
							(v460, v461) = (v8, 0u32);
							'l57: loop {
								v462 = any(&v460);
								if v462 {
									v464 = i5f722870d44ac171(cx, fp.wrapping_add(10752), v460, a1);
									v467 = clt_r(splat(v461 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v464.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }));
									v468 = and_r(v460, v467);
									v469 = any(&v468);
									if v469 {
										v472 = 8u32.wrapping_mul(v461);
										v475 = a0.wrapping_add(((384u32.wrapping_add(v472) as u64)));
										v479 = (((a0.wrapping_add(((v46.wrapping_add(v472) as u64))) as u64)) as *const u64).read_unaligned();
										(((v475 as u64)) as *mut u64).write_unaligned(v479);
										if v469 {
											v483 = v461.wrapping_add(1u32);
											(v460, v461) = (v468, v483);
											continue 'l57;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				} else {
					break 'b23;
				}
			}
			v181 = any(&v8);
			if v181 {
				v486 = i5f722870d44ac171(cx, fp.wrapping_add(10752), v8, a1);
				(((v32 as u64)) as *mut u64).write_unaligned((l64(cat_w(v486, R([vdupq_n_u32(0); 2])))[last(&v8)] as u64));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddf082d677611d29(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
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
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = cne_r(a3, splat(4294967295u32 as u32));
				v26 = v25;
				v27 = and_r(v0, v26);
				v28 = any(&v27);
				if v28 {
					v34 = ib72ef352124c490a(cx, fp.wrapping_add(1536), v27, a0, a1, a2, a3);
					v36 = bsl_r(v27, cgt_r(v34, splat(1u32 as u32)), v25);
					v39 = v36;
					break 'b6;
				} else {
					v39 = v25;
					break 'b6;
				}
			}
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = add_r(a3, splat(1u32 as u32));
			v47 = lda_u32_o(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v41);
			v50 = and_r(v39, clt_r(v42, v47));
			v51 = bic_r(v0, v50);
			v52 = bsl_r(v51, splat(4294967295u32 as u32), v42);
			v32 = v52;
			break 'b5;
		} else {
			v30 = i583a855c4ddd9baa(cx, fp.wrapping_add(0), v0, v9, v13, v18, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iddf22e2f1a6a545b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<2, 4>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32_o(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32_o(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32_o(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32_o(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 2]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v72 = lda_u32_o(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 2]))), v46);
				v76 = lda_u32_o(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 2]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i67a8d0f39222a9ba(cx, fp.wrapping_add(0), v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide00fd58e59f4457(cx: Cx) {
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
	if88dabc95c5f0ce8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide126c7bdd31319f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v2)] as u32));
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words2(mul_r(v44, a4))[last(&v2)] as u32));
	if ((a5 != 4294967295u32)) {
		(((a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(a5))) as u64))) as u64)) as *mut u32).write_unaligned((words2(a6)[last(&v2)] as u32));
		return ;
	} else {
		return ;
	}
}

/// `wave_head_window_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide1294bdfed05439(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wn_live_end`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide1ce251676d0ba0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: u64, a9: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v14: R<2>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v38: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v40: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<4>;
	let mut v72: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v109: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	'b3: {
		v3 = k;
		v112 = fla((fp as u64).wrapping_add(0), 4);
		v113 = (fp as u64).wrapping_add(0);
		v114 = a8.wrapping_sub(v113);
		v115 = add64(v112, splat64(v114 as u64));
		v116 = fla((fp as u64).wrapping_add(0), 4);
		v117 = (fp as u64).wrapping_add(0);
		v118 = a9.wrapping_sub(v117);
		v119 = add64(v116, splat64(v118 as u64));
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v19 = (l64(a0)[first(&v3) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			v25 = (fp as u64).wrapping_add(2560);
			v26 = (fp as u64).wrapping_add(5120);
			i4ef50ac2cef4cd80(cx, fp.wrapping_add(4096), v3, a0, a3, a4, v25.wrapping_sub(v26));
			(v35, v36, v37) = (v3, splat(if v18 { u32::MAX } else { 0 }), v14);
			break 'b3;
		} else {
			v30 = (fp as u64).wrapping_add(2560);
			v31 = (fp as u64).wrapping_add(5120);
			if4f878e25bcbb875(cx, fp.wrapping_add(4096), v3, v19, a3, a4, v30.wrapping_sub(v31));
			(v35, v36, v37) = (v3, splat(if v18 { u32::MAX } else { 0 }), v14);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v38 = any(&v35);
			if v38 {
				v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v45 = cgt_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v47 = any(&v46);
				if v47 {
					'b11: {
						if a7 {
							v52 = fla((fp as u64).wrapping_add(2560), 8);
							v53 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
							v57 = lda_u64(add64(a0, cat_w(add_r(v53, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v72 = v57;
							break 'b11;
						} else {
							v59 = fla((fp as u64).wrapping_add(2560), 8);
							v60 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
							v61 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v63 = cgt_r(v61, splat(1u32 as u32));
							v64 = bic_r(v46, v63);
							v70 = lda_u64(add64(a0, cat_w(add_r(v60, mul_r(splat(8u32 as u32), bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v46);
							v72 = v70;
							break 'b11;
						}
					}
					'b14: {
						v73 = i59b42e35f4bed637(cx, fp.wrapping_add(4096), v46, a0, a1, a2, a5, a6, v72);
						v74 = add_r(v73, splat(8u32 as u32));
						v76 = lda_u32(add64(a0, splat64(384u64 as u64)), v46);
						v82 = lda_u32(add64(a0, cat_w(add_r(v74, mul_r(splat(8u32 as u32), add_r(v76, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v46);
						v84 = cgt_r(v82, splat(0u32 as u32));
						v85 = and_r(v46, v84);
						v86 = any(&v85);
						if v86 {
							{ let v: R<4> = v72; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v118 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v89 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v36);
							v90 = orr_r(v37, v85);
							(v93, v94) = (v90, v89);
							break 'b14;
						} else {
							(v93, v94) = (v37, v36);
							break 'b14;
						}
					}
					v95 = bic_r(v46, v93);
					v96 = any(&v95);
					if v96 {
						'b19: {
							ieab0d5d3a3501865(cx, fp.wrapping_add(4096), v95, a0, v73);
							if a7 {
								v101 = fla((fp as u64).wrapping_add(2560), 8);
								v102 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v103 = id4a83c9e053fda91(cx, fp.wrapping_add(4096), v95, a0, v101, v102);
								v109 = v103;
								break 'b19;
							} else {
								v105 = fla((fp as u64).wrapping_add(2560), 8);
								v106 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v107 = i40a9ea08fcccce25(cx, fp.wrapping_add(4096), v95, a0, v105, v106);
								v109 = v107;
								break 'b19;
							}
						}
						{ let v = v109; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v95, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v35, v36, v37) = (v95, v94, v93);
						continue 'l3;
					} else {
						(v35, v36, v37) = (v95, v94, v93);
						continue 'l3;
					}
				} else {
					break 'b8;
				}
			} else {
				break 'b8;
			}
		}
		v40 = bic_r(v3, v37);
		return bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v36);
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide203106f9db5198(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
		v7 = i9f07df18b1ab11c1(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i9f07df18b1ab11c1(cx, fp.wrapping_add(2048), v12, a0, a1);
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

/// `wv_view_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide3152c1c7089808(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v20 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a3), 1);
		v21 = ceq_r(v20, splat(1u32 as u32));
		v23 = orr_r(v21, ceq_r(v20, splat(2u32 as u32)));
		v25 = orr_r(v23, ceq_r(v20, splat(3u32 as u32)));
		v27 = orr_r(v25, ceq_r(v20, splat(4u32 as u32)));
		v29 = orr_r(v27, ceq_r(v20, splat(10u32 as u32)));
		v30 = v29;
		v31 = and_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add_r(a3, splat(12u32 as u32));
			v37 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v34), 1);
			v40 = bsl_r(v31, ceq_r(and_r(v37, splat(255u32 as u32)), splat(255u32 as u32)), v29);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v29;
			break 'b3;
		}
	}
	v45 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v45 as u32), a2), splat(0u32 as u32))));
	v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v49), 1);
	v53 = i863c968f1e7abd2e(cx, fp.wrapping_add(3584), v1, a0, v52);
	v54 = ceq_r(v53, splat(0u32 as u32));
	v56 = orr_r(v54, ceq_r(v53, splat(5u32 as u32)));
	v58 = orr_r(v56, ceq_r(v53, splat(6u32 as u32)));
	v60 = orr_r(v58, ceq_r(v53, splat(10u32 as u32)));
	v62 = orr_r(v60, ceq_r(v53, splat(11u32 as u32)));
	return and_r(v62, ceq_r(v43, R([vdupq_n_u32(0); 2])));
}

/// `fx_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide45e8533183d9fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	v3 = k;
	v23 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(3584);
	v29 = a7.wrapping_add(v28);
	(((v29.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v29.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v29.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v29.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v29.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v29.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v29.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v23);
	(((v29.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v25);
	(((v29.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v27);
	(((v29.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `wave_head_claim`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide520033569ca9d8(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ic8afedb4e1e2a3e5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `reach`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ide5e70a0c2d208a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

