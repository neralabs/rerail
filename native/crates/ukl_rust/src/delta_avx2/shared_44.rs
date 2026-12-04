//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62190152e73d93d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: u64, a7: bool, a8: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v25: R<1>;
	let mut v36: bool;
	let mut v37: i32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v51: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v61: u32;
	let mut v67: bool;
	let mut v101: bool;
	let mut v69: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v126: bool;
	let mut v708: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v147: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v715: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v719: u64;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v308: R<1>;
	let mut v729: u32;
	let mut v730: R<1>;
	let mut v732: R<2>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v279: R<1>;
	let mut v329: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v331: R<1>;
	let mut v741: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v387: bool;
	let mut v244: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v254: u32;
	let mut v256: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v371: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v653: R<2>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v664: R<2>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v614: R<1>;
	let mut v666: u32;
	let mut v667: R<1>;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v673: u32;
	let mut v675: R<1>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<2>;
	let mut v686: R<1>;
	let mut v688: u32;
	let mut v689: R<1>;
	let mut v691: R<2>;
	let mut v696: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v698: R<2>;
	let mut v700: R<2>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v536: R<1>;
	let mut v590: R<1>;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v551: R<1>;
	let mut v588: R<1>;
	'b3: {
		v7 = k;
		v18 = 0u32;
		v20 = 0u64;
		v25 = R([vdupq_n_u32(0); 1]);
		v36 = false;
		v37 = 0i32;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if ((v41 == 64u32)) {
			v51 = 18446744073709551615u64;
			break 'b3;
		} else {
			v49 = 1u64.wrapping_shl(((v41 as u64)) as u32).wrapping_sub(1u64);
			v51 = v49;
			break 'b3;
		}
	}
	'b7: {
		if a7 {
			v55 = 0u32;
			'l6: loop {
				(((a6.wrapping_add(((v39.wrapping_add(88u32).wrapping_add(v55) as u64))) as u64)) as *mut u8).write_unaligned(0u8);
				v61 = v39.wrapping_add(152u32);
				(((a6.wrapping_add(((v61.wrapping_add(4u32.wrapping_mul(v55)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v67 = any(&v7);
				if v67 {
					v69 = v55.wrapping_add(1u32);
					if v67 {
						if ((v69 < 64u32)) {
							v55 = v69;
							continue 'l6;
						} else {
							(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					} else {
						(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b7;
					}
				} else {
					(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
		} else {
			(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v7, a2, v25, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(v18 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(0u32 as u32), splat64(v20 as u64), splat64(v20 as u64), splat64(v20 as u64), splat(v18 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b7;
		}
	}
	'l7: loop {
		'b16: {
			v101 = any(&v77);
			if v101 {
				v107 = ne64(v78, splat64(v51 as u64));
				v108 = and_r(v77, v107);
				v109 = any(&v108);
				if v109 {
					(v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125) = (v108, splat(0u32 as u32), v78, v79, v80, v81, v82, v83, v84, v85, v86, splat(if false { u32::MAX } else { 0 }));
					'l19: loop {
						'b29: {
							v126 = any(&v114);
							if v126 {
								v142 = clt_r(v115, splat(v41 as u32));
								v143 = and_r(v114, v142);
								v144 = any(&v143);
								if v144 {
									'b40: {
										v147 = cat_w(v115, R([vdupq_n_u32(0); 1]));
										v151 = ne64(and_r(shrv64(v116, and_r(lo::<1, 2>(v147), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v152 = and_r(v143, v151);
										v153 = bic_r(v143, v152);
										v154 = bic_r(v153, v117);
										v155 = any(&v154);
										if v155 {
											'b46: {
												v158 = fla(cx.fp as u64 + 13056, 4);
												v159 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v154, splat64(a0 as u64), splat64(a1 as u64), v115, v116, v158);
												v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(8 * r))));
												v161 = ceq_r(v160, splat(0u32 as u32));
												v162 = v161;
												v163 = bic_r(v154, v162);
												v164 = any(&v163);
												if v164 {
													v180 = ia9114fed63dc3836(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, a1, v115, v116);
													v182 = bsl_r(v163, ceq_r(v180, R([vdupq_n_u32(0); 1])), v161);
													v185 = v182;
													break 'b46;
												} else {
													v185 = v161;
													break 'b46;
												}
											}
											v186 = v185;
											v187 = and_r(v154, v186);
											v188 = orr_r(v152, v187);
											v189 = bic_r(v154, v188);
											v190 = bic_r(v189, v117);
											v191 = any(&v190);
											if v191 {
												v193 = fla(cx.fp as u64 + 13312, 48);
												v194 = fla(cx.fp as u64 + 14848, 48);
												i4283fb677769c8db(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v190, a0, a1, v115, v116);
												v196 = fla(cx.fp as u64 + 34304, 48);
												cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v190, 48);
												cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v190, 48);
												v199 = fla(cx.fp as u64 + 13356, 48);
												v200 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
												v202 = ceq_r(v200, splat(0u32 as u32));
												v203 = and_r(v190, v202);
												v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v118);
												v205 = orr_r(v117, v203);
												v206 = bic_r(v190, v188);
												v207 = bic_r(v206, v205);
												v208 = any(&v207);
												if v208 {
													'b71: {
														v211 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v207, v193, v119, v120);
														v212 = bsl_w(v207, v211, v119);
														v213 = fla(cx.fp as u64 + 13320, 48);
														v214 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
														v215 = ge64(splat64(4294967295u64 as u64), v120);
														v218 = and_r(v215, ge64(splat64(4294967295u64 as u64), v214));
														v219 = and_r(v207, v218);
														v222 = bsl_w(v219, shr64(mul64(v120, v214), (16u64 as u32) % 64), v121);
														v223 = bic_r(v207, v188);
														v224 = bic_r(v223, v219);
														v225 = any(&v224);
														if v225 {
															v229 = ge64(v120, v214);
															v230 = and_r(v224, v229);
															v231 = bic_r(v224, v229);
															v233 = bsl_w(v231, v214, bsl_w(v230, v120, v122));
															v235 = bsl_w(v231, v120, bsl_w(v230, v214, v123));
															v237 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v224, shr64(v233, (16u64 as u32) % 64), v235);
															v238 = bsl_w(v224, v237, v222);
															(v241, v242, v243) = (v238, v233, v235);
															break 'b71;
														} else {
															(v241, v242, v243) = (v222, v122, v123);
															break 'b71;
														}
													}
													'b82: {
														v244 = bsl_w(v207, v241, v120);
														if a7 {
															v246 = v39.wrapping_add(88u32);
															v247 = add_r(splat(v246 as u32), v115);
															v249 = add64(splat64(a6 as u64), cat_w(v247, R([vdupq_n_u32(0); 1])));
															v250 = fla(cx.fp as u64 + 13352, 48);
															v251 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
															{ let i = words1(v247); stj_u8(v207, and_r(v251, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v254 = v39.wrapping_add(152u32);
															v256 = add_r(splat(v254 as u32), mul_r(splat(4u32 as u32), v115));
															v258 = add64(splat64(a6 as u64), cat_w(v256, R([vdupq_n_u32(0); 1])));
															v259 = fla(cx.fp as u64 + 13336, 48);
															v260 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v262 = lt64(splat64(4294967295u64 as u64), v260);
															v263 = and_r(v207, v262);
															v264 = bic_r(v207, v262);
															v265 = bsl_r(v263, splat(4294967295u32 as u32), v124);
															v266 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
															v268 = bsl_r(v264, (lo::<1, 2>(v266)), v265);
															{ let i = words1(v256); stj_u32(v207, v268, |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v272 = v268;
															break 'b82;
														} else {
															v272 = v124;
															break 'b82;
														}
													}
													v275 = bsl_w(v207, orr_r(v116, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v147), splat(63)))), v116);
													v276 = bsl_r(v207, splat(if true { u32::MAX } else { 0 }), v125);
													(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v205, v275, v204, v212, v244, v241, v242, v243, v272, v276);
													break 'b40;
												} else {
													(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v205, v116, v204, v119, v120, v121, v122, v123, v124, v125);
													break 'b40;
												}
											} else {
												(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v117, v116, v118, v119, v120, v121, v122, v123, v124, v125);
												break 'b40;
											}
										} else {
											(v167, v168, v169, v170, v171, v172, v173, v174, v175, v176) = (v117, v116, v118, v119, v120, v121, v122, v123, v124, v125);
											break 'b40;
										}
									}
									v177 = bic_r(v143, v167);
									v178 = any(&v177);
									if v178 {
										v279 = bsl_r(v177, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125) = (v177, v279, v168, v167, v169, v170, v171, v172, v173, v174, v175, v176);
										continue 'l19;
									} else {
										(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v167, v176, v168, v169, v170, v171, v172, v173, v174, v175);
										break 'b29;
									}
								} else {
									(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v117, v125, v116, v118, v119, v120, v121, v122, v123, v124);
									break 'b29;
								}
							} else {
								(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v117, v125, v116, v118, v119, v120, v121, v122, v123, v124);
								break 'b29;
							}
						}
						'b43: {
							v138 = bic_r(v108, v128);
							v139 = any(&v138);
							if v139 {
								v282 = v129;
								v283 = and_r(v138, v282);
								v284 = bic_r(v138, v283);
								v285 = bic_r(v284, v128);
								v286 = any(&v285);
								if v286 {
									v310 = fla(cx.fp as u64 + 13056, 48);
									{ let i = words1(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v312 = fla(cx.fp as u64 + 13064, 48);
									{ let i = words1(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v314 = fla(cx.fp as u64 + 13072, 48);
									{ let i = words1(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v316 = fla(cx.fp as u64 + 13080, 48);
									{ let i = words1(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v318 = fla(cx.fp as u64 + 13088, 48);
									{ let i = words1(iota(0)); stj_u64(v285, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v320 = fla(cx.fp as u64 + 13096, 48);
									{ let i = words1(iota(0)); stj_u32(v285, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v322 = fla(cx.fp as u64 + 13100, 48);
									{ let i = words1(iota(0)); stj_u32(v285, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v326, v327, v328) = (v285, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l49: loop {
										'b61: {
											v329 = any(&v326);
											if v329 {
												v333 = clt_r(v327, splat(v41 as u32));
												v336 = and_r(v333, ceq_r(v328, R([vdupq_n_u32(0); 1])));
												v337 = and_r(v326, v336);
												v338 = any(&v337);
												if v338 {
													'b72: {
														v344 = eq64(and_r(shrv64(v130, and_r(lo::<1, 2>(cat_w(v327, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v345 = v344;
														v346 = and_r(v337, v345);
														v347 = any(&v346);
														if v347 {
															v350 = if5af480c41aacf64(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v346, a0, a1, v327);
															v351 = bsl_r(v346, v350, v344);
															v354 = v351;
															break 'b72;
														} else {
															v354 = v344;
															break 'b72;
														}
													}
													'b83: {
														v355 = v354;
														v356 = and_r(v337, v355);
														v357 = any(&v356);
														if v357 {
															v359 = ia9114fed63dc3836(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v356, a0, a1, v327, v130);
															v360 = bsl_r(v356, v359, v354);
															v363 = v360;
															break 'b83;
														} else {
															v363 = v354;
															break 'b83;
														}
													}
													v364 = v363;
													v365 = and_r(v337, v364);
													v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v328);
													v367 = bic_r(v337, v128);
													v368 = any(&v367);
													if v368 {
														v371 = bsl_r(v367, add_r(v327, splat(1u32 as u32)), v327);
														(v326, v327, v328) = (v367, v371, v366);
														continue 'l49;
													} else {
														v331 = v366;
														break 'b61;
													}
												} else {
													v331 = v328;
													break 'b61;
												}
											} else {
												v331 = v328;
												break 'b61;
											}
										}
										(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386) = (v285, splat(0u32 as u32), v87, v128, v131, splat(4294967295u32 as u32), v88, v89, splat(if false { u32::MAX } else { 0 }), v90, v91, v92, v93);
										'l68: loop {
											'b81: {
												v387 = any(&v374);
												if v387 {
													v404 = clt_r(v375, splat(64u32 as u32));
													v405 = and_r(v374, v404);
													v406 = any(&v405);
													if v406 {
														'b90: {
															v410 = ceq_r(a3, splat(2u32 as u32));
															v411 = and_r(v405, v410);
															v412 = bic_r(v405, v410);
															v413 = v39.wrapping_add(24u32);
															v414 = add_r(splat(v413 as u32), v375);
															v417 = ld_u8(base_on(&v411, 0u64.wrapping_add((v43 as u64))), ix_on(v411, v414), 1);
															v420 = bsl_r(v412, v375, bsl_r(v411, v417, v376));
															v421 = cge_r(v420, splat(v41 as u32));
															v426 = orr_r(v421, ne64(and_r(shrv64(v130, and_r(lo::<1, 2>(cat_w(v420, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v427 = v426;
															v428 = bic_r(v405, v427);
															v429 = any(&v428);
															if v429 {
																v432 = if5af480c41aacf64(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, a1, v420);
																v434 = bsl_r(v428, ceq_r(v432, R([vdupq_n_u32(0); 1])), v426);
																v437 = v434;
																break 'b90;
															} else {
																v437 = v426;
																break 'b90;
															}
														}
														'b99: {
															v438 = v437;
															v439 = and_r(v405, v438);
															v440 = bic_r(v405, v439);
															v441 = bic_r(v440, v377);
															v442 = any(&v441);
															if v442 {
																'b101: {
																	v444 = v331;
																	v445 = and_r(v441, v444);
																	v446 = any(&v445);
																	if v446 {
																		v462 = ia9114fed63dc3836(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v445, a0, a1, v420, v130);
																		v464 = bsl_r(v445, ceq_r(v462, R([vdupq_n_u32(0); 1])), v331);
																		v467 = v464;
																		break 'b101;
																	} else {
																		v467 = v331;
																		break 'b101;
																	}
																}
																v468 = v467;
																v469 = and_r(v441, v468);
																v470 = orr_r(v439, v469);
																v471 = bic_r(v441, v470);
																v472 = bic_r(v471, v377);
																v473 = any(&v472);
																if v473 {
																	v475 = fla(cx.fp as u64 + 15616, 48);
																	v476 = fla(cx.fp as u64 + 17152, 48);
																	i4283fb677769c8db(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v472, a0, a1, v420, v130);
																	v478 = fla(cx.fp as u64 + 34304, 48);
																	cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v472, 48);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v472, 48);
																	v481 = fla(cx.fp as u64 + 15660, 48);
																	v482 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																	v484 = ceq_r(v482, splat(0u32 as u32));
																	v485 = and_r(v472, v484);
																	v486 = bsl_r(v485, splat(if false { u32::MAX } else { 0 }), v378);
																	v487 = orr_r(v377, v485);
																	v488 = bic_r(v472, v470);
																	v489 = bic_r(v488, v487);
																	v490 = any(&v489);
																	if v490 {
																		'b115: {
																			v493 = fla(cx.fp as u64 + 18688, 4);
																			v494 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v489, splat64(a0 as u64), splat64(a1 as u64), v420, v130, v493);
																			v495 = cne_r(v494, splat(0u32 as u32));
																			v496 = and_r(v495, splat(1));
																			v498 = ceq_r(v379, splat(4294967295u32 as u32));
																			v499 = and_r(v489, v498);
																			v500 = bic_r(v489, v498);
																			v501 = bsl_r(v499, splat((1i64 as i32) as u32), v380);
																			v502 = any(&v500);
																			if v502 {
																				'b118: {
																					v506 = cne_r(a3, splat(1u32 as u32));
																					v507 = and_r(v500, v506);
																					v508 = bic_r(v500, v506);
																					v509 = bsl_r(v507, splat((0i64 as i32) as u32), v381);
																					v510 = any(&v508);
																					if v510 {
																						'b123: {
																							v525 = and_r(v495, ceq_r(v382, R([vdupq_n_u32(0); 1])));
																							v526 = v525;
																							v527 = bic_r(v508, v526);
																							v528 = any(&v527);
																							if v528 {
																								'b124: {
																									v539 = ceq_r(v496, and_r(v382, splat(1)));
																									v540 = v539;
																									v541 = and_r(v527, v540);
																									v542 = any(&v541);
																									if v542 {
																										v553 = fla(cx.fp as u64 + 19968, 48);
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v541, 48);
																										v555 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v556 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v541, v555, 65536u64);
																										v557 = fla(cx.fp as u64 + 19976, 48);
																										v558 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v559 = add64(v556, v558);
																										v561 = lt64(v559, v556);
																										v562 = and_r(v541, v561);
																										v563 = bic_r(v541, v561);
																										v565 = bsl_w(v563, v559, bsl_w(v562, splat64(18446744073709551615u64 as u64), v383));
																										v566 = bsl_w(v541, v565, v384);
																										cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v541, 48);
																										v568 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																										v569 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v541, v568, 65536u64);
																										v570 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																										v571 = add64(v569, v570);
																										v573 = lt64(v571, v569);
																										v574 = and_r(v541, v573);
																										v575 = bic_r(v541, v573);
																										v577 = bsl_w(v575, v571, bsl_w(v574, splat64(18446744073709551615u64 as u64), v385));
																										v578 = bsl_w(v541, v577, v386);
																										v580 = bsl_r(v541, lt64(v566, v578), v539);
																										(v583, v584, v585, v586, v587) = (v580, v565, v566, v577, v578);
																										break 'b124;
																									} else {
																										(v583, v584, v585, v586, v587) = (v539, v383, v384, v385, v386);
																										break 'b124;
																									}
																								}
																								v588 = bsl_r(v527, v583, v525);
																								(v545, v546, v547, v548, v549) = (v588, v584, v585, v586, v587);
																								break 'b123;
																							} else {
																								(v545, v546, v547, v548, v549) = (v525, v383, v384, v385, v386);
																								break 'b123;
																							}
																						}
																						v551 = bsl_r(v508, and_r(v545, splat(1)), v509);
																						(v531, v532, v533, v534, v535) = (v551, v546, v547, v548, v549);
																						break 'b118;
																					} else {
																						(v531, v532, v533, v534, v535) = (v509, v383, v384, v385, v386);
																						break 'b118;
																					}
																				}
																				v536 = bsl_r(v500, v531, v501);
																				(v513, v514, v515, v516, v517, v518) = (v536, v531, v532, v533, v534, v535);
																				break 'b115;
																			} else {
																				(v513, v514, v515, v516, v517, v518) = (v501, v381, v383, v384, v385, v386);
																				break 'b115;
																			}
																		}
																		v520 = cne_r(v513, R([vdupq_n_u32(0); 1]));
																		v521 = and_r(v489, v520);
																		v522 = any(&v521);
																		if v522 {
																			v590 = bsl_r(v521, v420, v379);
																			v591 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v521, v591, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v593 = fla(cx.fp as u64 + 15624, 48);
																			v594 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v521, v594, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v596 = fla(cx.fp as u64 + 15632, 48);
																			v597 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v521, v597, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v599 = fla(cx.fp as u64 + 15640, 48);
																			v600 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v521, v600, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v602 = fla(cx.fp as u64 + 15648, 48);
																			v603 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v521, v603, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v605 = fla(cx.fp as u64 + 15656, 48);
																			v606 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v521, v606, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v608 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v521, v608, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v610 = bsl_r(v521, v495, v382);
																			(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v487, v486, v590, v513, v514, v610, v515, v516, v517, v518);
																			break 'b99;
																		} else {
																			(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v487, v486, v379, v513, v514, v382, v515, v516, v517, v518);
																			break 'b99;
																		}
																	} else {
																		(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v487, v486, v379, v380, v381, v382, v383, v384, v385, v386);
																		break 'b99;
																	}
																} else {
																	(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v377, v378, v379, v380, v381, v382, v383, v384, v385, v386);
																	break 'b99;
																}
															} else {
																(v449, v450, v451, v452, v453, v454, v455, v456, v457, v458) = (v377, v378, v379, v380, v381, v382, v383, v384, v385, v386);
																break 'b99;
															}
														}
														v459 = bic_r(v405, v449);
														v460 = any(&v459);
														if v460 {
															v614 = bsl_r(v459, add_r(v375, splat(1u32 as u32)), v375);
															(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386) = (v459, v614, v420, v449, v450, v451, v452, v453, v454, v455, v456, v457, v458);
															continue 'l68;
														} else {
															(v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399) = (v449, v451, v450, v454, v420, v452, v453, v455, v456, v457, v458);
															break 'b81;
														}
													} else {
														(v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399) = (v377, v379, v378, v382, v376, v380, v381, v383, v384, v385, v386);
														break 'b81;
													}
												} else {
													(v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399) = (v377, v379, v378, v382, v376, v380, v381, v383, v384, v385, v386);
													break 'b81;
												}
											}
											v400 = bic_r(v285, v389);
											v401 = any(&v400);
											if v401 {
												v618 = ceq_r(v390, splat(4294967295u32 as u32));
												v619 = and_r(v400, v618);
												v620 = bsl_r(v619, splat(if false { u32::MAX } else { 0 }), v391);
												v621 = orr_r(v389, v619);
												v622 = bic_r(v400, v283);
												v623 = bic_r(v622, v621);
												v624 = any(&v623);
												if v624 {
													'b100: {
														v628 = ceq_r(v392, R([vdupq_n_u32(0); 1]));
														v629 = and_r(v623, v628);
														v631 = bsl_r(v629, add_r(v94, splat(1u32 as u32)), v94);
														v632 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v623, v310, v132, v133);
														v633 = bsl_w(v623, v632, v132);
														v634 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
														v635 = ge64(splat64(4294967295u64 as u64), v133);
														v638 = and_r(v635, ge64(splat64(4294967295u64 as u64), v634));
														v639 = and_r(v623, v638);
														v642 = bsl_w(v639, shr64(mul64(v133, v634), (16u64 as u32) % 64), v95);
														v643 = bic_r(v623, v283);
														v644 = bic_r(v643, v639);
														v645 = any(&v644);
														if v645 {
															v649 = ge64(v133, v634);
															v650 = and_r(v644, v649);
															v651 = bic_r(v644, v649);
															v653 = bsl_w(v651, v634, bsl_w(v650, v133, v96));
															v655 = bsl_w(v651, v133, bsl_w(v650, v634, v97));
															v657 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v644, shr64(v653, (16u64 as u32) % 64), v655);
															v658 = bsl_w(v644, v657, v642);
															(v661, v662, v663) = (v658, v653, v655);
															break 'b100;
														} else {
															(v661, v662, v663) = (v642, v96, v97);
															break 'b100;
														}
													}
													'b108: {
														v664 = bsl_w(v623, v661, v133);
														if a7 {
															v666 = v39.wrapping_add(88u32);
															v667 = add_r(splat(v666 as u32), v390);
															v669 = add64(splat64(a6 as u64), cat_w(v667, R([vdupq_n_u32(0); 1])));
															v670 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
															{ let i = words1(v667); stj_u8(v623, and_r(v670, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v673 = v39.wrapping_add(152u32);
															v675 = add_r(splat(v673 as u32), mul_r(splat(4u32 as u32), v390));
															v677 = add64(splat64(a6 as u64), cat_w(v675, R([vdupq_n_u32(0); 1])));
															v678 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v680 = lt64(splat64(4294967295u64 as u64), v678);
															v681 = and_r(v623, v680);
															v682 = bic_r(v623, v680);
															v683 = bsl_r(v681, splat(4294967295u32 as u32), v98);
															v684 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
															v686 = bsl_r(v682, (lo::<1, 2>(v684)), v683);
															{ let i = words1(v675); stj_u32(v623, v686, |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v688 = v39.wrapping_add(24u32);
															v689 = add_r(splat(v688 as u32), v99);
															v691 = add64(splat64(a6 as u64), cat_w(v689, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v689); stj_u8(v623, and_r(v390, splat(0xff)), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v696 = v686;
															break 'b108;
														} else {
															v696 = v98;
															break 'b108;
														}
													}
													v698 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v390, R([vdupq_n_u32(0); 1]))), splat(63)));
													v700 = bsl_w(v623, orr_r(v100, v698), v100);
													v702 = bsl_w(v623, orr_r(v130, v698), v130);
													v704 = bsl_r(v623, add_r(v99, splat(1u32 as u32)), v99);
													(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v621, v702, v620, v633, v664, v393, v394, v395, v396, v397, v398, v399, v631, v661, v662, v663, v696, v704, v700);
													break 'b43;
												} else {
													(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v621, v130, v620, v132, v133, v393, v394, v395, v396, v397, v398, v399, v94, v95, v96, v97, v98, v99, v100);
													break 'b43;
												}
											} else {
												(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v389, v130, v391, v132, v133, v393, v394, v395, v396, v397, v398, v399, v94, v95, v96, v97, v98, v99, v100);
												break 'b43;
											}
										}
									}
								} else {
									(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v128, v130, v131, v132, v133, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100);
									break 'b43;
								}
							} else {
								(v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307) = (v128, v130, v131, v132, v133, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100);
								break 'b43;
							}
						}
						v308 = bic_r(v108, v289);
						(v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100) = (v308, v290, v289, v291, v292, v293, v134, v135, v136, v137, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307);
						continue 'l7;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b26: {
			v103 = bic_r(v7, v79);
			v104 = any(&v103);
			if v104 {
				'b32: {
					if a7 {
						if v104 {
							(v717, v718) = (0u32, v99);
							'l37: loop {
								'b50: {
									v719 = (v717 as u64);
									v723 = eq64(and_r(shr64(v100, (v719 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v724 = and_r(v103, v723);
									v725 = any(&v724);
									if v725 {
										v729 = v39.wrapping_add(24u32);
										v730 = add_r(splat(v729 as u32), v718);
										v732 = add64(splat64(a6 as u64), cat_w(v730, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v730); stj_u8(v724, splat(((v717 as u8)) as u32), |j| ((0u64.wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v736 = bsl_r(v724, add_r(v718, splat(1u32 as u32)), v718);
										v739 = v736;
										break 'b50;
									} else {
										v739 = v718;
										break 'b50;
									}
								}
								if v104 {
									v741 = v717.wrapping_add(1u32);
									if v104 {
										if ((v741 < 64u32)) {
											(v717, v718) = (v741, v739);
											continue 'l37;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(((a4 as u64)) as *mut u64).write_unaligned((l64(v81)[last(&v103)] as u64));
				(((a5 as u64)) as *mut u32).write_unaligned((words1(v94)[last(&v103)] as u32));
				(((a8 as u64)) as *mut u32).write_unaligned((words1(v99)[last(&v103)] as u32));
				v715 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v80);
				v708 = v715;
				break 'b26;
			} else {
				v708 = v80;
				break 'b26;
			}
		}
		return v708;
	}
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62385acdb57e0339(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v11 as u32));
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v15 as u32));
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v22 as u32));
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v25 as u32));
		v27 = fla(cx.fp as u64 + 7168, 168);
		v28 = (l64(v12)[first(&v3)] as u64);
		v30 = eq64(v12, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(v16)[first(&v3)] as u64);
		v34 = eq64(v16, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(v23)[first(&v3)] as u64);
		v39 = eq64(v23, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(v26)[first(&v3)] as u64);
		v44 = eq64(v26, splat64(v42 as u64));
		v45 = bic_r(v3, v44);
		v46 = orr_r(v41, v45);
		v47 = any(&v46);
		if v47 {
			i197c7adfb14b000c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		} else {
			i32abb3c3c24eb45c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v28, splat64(v13 as u64), v32, splat64(v18 as u64), splat64(v20 as u64), v37, v42);
			v54 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		}
	}
	v57 = fla(cx.fp as u64 + 12800, 168);
	cpy(at((cx.fp as u64 + 12800), iota(0), 168), at((cx.fp as u64 + 7168), iota(0), 168), &v3, 168);
	return ;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i624addd0cc9679a9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: u32;
	v1 = k;
	v12 = (l64(a0)[first(&v1)] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = (l64(a1)[first(&v1)] as u64);
	v18 = eq64(a1, splat64(v16 as u64));
	v19 = bic_r(v1, v18);
	v20 = orr_r(v15, v19);
	v21 = (l64(a2)[first(&v1)] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v1, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a3)[first(&v1)] as u64);
	v28 = eq64(a3, splat64(v26 as u64));
	v29 = bic_r(v1, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		'b5: {
			v33 = fla(cx.fp as u64 + 12800, 24);
			v34 = fla(cx.fp as u64 + 13568, 24);
			v35 = any(&v19);
			if v35 {
				ifafab74a93c61f81(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
				v40 = fla(cx.fp as u64 + 19968, 24);
				cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
				break 'b5;
			} else {
				ic98096a45308656e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v16, a4);
				v44 = fla(cx.fp as u64 + 19968, 24);
				cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12800), iota(0), 24), at((cx.fp as u64 + 13568), iota(0), 24), &v1, 24);
		v48 = fla(cx.fp as u64 + 14336, 48);
		zro(at((cx.fp as u64 + 14336), iota(0), 48), &v1, 48);
		v50 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
		v51 = i554658ea4bab4a98(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v50);
		{ let i = words1(iota(0)); stj_u64(v1, v51, |j| (((cx.fp as u64 + 14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v53 = fla(cx.fp as u64 + 14344, 48);
		v54 = fla(cx.fp as u64 + 12804, 24);
		v55 = ld_u32(((cx.fp as u64 + 12804)) as *const u8, iota(0), 24);
		v56 = id90ddbae59018860(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v55);
		v57 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
		v58 = id90ddbae59018860(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v57);
		{ let i = words1(iota(0)); stj_u64(v1, sub64(v56, v58), |j| (((cx.fp as u64 + 14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v62 = fla(cx.fp as u64 + 14352, 48);
		v63 = fla(cx.fp as u64 + 12812, 24);
		v64 = ld_u32(((cx.fp as u64 + 12812)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v64, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 14360, 48);
		v68 = fla(cx.fp as u64 + 12816, 24);
		v69 = ld_u32(((cx.fp as u64 + 12816)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v69, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 14368, 48);
		v73 = fla(cx.fp as u64 + 12808, 24);
		v74 = ld_u32(((cx.fp as u64 + 12808)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v74, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 14376, 48);
		v78 = fla(cx.fp as u64 + 12820, 24);
		v79 = ld_u32(((cx.fp as u64 + 12820)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u64(v1, cat_w(v79, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64 + 14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v83 = 0u32;
		'l6: loop {
			v85 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
			v86 = lo::<1, 2>(v85);
			v88 = ((v83 as u64)).wrapping_mul(8u64);
			v90 = ld_u64(((cx.fp as u64 + 14336).wrapping_add((v88 as u64))) as *const u8, iota(0), 48);
			v91 = add_r(v86, splat(40u32 as u32));
			v93 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v91, a4, v83, v90);
			v94 = any(&v1);
			if v94 {
				v96 = v83.wrapping_add(1u32);
				if v94 {
					if ((v96 < 6u32)) {
						v83 = v96;
						continue 'l6;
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
		i925e77212d1cae94(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, v26, a4);
		return ;
	}
}

/// `wv_writer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62748fc48f4a8930(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = ia9898c186307c6bc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i629333951635fb3a(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v52: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v309: R<2>;
	let mut v310: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v318: R<1>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v327: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v366: R<2>;
	let mut v340: u32;
	let mut v345: u32;
	let mut v347: u64;
	let mut v351: u32;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v361: u32;
	let mut v368: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v52 = 0u64;
		v56 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v96 = (cx.fp as u64 + 71680);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v16, v14, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v16, v14, v99);
			v107 = v12.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v13.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v15.wrapping_add(v116);
			v118 = v16.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v43.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 216);
				v166 = fla(cx.fp as u64 + 36096, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v93, v107, v110, false);
				v168 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v10, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v10, 216);
				v171 = fla(cx.fp as u64 + 43008, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v93, v173);
				v175 = fla(cx.fp as u64 + 29396, 216);
				v176 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v177 = fla(cx.fp as u64 + 45056, 64);
				v179 = splat(if ((v174 == v174)) { u32::MAX } else { 0 });
				v180 = bic_r(v10, v179);
				v181 = any(&v180);
				if v181 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, splat64(v174 as u64), v176);
					v184 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v10, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v174, v176);
					v188 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v10, 64);
				v192 = (((v172 as u64)) as *const u32).read_unaligned();
				v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v93, v192);
				v194 = fla(cx.fp as u64 + 47360, 104);
				v196 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v197 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v93, v196);
				v198 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v10, 64);
				v200 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v203 = fla(cx.fp as u64 + 50688, 104);
				v205 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v206 = bic_r(v10, v205);
				v207 = (l64(v165)[first(&v10)] as u64);
				v209 = eq64(v165, splat64(v207 as u64));
				v210 = bic_r(v10, v209);
				v211 = orr_r(v206, v210);
				v212 = any(&v211);
				if v212 {
					if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, splat64(v197 as u64), v165, v202);
					v215 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v10, 104);
					break 'b31;
				} else {
					ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v10, v197, v207, v202);
					v219 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v10, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v10, 104);
			v223 = fla(cx.fp as u64 + 54784, 216);
			cpy(at((cx.fp as u64 + 54784), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v10, 216);
			v225 = fla(cx.fp as u64 + 61696, 64);
			cpy(at((cx.fp as u64 + 61696), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v10, 64);
			v227 = fla(cx.fp as u64 + 63744, 104);
			cpy(at((cx.fp as u64 + 63744), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v10, 104);
			v229 = fla(cx.fp as u64 + 71168, 64);
			cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 61696), iota(0), 64), &v10, 64);
			v231 = ld_u64(((cx.fp as u64 + 71168)) as *const u8, iota(0), 64);
			v233 = lda_u32(add64(v231, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v235, v236, v237, v238, v239, v240) = (0u32, splat64(v52 as u64), splat(v45 as u32), splat(v45 as u32), splat64(v52 as u64), 0u64);
			'l32: loop {
				'b35: {
					v243 = add_r(splat(v119.wrapping_mul(64u32).wrapping_add(v235) as u32), v91);
					v245 = clt_r(add_r(splat(v235 as u32), v91), splat(64u32 as u32));
					v248 = and_r(v245, clt_r(v243, v233));
					v249 = any(&v248);
					if v249 {
						v251 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 64);
						v252 = fla(cx.fp as u64 + 61732, 64);
						v253 = ld_u32(((cx.fp as u64 + 61732)) as *const u8, iota(0), 64);
						v254 = mul_r(splat(4u32 as u32), v243);
						v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 1]))), v248);
						v259 = i4dc37cba6babc503(Cx { fp: cx.fp.wrapping_add(71168), ..cx }, v248, v223, v258);
						v260 = bsl_w(v248, v259, splat64(0u64 as u64));
						v261 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 64);
						v262 = fla(cx.fp as u64 + 61736, 64);
						v263 = ld_u32(((cx.fp as u64 + 61736)) as *const u8, iota(0), 64);
						v267 = lda_u32(add64(v261, cat_w(add_r(v263, v254), R([vdupq_n_u32(0); 1]))), v248);
						v269 = ceq_r(v267, splat(1u32 as u32));
						v270 = and_r(v248, v269);
						v271 = bic_r(v248, v269);
						v272 = bsl_w(v270, v260, v236);
						v274 = bsl_w(v271, sub64(splat64(0u64 as u64), v260), v272);
						v275 = bsl_w(v248, v274, splat64(0u64 as u64));
						(v278, v279) = (v275, v274);
						break 'b35;
					} else {
						(v278, v279) = (splat64(0u64 as u64), v236);
						break 'b35;
					}
				}
				v280 = fla(cx.fp as u64 + 69632, 16);
				v281 = and_r(v91, splat(7));
				v282 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
				v283 = v92.checked_div(8u32).unwrap_or(0);
				(v285, v286, v287, v288) = (v278, 1u32, v237, v238);
				'l36: loop {
					v289 = lo::<1, 2>(v285);
					v290 = { let v = words1(v289); let l = words1(splat(v286 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v291 = iota(cx.lid0 % 32);
					v293 = cge_r(v291, splat(v286 as u32));
					v294 = bic_r(v10, v293);
					v296 = bsl_r(v294, v289, bsl_r(v293, v290, v287));
					v298 = lo::<1, 2>(shr64(v285, (32u64 as u32) % 64));
					v299 = { let v = words1(v298); let l = words1(splat(v286 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v301 = bsl_r(v294, v298, bsl_r(v293, v299, v288));
					v303 = shl64(cat_w(v301, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v305 = orr_r(v303, cat_w(v296, R([vdupq_n_u32(0); 1])));
					v307 = cge_r(v281, splat(v286 as u32));
					v309 = bsl_w(v307, add64(v285, v305), v285);
					v310 = v286.wrapping_shl(1u32 as u32);
					if ((v310 < 8u32)) {
						(v285, v286, v287, v288) = (v309, v310, v296, v301);
						continue 'l36;
					} else {
						'b41: {
							v315 = ceq_r(v281, splat(7u32 as u32));
							v316 = any(&v315);
							if v316 {
								v318 = mul_r(splat(2u32 as u32), v282);
								v321 = add64(splat64(v44 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v318); stj_u32(v315, (lo::<1, 2>(v309)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v324 = add_r(v318, splat(1u32 as u32));
								v327 = add64(splat64(v44 as u64), mul64(cat_w(v324, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v324); stj_u32(v315, (lo::<1, 2>(shr64(v309, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v283)) {
								(v336, v337, v338, v339) = (0u32, v239, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v340 = 2u32.wrapping_mul(v336);
									v345 = (((v44.wrapping_add((((v340.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v347 = ((v345 as u64)).wrapping_shl(32u64 as u32);
									v351 = (((v44.wrapping_add((((v340 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v353 = (v347 | ((v351 as u64)));
									v355 = clt_r(splat(v336 as u32), v282);
									v356 = bic_r(v10, v355);
									v358 = bsl_w(v356, splat64(0u64 as u64), bsl_w(v355, splat64(v353 as u64), v337));
									v359 = add64(v338, v358);
									v360 = v339.wrapping_add(v353);
									v361 = v336.wrapping_add(1u32);
									if ((v361 < v283)) {
										(v336, v337, v338, v339) = (v361, v358, v359, v360);
										continue 'l44;
									} else {
										(v364, v365, v366) = (v359, v360, v358);
										break 'b45;
									}
								}
							} else {
								(v364, v365, v366) = (splat64(0u64 as u64), 0u64, v239);
								break 'b45;
							}
						}
						'b50: {
							v368 = fla(cx.fp as u64 + 73728, 16);
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v364, v309), v278), |j| (((cx.fp as u64 + 73728)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v372 = fla(cx.fp as u64 + 73736, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v365 as u64), |j| (((cx.fp as u64 + 73736)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v374 = fla(cx.fp as u64 + 74240, 16);
							cpy(at((cx.fp as u64 + 74240), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v10, 16);
							v376 = fla(cx.fp as u64 + 70144, 16);
							cpy(at((cx.fp as u64 + 70144), iota(0), 16), at((cx.fp as u64 + 74240), iota(0), 16), &v10, 16);
							cpy(at((cx.fp as u64 + 69632), iota(0), 16), at((cx.fp as u64 + 70144), iota(0), 16), &v10, 16);
							if v249 {
								v384 = ld_u64(((cx.fp as u64 + 63744)) as *const u8, iota(0), 104);
								v385 = fla(cx.fp as u64 + 63752, 104);
								v386 = ld_u32(((cx.fp as u64 + 63752)) as *const u8, iota(0), 104);
								v390 = add64(v384, cat_w(add_r(v386, mul_r(splat(8u32 as u32), v243)), R([vdupq_n_u32(0); 1])));
								v391 = ld_u64(((cx.fp as u64 + 69632)) as *const u8, iota(0), 16);
								sta_u64(v390, v248, add64(splat64(v240 as u64), v391));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v396 = fla(cx.fp as u64 + 69640, 16);
						v397 = ld_u64(((cx.fp as u64 + 69640)) as *const u8, iota(0), 16);
						v398 = (((cx.fp as u64 + 69640).wrapping_add(first(&v10) as u64 * 16)) as *const u64).read_unaligned();
						v399 = v240.wrapping_add(v398);
						v400 = v235.wrapping_add(v92);
						if ((v400 < 64u32)) {
							(v235, v236, v237, v238, v239, v240) = (v400, v279, v296, v301, v366, v399);
							continue 'l32;
						} else {
							if v122 {
								v405 = ld_u64(((cx.fp as u64 + 63744)) as *const u8, iota(0), 104);
								v406 = fla(cx.fp as u64 + 63756, 104);
								v407 = ld_u32(((cx.fp as u64 + 63756)) as *const u8, iota(0), 104);
								sta_u64(add64(v405, cat_w(add_r(v407, splat(8u32.wrapping_mul(v119) as u32)), R([vdupq_n_u32(0); 1]))), v121, splat64(v399 as u64));
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62ada3a4ebdbddf5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v23 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v27);
			v40 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62c227620ba5be04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla(cx.fp as u64 + 6656, 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla(cx.fp as u64 + 18432, 368);
			id133b61e0ec5ff94(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, a0, a4, a1, v27, a3);
			v30 = fla(cx.fp as u64 + 61440, 368);
			cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v15, 368);
			cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v15, 368);
			v33 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, v18);
			v34 = bsl_r(v15, v33, splat(4294967295u32 as u32));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v37;
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62c849c44113d0ea(cx: Cx) {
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
	i369f1a186c31a5d5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6333e29487732ff5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i037ec2e5a64395d9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibff4815f13f4af7c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6334c1c6abf96181(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					ia791e621683bb86e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
					break 'b6;
				} else {
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
			v67 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v3);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					v77 = lda_u32(add64(v75, splat64(20u64 as u64)), v72);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v72, 64);
					v79 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v81 = lda_u32(add64(v79, splat64(0u64 as u64)), v72);
					v83 = cgt_r(v77, v81);
					v84 = bic_r(v72, v83);
					v85 = bsl_r(v84, v81, v77);
					v86 = fla(cx.fp as u64 + 25600, 216);
					v87 = (l64(v24)[first(&v72)] as u64);
					v89 = eq64(v24, splat64(v87 as u64));
					v90 = bic_r(v72, v89);
					v91 = any(&v90);
					if v91 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v95 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v87);
						v99 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v102 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v103 = fla(cx.fp as u64 + 32512, 216);
					if v91 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v106 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v87);
						v110 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v114 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v115 = add_r(v102, v114);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v72, 64);
				v117 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v119 = lda_u32(add64(v117, splat64(4u64 as u64)), v72);
				v120 = mul_r(v115, v119);
				v122 = cgt_r(v85, v120);
				v123 = bic_r(v72, v122);
				v125 = bsl_r(v72, bsl_r(v123, v120, v85), splat(0u32 as u32));
				v30 = v125;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ief59ecc29770b537(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63554419cbcabfff(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 216);
				v21 = fla(cx.fp as u64 + 14336, 216);
				v22 = any(&v12);
				if v22 {
					ia791e621683bb86e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, a1, a2, false);
					v29 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v1, 216);
					break 'b6;
				} else {
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v9, a1, a2, false);
					v33 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v1, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v1, 216);
				v37 = fla(cx.fp as u64 + 21248, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7636, 216);
				v42 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v43 = fla(cx.fp as u64 + 23296, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v1, a0, splat(v59 as u32));
			v61 = fla(cx.fp as u64 + 21260, 64);
			v62 = ld_u32(((cx.fp as u64 + 21260)) as *const u8, iota(0), 64);
			v26 = v62;
			break 'b5;
		} else {
			v24 = i805d7314a6a98596(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63603a72d6505629(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, a1, splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 6400, 80);
					v25 = fla(cx.fp as u64 + 8960, 80);
					i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v20, 80);
					v30 = fla(cx.fp as u64 + 6444, 80);
					v31 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla(cx.fp as u64 + 6448, 80);
					v36 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla(cx.fp as u64 + 6452, 80);
					v47 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6379501084a5f227(cx: Cx) {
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
	i73d3b841a483b1c7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63985b0f78fce335(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i17e135776d81a944(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i63e7be0f45e00326(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63cc8193cf5ed31f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: bool;
	let mut v24: i32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v133: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	'b5: {
		v3 = k;
		v15 = false;
		v24 = 0i32;
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v29 = a0.wrapping_add(208u64);
		v30 = fla(cx.fp as u64 + 13312, 48);
		cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v3, 48);
		v32 = fla(cx.fp as u64 + 13356, 48);
		v33 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
		v34 = ceq_r(v33, splat(2u32 as u32));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla(cx.fp as u64 + 13348, 48);
		v38 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
		v40 = and_r(v34, ceq_r(v38, splat(1u32 as u32)));
		v41 = v40;
		v42 = and_r(v3, v41);
		v43 = fla(cx.fp as u64 + 13344, 48);
		v44 = ld_u32(((cx.fp as u64 + 13344)) as *const u8, iota(0), 48);
		v47 = and_r(v40, cne_r(v44, splat(0u32 as u32)));
		v48 = and_r(v3, v47);
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla(cx.fp as u64 + 10496, 4);
			{ let i = words1(iota(0)); stj_u32(v49, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v54 = i7d947723b8842a62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v49, splat64(a0 as u64), a1, a2, v52);
			v56 = ceq_r(v54, splat(4294967295u32 as u32));
			v57 = and_r(v49, v56);
			v58 = orr_r(v48, v57);
			v59 = bic_r(v49, v58);
			v60 = any(&v59);
			if v60 {
				v65 = fla(cx.fp as u64 + 18944, 48);
				cpy(at((cx.fp as u64 + 18944), iota(0), 48), [(v29 as u64); 8], &v59, 48);
				v67 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
				v68 = fla(cx.fp as u64 + 18968, 48);
				v69 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v75 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v59, a0, v74);
				v77 = lda_u32(add64(v75, splat64(344u64 as u64)), v59);
				v78 = sub_r(v77, splat(1u32 as u32));
				v79 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v59, a0);
				v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v54), 1);
				(v85, v86, v87, v88, v89, v90, v91) = (v59, v82, splat(v24 as u32), v58, splat(if v15 { u32::MAX } else { 0 }), splat(a6 as u32), splat(a6 as u32));
				'l6: loop {
					'b11: {
						v92 = any(&v85);
						if v92 {
							v101 = cne_r(v86, splat(0u32 as u32));
							v102 = and_r(v85, v101);
							v103 = any(&v102);
							if v103 {
								'b16: {
									v106 = sub_r(v86, splat(1u32 as u32));
									v107 = i86009055df2966fa(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v102, splat64(a0 as u64), a1, v75, v106);
									v108 = v107;
									v109 = and_r(v102, v108);
									v110 = any(&v109);
									if v110 {
										if ((v79 != 0u64)) {
											{ let b = bits(&v109); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v117 = lda_u64(add64(v75, splat64(600u64 as u64)), v102);
									v118 = mul_r(splat(4u32 as u32), v106);
									v123 = lda_u32(add64(v75, add64(v117, cat_w(v118, R([vdupq_n_u32(0); 1])))), v102);
									v124 = bsl_r(v102, v123, v87);
									v126 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v124.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v127 = and_r(v102, v126);
									v128 = bic_r(v102, v127);
									v129 = bic_r(v128, v88);
									v130 = any(&v129);
									if v130 {
										'b22: {
											cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v129, 48);
											v137 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
											v138 = ceq_r(v137, splat(4u32 as u32));
											v139 = v138;
											v140 = and_r(v129, v139);
											v141 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
											v144 = bsl_r(v129, and_r(v138, ceq_r(v141, splat(1u32 as u32))), v89);
											v145 = v144;
											v146 = and_r(v129, v145);
											v147 = any(&v146);
											if v147 {
												v157 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v146, v75, v106, v78);
												v160 = bsl_r(v146, lt64s(splat64(((v28 as i64)) as u64), v157), v144);
												v163 = v160;
												break 'b22;
											} else {
												v163 = v144;
												break 'b22;
											}
										}
										v164 = v163;
										v165 = and_r(v129, v164);
										v166 = orr_r(v127, v165);
										v167 = bic_r(v129, v166);
										v168 = bic_r(v167, v88);
										v169 = any(&v168);
										if v169 {
											v171 = i4f4d7e2d0469adf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v168, splat64(a0 as u64), a1, v75, v106);
											v173 = ceq_r(v171, R([vdupq_n_u32(0); 1]));
											v174 = and_r(v168, v173);
											v175 = orr_r(v166, v174);
											v176 = bic_r(v168, v175);
											v177 = bic_r(v176, v88);
											v178 = any(&v177);
											if v178 {
												v182 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v177, splat64(a0 as u64), a1, orr_r(v106, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v90);
												v183 = bsl_r(v177, v182, v90);
												if a3 {
													v186 = bsl_r(v177, v182, v91);
													v187 = orr_r(v88, v177);
													(v150, v151, v152, v153) = (v187, v144, v183, v186);
													break 'b21;
												} else {
													(v150, v151, v152, v153) = (v88, v144, v183, v91);
													break 'b21;
												}
											} else {
												(v150, v151, v152, v153) = (v88, v144, v90, v91);
												break 'b21;
											}
										} else {
											(v150, v151, v152, v153) = (v88, v144, v90, v91);
											break 'b21;
										}
									} else {
										(v150, v151, v152, v153) = (v88, v89, v90, v91);
										break 'b21;
									}
								}
								v154 = bic_r(v102, v150);
								v155 = any(&v154);
								if v155 {
									v190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10496)) as *const u32).add(8 * r))));
									v191 = add_r(v190, v118);
									v194 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v154, v191), 1);
									v195 = bsl_r(v154, v194, v86);
									(v85, v86, v87, v88, v89, v90, v91) = (v154, v195, v124, v150, v151, v152, v153);
									continue 'l6;
								} else {
									(v94, v95, v96) = (v150, v152, v153);
									break 'b11;
								}
							} else {
								(v94, v95, v96) = (v88, v90, v91);
								break 'b11;
							}
						} else {
							(v94, v95, v96) = (v88, v90, v91);
							break 'b11;
						}
					}
					v97 = bic_r(v59, v94);
					v98 = bsl_r(v97, v95, v96);
					v63 = v98;
					break 'b5;
				}
			} else {
				v63 = splat(a6 as u32);
				break 'b5;
			}
		} else {
			v63 = splat(a6 as u32);
			break 'b5;
		}
	}
	return v63;
}

