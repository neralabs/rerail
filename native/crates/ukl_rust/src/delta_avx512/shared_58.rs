//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7921f3fe0e2b5763(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: u64, a7: bool, a8: u64) -> R<1> {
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
												v159 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v154, splat64(a0 as u64), splat64(a1 as u64), v115, v116, v158);
												v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(16 * r))));
												v161 = ceq_r(v160, splat(0u32 as u32));
												v162 = v161;
												v163 = bic_r(v154, v162);
												v164 = any(&v163);
												if v164 {
													v180 = if090d67bc08f2254(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, a1, v115, v116);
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
												ia85bd76b85080ab2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v190, a0, a1, v115, v116);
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
														v211 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v207, v193, v119, v120);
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
															v237 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v224, shr64(v233, (16u64 as u32) % 64), v235);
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
															v350 = i62f364dfcaf68fcb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v346, a0, a1, v327);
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
															v359 = if090d67bc08f2254(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v356, a0, a1, v327, v130);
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
																v432 = i62f364dfcaf68fcb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v428, a0, a1, v420);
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
																		v462 = if090d67bc08f2254(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v445, a0, a1, v420, v130);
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
																	ia85bd76b85080ab2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v472, a0, a1, v420, v130);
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
																			v494 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v489, splat64(a0 as u64), splat64(a1 as u64), v420, v130, v493);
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
																										v556 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v541, v555, 65536u64);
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
																										v569 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v541, v568, 65536u64);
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
														v632 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v623, v310, v132, v133);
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
															v657 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v644, shr64(v653, (16u64 as u32) % 64), v655);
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

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7924df658adcfc78(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793f7625d79e2902(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79513429236a21fa(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 216);
				v26 = fla(cx.fp as u64 + 14336, 216);
				v27 = any(&v17);
				if v27 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v4, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 46080, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v4, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
				v42 = fla(cx.fp as u64 + 21248, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7636, 216);
				v47 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v48 = fla(cx.fp as u64 + 23296, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 29184, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, splat(v64 as u32));
			v66 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
			v67 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
			v68 = add64(v66, splat64(12u64 as u64));
			v69 = lda_u32(v68, v4);
			v71 = cge_r(v69, v67);
			v72 = and_r(v4, v71);
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(16u32 as u32), v69);
				sta_u32(v68, v73, v76);
				v78 = add64(v66, splat64(16u64 as u64));
				v79 = lda_u32(v78, v73);
				sta_u32(v78, v73, eor_r(v79, splat(1u32 as u32)));
				v83 = bsl_r(v73, clt_r(v76, v67), splat(if false { u32::MAX } else { 0 }));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = id1eab39c457f1947(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79941631c13d2067(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v18 = fla(cx.fp as u64 + 7680, 80);
	v19 = fla(cx.fp as u64 + 10240, 80);
	idb05026c0fb1dd2d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v15);
	v21 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v25, v26, v27, v28, v29, v30, v31) = (v2, a1, splat(0u32 as u32), splat(v9 as u32), splat64(v13 as u64), splat(v9 as u32), v10);
	'l1: loop {
		'b6: {
			v32 = fla(cx.fp as u64 + 7728, 80);
			v33 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v34 = fla(cx.fp as u64 + 7724, 80);
			v35 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v36 = sub_r(v33, v35);
			v37 = ic1966bf68aac5a23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v25, v18);
			v38 = add_r(v36, v37);
			v39 = clt_r(v26, v38);
			v40 = add_r(v27, splat(1u32 as u32));
			v43 = orr_r(v39, ceq_r(v40, splat(v17 as u32)));
			v44 = and_r(v25, v43);
			v45 = any(&v44);
			if v45 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words1(cge_r(v26, v36))[last(&v44)] != 0) as u8));
					v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v49 {
						v59 = fla(cx.fp as u64 + 7696, 80);
						v60 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v61 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v63 = lda_u32(add64(v61, splat64(8u64 as u64)), v44);
						v64 = bsl_r(v44, v63, v28);
						v67 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v44, v60, 0u32, sub_r(add_r(v64, v26), v36), splat(1u32 as u32), 0u64);
						v69 = bsl_w(v44, v67, v29);
						v71 = bsl_r(v44, (lo::<1, 2>(v69)), v30);
						(v77, v78, v79) = (v71, v64, v69);
						break 'b7;
					} else {
						v73 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
						v75 = bsl_r(v44, add_r(v73, v26), v30);
						(v77, v78, v79) = (v75, v28, v29);
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v77)[last(&v44)] as u32));
				v81 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v44, 80);
				v83 = orr_r(v31, v44);
				(v52, v53, v54, v55) = (v83, v78, v79, v77);
				break 'b6;
			} else {
				(v52, v53, v54, v55) = (v31, v28, v29, v30);
				break 'b6;
			}
		}
		'b10: {
			v56 = bic_r(v25, v52);
			v57 = any(&v56);
			if v57 {
				v86 = bsl_r(v56, sub_r(v26, v38), v26);
				v87 = fla(cx.fp as u64 + 7732, 80);
				v88 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
				v89 = fla(cx.fp as u64 + 13568, 80);
				i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v56, a0, v88);
				cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v56, 80);
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v56, 80);
				v95 = v86;
				break 'b10;
			} else {
				v95 = v26;
				break 'b10;
			}
		}
		if v57 {
			v97 = bsl_r(v56, v40, v27);
			if v57 {
				(v25, v26, v27, v28, v29, v30, v31) = (v56, v95, v97, v53, v54, v55, v52);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79ac2136d2ff7ba9(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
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
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a3)[first(&v0)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 144);
				v21 = fla(cx.fp as u64 + 12032, 144);
				v22 = any(&v12);
				if v22 {
					i7a11c3d9ff0fc1e1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v29 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v9, a1, a2);
					v33 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v38 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v39 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v38 as u32));
			v40 = fla(cx.fp as u64 + 7560, 144);
			v41 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
			v42 = v41;
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				v46 = fla(cx.fp as u64 + 7552, 144);
				v47 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
				v48 = fla(cx.fp as u64 + 7532, 144);
				v49 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
				v52 = lda_u32(add64(v39, cat_w(v47, R([vdupq_n_u32(0); 1]))), v43);
				v54 = clt_r(v52, v49);
				v55 = bic_r(v43, v54);
				v57 = bsl_r(v43, bsl_r(v55, splat(0u32 as u32), v49), splat(0u32 as u32));
				v26 = v57;
				break 'b5;
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = if5d08b7b59d54157(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79b84f9db7f6ad1e(cx: Cx) {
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
	i243dfeeb10677ba9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79e90bfb2fc83bd7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i9873c623b742452b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, splat64(a3 as u64));
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a048718575f9c03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i4409db83efe9329f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `ord_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a11c3d9ff0fc1e1(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v67: u32;
	let mut v69: bool;
	let mut v132: u32;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	'b3: {
		v2 = k;
		v8 = 0u32;
		v20 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
		v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v23 as u32));
		v25 = fla(cx.fp as u64 + 6912, 144);
		v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v28 = fla(cx.fp as u64 + 11520, 80);
		v29 = (l64(a0)[first(&v2)] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			i410364107f662e32(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v27 as u32));
			v36 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			idb05026c0fb1dd2d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v29, v27);
			v40 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v44 = fla(cx.fp as u64 + 7008, 144);
	v45 = (cx.fp as u64 + 6152);
	v46 = (((v45 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v46 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v49, v50) = (0u32, v8);
	'l4: loop {
		'b9: {
			v51 = add64(v25, splat64(80u64 as u64));
			v53 = ((v49 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			v55 = (((v45 as u64)) as *const u32).read_unaligned();
			v57 = splat(if ((v49 < v55)) { u32::MAX } else { 0 });
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v57);
			v60 = (((base_on(&v58, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v67 = if any(&v59) { 0u32 } else { (if any(&v58) { ((((v60.wrapping_shr(((16u32.wrapping_mul(v49) as u64)) as u32) as u32)) & 65535u32)) } else { v50 }) };
			{ let i = words1(iota(0)); stj_u32(v2, splat(v67 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v69 = any(&v2);
			if v69 {
				v132 = v49.wrapping_add(1u32);
				if v69 {
					if ((v132 < 4u32)) {
						(v49, v50) = (v132, v67);
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v71 = fla(cx.fp as u64 + 7016, 144);
		v72 = (cx.fp as u64 + 6156);
		v73 = (((v72 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v73 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 7048, 144);
		v76 = (((v72 as u64)) as *const u32).read_unaligned();
		v77 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v79 = fla(cx.fp as u64 + 19552, 104);
		v80 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v81 = add64(v77, splat64(80u64 as u64));
		v82 = (l64(v24)[first(&v2)] as u64);
		v83 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v84 = ib5371e5676834e6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v82, splat(v76 as u32), v83, v81);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v84, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v87 = fla(cx.fp as u64 + 7020, 144);
		v88 = fla(cx.fp as u64 + 6960, 144);
		v89 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v90 = fla(cx.fp as u64 + 6956, 144);
		v91 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v89, v91), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v94 = fla(cx.fp as u64 + 7024, 144);
		v95 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v95, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v100 = fla(cx.fp as u64 + 7028, 144);
		v102 = lda_u64(add64(v24, splat64(352u64 as u64)), v2);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<1, 2>(v102))), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v106 = fla(cx.fp as u64 + 7032, 144);
		v107 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v107, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v110 = fla(cx.fp as u64 + 7036, 144);
		v111 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v112 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v114 = add_r(mul_r(splat(4u32 as u32), v112), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v111, and_r(v114, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 7040, 144);
		v120 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v121 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v120, mul_r(splat(8u32 as u32), v121)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 7044, 144);
		v126 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v126, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v129 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `po_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a1bfa7e35913bf5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: i64;
	let mut v17: i64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = ie19f3dffa37b13b6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, a2);
		v21 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 2u32);
		v22 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 3u32);
		v23 = ieb77dcd2f0dcc4d9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, v21, v22, a3);
		(((a4 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v26 = ceq_r(v23, splat(4294967295u32 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v32 = i8a72ba7e1c07f34f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v28, a0, v15, cat_w(v23, R([vdupq_n_u32(0); 1])), a4);
			v33 = bsl_r(v28, v32, splat(0u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a2e09e2dbe96703(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a3f49b9df624ce5(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `by_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a5967751226e40e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v21: R<1>;
	let mut v52: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v10 as u64) as *mut u8, 104); }
	(v13, v14, v15, v16) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = (cx.fp as u64 + 96);
				v26 = (((v25 as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v14, splat(v26 as u32));
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = v10.wrapping_add(80u64);
					v36 = add64(splat64(v33 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v37 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v38 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v40 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v52 = bsl_r(v47, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v47, v52, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a6d67ba0c4f2031(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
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
				if ((0u32 < v46)) {
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a82f8759dab2108(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7aae7eabffe59a59(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i61d5b55ea593ed08(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab273c5ff744081(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab3fed29a8ebec1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v172 = id84c601eb9a688f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if9ac0b5db2f67121(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7af9284bd8e46d9c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v1); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i6f86c6bd36572194(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b16d4797f1b879f(cx: Cx) {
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
	i6aa16bf7ad24c109(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

