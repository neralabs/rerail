//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i06999a4ba92eb201(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: R<4>, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v770: R<4>;
	let mut v771: u64;
	let mut v772: u64;
	let mut v773: R<4>;
	let mut v774: R<4>;
	let mut v775: u64;
	let mut v776: u64;
	let mut v777: R<4>;
	let mut v778: R<4>;
	let mut v779: u64;
	let mut v780: u64;
	let mut v781: R<4>;
	let mut v21: R<2>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<4>;
	let mut v58: u32;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v64: R<2>;
	let mut v70: bool;
	let mut v103: bool;
	let mut v72: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v128: bool;
	let mut v729: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v150: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v738: u32;
	let mut v739: R<2>;
	let mut v736: R<2>;
	let mut v161: R<4>;
	let mut v782: u64;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v740: u64;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v323: R<4>;
	let mut v796: u64;
	let mut v325: R<4>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v321: R<2>;
	let mut v753: R<4>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v291: u32;
	let mut v347: bool;
	let mut v196: R<4>;
	let mut v787: u64;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v349: R<2>;
	let mut v762: u32;
	let mut v211: R<4>;
	let mut v215: R<4>;
	let mut v360: u64;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v392: R<2>;
	let mut v393: u32;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<4>;
	let mut v439: R<2>;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v447: R<4>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v265: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v666: R<4>;
	let mut v667: R<4>;
	let mut v668: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v674: R<4>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v270: R<4>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v389: u32;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v477: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<4>;
	let mut v684: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v690: R<4>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v691: R<4>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v643: u32;
	let mut v696: R<4>;
	let mut v699: R<2>;
	let mut v703: R<4>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v713: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: u64;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v719: R<4>;
	let mut v721: R<4>;
	let mut v723: R<4>;
	let mut v725: R<2>;
	let mut v519: R<4>;
	let mut v523: R<4>;
	let mut v528: R<4>;
	let mut v530: R<4>;
	let mut v532: R<4>;
	let mut v534: R<4>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v557: R<4>;
	let mut v795: u64;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v573: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v586: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v596: R<2>;
	let mut v587: R<2>;
	let mut v627: R<2>;
	let mut v630: R<4>;
	let mut v632: R<4>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<4>;
	let mut v612: R<4>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v598: R<2>;
	let mut v625: R<2>;
	'b4: {
		v7 = k;
		v770 = fla((fp as u64).wrapping_add(0), 4);
		v771 = (fp as u64).wrapping_add(0);
		v772 = a4.wrapping_sub(v771);
		v773 = add64(v770, splat64(v772 as u64));
		v774 = fla((fp as u64).wrapping_add(0), 4);
		v775 = (fp as u64).wrapping_add(0);
		v776 = a5.wrapping_sub(v775);
		v777 = add64(v774, splat64(v776 as u64));
		v778 = fla((fp as u64).wrapping_add(0), 4);
		v779 = (fp as u64).wrapping_add(0);
		v780 = a8.wrapping_sub(v779);
		v781 = add64(v778, splat64(v780 as u64));
		v21 = R([vdupq_n_u32(0); 2]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v44 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v45 = add64(a1, splat64(52u64 as u64));
		v46 = lda_u32(v45, v7);
		v48 = ceq_r(v46, splat(64u32 as u32));
		v49 = bic_r(v7, v48);
		v50 = lda_u32(v45, v49);
		v54 = bsl_w(v49, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v50, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v58 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v58 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v64 = add_r(v44, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v64, splat(4u32.wrapping_mul(v58) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v70 = any(&v7);
				if v70 {
					v72 = v58.wrapping_add(1u32);
					if v70 {
						if ((v72 < 64u32)) {
							v58 = v72;
							continue 'l3;
						} else {
							(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v103 = any(&v80);
			if v103 {
				v109 = ne64(v81, v54);
				v110 = and_r(v80, v109);
				v111 = any(&v110);
				if v111 {
					(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v110, 0u32, v81, v82, v83, v84, v85, v86, v87, v88, v89, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v128 = any(&v116);
							if v128 {
								v143 = lda_u32(v45, v116);
								v145 = clt_r(splat(v117 as u32), v143);
								v146 = and_r(v116, v145);
								v147 = any(&v146);
								if v147 {
									'b37: {
										v150 = (v117 as u64);
										v154 = ne64(and_r(shr64(v118, (v150 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v155 = and_r(v146, v154);
										v156 = bic_r(v146, v155);
										v157 = bic_r(v156, v119);
										v158 = any(&v157);
										if v158 {
											'b43: {
												v161 = fla((fp as u64).wrapping_add(15104), 4);
												v782 = (fp as u64).wrapping_add(15104);
												v162 = i9754b7ad49cb7ee2(cx, fp.wrapping_add(22016), v157, a0, a1, splat(v117 as u32), v118, v782);
												v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = i64192e1ab25fa140(cx, fp.wrapping_add(22016), v166, a0, a1, splat(v117 as u32), v118);
													v185 = bsl_r(v166, ceq_r(v183, R([vdupq_n_u32(0); 2])), v164);
													v188 = v185;
													break 'b43;
												} else {
													v188 = v164;
													break 'b43;
												}
											}
											v189 = v188;
											v190 = and_r(v157, v189);
											v191 = orr_r(v155, v190);
											v192 = bic_r(v157, v191);
											v193 = bic_r(v192, v119);
											v194 = any(&v193);
											if v194 {
												'b61: {
													v196 = fla((fp as u64).wrapping_add(15360), 4);
													v787 = (fp as u64).wrapping_add(15360);
													v197 = fla((fp as u64).wrapping_add(16896), 4);
													v198 = (l64(a0)[first(&v193) & 7] as u64);
													v200 = eq64(a0, splat64(v198 as u64));
													v201 = bic_r(v193, v200);
													v202 = (l64(a1)[first(&v193) & 7] as u64);
													v204 = eq64(a1, splat64(v202 as u64));
													v205 = bic_r(v193, v204);
													v206 = orr_r(v201, v205);
													v207 = any(&v206);
													if v207 {
														i9c77e891017e529e(cx, fp.wrapping_add(22016), v193, a0, a1, splat(v117 as u32), v118);
														v211 = fla((fp as u64).wrapping_add(39936), 4);
														cpyw((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(39936), &v193, 48);
														break 'b61;
													} else {
														i4cd594e1ace9c13c(cx, fp.wrapping_add(22016), v193, v198, v202, splat(v117 as u32), v118);
														v215 = fla((fp as u64).wrapping_add(39936), 4);
														cpyw((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(39936), &v193, 48);
														break 'b61;
													}
												}
												cpyw((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(16896), &v193, 48);
												v220 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
												v222 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(768u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
												v224 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(1280u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v226 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v227 = bsl_w(v193, v220, v120);
												v228 = bsl_w(v193, v222, v121);
												v229 = bsl_r(v193, v224, v122);
												v230 = bsl_r(v193, v226, v123);
												v232 = ceq_r(v230, splat(0u32 as u32));
												v233 = and_r(v193, v232);
												v234 = bsl_r(v233, splat(if false { u32::MAX } else { 0 }), v124);
												v235 = orr_r(v119, v233);
												v236 = bic_r(v193, v191);
												v237 = bic_r(v236, v235);
												v238 = any(&v237);
												if v238 {
													'b81: {
														v240 = i504f46732744966c(cx, fp.wrapping_add(22016), v237, v787, v125, v126);
														v241 = bsl_w(v237, v240, v125);
														v242 = ge64(splat64(4294967295u64 as u64), v126);
														v245 = and_r(v242, ge64(splat64(4294967295u64 as u64), v227));
														v246 = and_r(v237, v245);
														v248 = shr64(mul64(v126, v227), (16u64 as u32) % 64);
														v249 = bic_r(v237, v191);
														v250 = bic_r(v249, v246);
														v251 = any(&v250);
														if v251 {
															v255 = ge64(v126, v227);
															v256 = bic_r(v250, v255);
															v257 = bsl_w(v256, v227, v126);
															v258 = bsl_w(v256, v126, v227);
															v260 = ida1944dd57e9d62b(cx, fp.wrapping_add(23552), v250, shr64(v257, (16u64 as u32) % 64), v258);
															v261 = bsl_w(v250, v260, v248);
															v264 = v261;
															break 'b81;
														} else {
															v264 = v248;
															break 'b81;
														}
													}
													'b94: {
														v265 = bsl_w(v237, v264, v126);
														if a7 {
															v270 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v270, v237, and_r(v229, splat(0xff)));
															v273 = add_r(v44, splat(152u32 as u32));
															v277 = add64(a6, cat_w(add_r(v273, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 2])));
															v279 = lt64(splat64(4294967295u64 as u64), v228);
															v280 = bic_r(v237, v279);
															sta_u32(v277, v237, bsl_r(v280, (lo::<2, 4>(v228)), splat(4294967295u32 as u32)));
															break 'b94;
														} else {
															break 'b94;
														}
													}
													v288 = bsl_w(v237, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v289 = bsl_r(v237, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v235, v288, v227, v228, v229, v230, v234, v241, v265, v289);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v235, v118, v227, v228, v229, v230, v234, v125, v126, v127);
													break 'b37;
												}
											} else {
												(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
												break 'b37;
											}
										} else {
											(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
											break 'b37;
										}
									}
									v180 = bic_r(v146, v170);
									v181 = any(&v180);
									if v181 {
										v291 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v291, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
										continue 'l16;
									} else {
										(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v170, v179, v172, v173, v171, v176, v177, v178, v174, v175);
										break 'b26;
									}
								} else {
									(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
									break 'b26;
								}
							} else {
								(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
								break 'b26;
							}
						}
						'b40: {
							v140 = bic_r(v110, v130);
							v141 = any(&v140);
							if v141 {
								v294 = v131;
								v295 = and_r(v140, v294);
								v296 = bic_r(v140, v295);
								v297 = bic_r(v296, v130);
								v298 = any(&v297);
								if v298 {
									v323 = fla((fp as u64).wrapping_add(15104), 4);
									v796 = (fp as u64).wrapping_add(15104);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v325 = fla((fp as u64).wrapping_add(15360), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v327 = bsl_w(v297, splat64(0u64 as u64), v90);
									v328 = fla((fp as u64).wrapping_add(15616), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v330 = bsl_w(v297, splat64(0u64 as u64), v132);
									v331 = fla((fp as u64).wrapping_add(15872), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v333 = bsl_w(v297, splat64(0u64 as u64), v91);
									v334 = fla((fp as u64).wrapping_add(16128), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v336 = bsl_w(v297, splat64(0u64 as u64), v133);
									v337 = fla((fp as u64).wrapping_add(16384), 4);
									{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v339 = bsl_r(v297, splat(0u32 as u32), v92);
									v340 = fla((fp as u64).wrapping_add(16512), 4);
									{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v297, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v344, v345, v346) = (v297, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v347 = any(&v344);
											if v347 {
												v351 = lda_u32(v45, v344);
												v352 = clt_r(splat(v345 as u32), v351);
												v355 = and_r(v352, ceq_r(v346, R([vdupq_n_u32(0); 2])));
												v356 = and_r(v344, v355);
												v357 = any(&v356);
												if v357 {
													'b70: {
														v360 = (v345 as u64);
														v363 = eq64(and_r(shr64(v134, (v360 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v364 = v363;
														v365 = and_r(v356, v364);
														v366 = any(&v365);
														if v366 {
															v369 = ia7b3561e9545638d(cx, fp.wrapping_add(22016), v365, a0, a1, splat(v345 as u32));
															v370 = bsl_r(v365, v369, v363);
															v373 = v370;
															break 'b70;
														} else {
															v373 = v363;
															break 'b70;
														}
													}
													'b82: {
														v374 = v373;
														v375 = and_r(v356, v374);
														v376 = any(&v375);
														if v376 {
															v378 = i64192e1ab25fa140(cx, fp.wrapping_add(22016), v375, a0, a1, splat(v345 as u32), v134);
															v379 = bsl_r(v375, v378, v373);
															v382 = v379;
															break 'b82;
														} else {
															v382 = v373;
															break 'b82;
														}
													}
													v383 = v382;
													v384 = and_r(v356, v383);
													v385 = bsl_r(v384, splat(if true { u32::MAX } else { 0 }), v346);
													v386 = bic_r(v356, v130);
													v387 = any(&v386);
													if v387 {
														v389 = v345.wrapping_add(1u32);
														(v344, v345, v346) = (v386, v389, v385);
														continue 'l46;
													} else {
														v349 = v385;
														break 'b58;
													}
												} else {
													v349 = v346;
													break 'b58;
												}
											} else {
												v349 = v346;
												break 'b58;
											}
										}
										'b72: {
											if v298 {
												(v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409) = (v297, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v327, v330, v333, v336, v339);
												'l71: loop {
													'b83: {
														v411 = ceq_r(a3, splat(2u32 as u32));
														v412 = and_r(v392, v411);
														v413 = bic_r(v392, v411);
														v415 = lda_u64(add64(a1, splat64(16u64 as u64)), v412);
														v420 = lda_u8(add64(v415, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v393 as u32)), R([vdupq_n_u32(0); 2]))), v412);
														v422 = bsl_r(v413, splat(v393 as u32), v420);
														v423 = lda_u32(v45, v392);
														v424 = cge_r(v422, v423);
														v429 = orr_r(v424, ne64(and_r(shrv64(v134, and_r(lo::<2, 4>(cat_w(v422, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v430 = v429;
														v431 = bic_r(v392, v430);
														v432 = any(&v431);
														if v432 {
															v455 = ia7b3561e9545638d(cx, fp.wrapping_add(22016), v431, a0, a1, v422);
															v457 = bsl_r(v431, ceq_r(v455, R([vdupq_n_u32(0); 2])), v429);
															v460 = v457;
															break 'b83;
														} else {
															v460 = v429;
															break 'b83;
														}
													}
													'b97: {
														v461 = v460;
														v462 = and_r(v392, v461);
														v463 = bic_r(v392, v462);
														v464 = bic_r(v463, v394);
														v465 = any(&v464);
														if v465 {
															'b99: {
																v467 = v349;
																v468 = and_r(v464, v467);
																v469 = any(&v468);
																if v469 {
																	v491 = i64192e1ab25fa140(cx, fp.wrapping_add(22016), v468, a0, a1, v422, v134);
																	v493 = bsl_r(v468, ceq_r(v491, R([vdupq_n_u32(0); 2])), v349);
																	v496 = v493;
																	break 'b99;
																} else {
																	v496 = v349;
																	break 'b99;
																}
															}
															v497 = v496;
															v498 = and_r(v464, v497);
															v499 = orr_r(v462, v498);
															v500 = bic_r(v464, v499);
															v501 = bic_r(v500, v394);
															v502 = any(&v501);
															if v502 {
																'b113: {
																	v504 = fla((fp as u64).wrapping_add(17664), 4);
																	v505 = fla((fp as u64).wrapping_add(19200), 4);
																	v506 = (l64(a0)[first(&v501) & 7] as u64);
																	v508 = eq64(a0, splat64(v506 as u64));
																	v509 = bic_r(v501, v508);
																	v510 = (l64(a1)[first(&v501) & 7] as u64);
																	v512 = eq64(a1, splat64(v510 as u64));
																	v513 = bic_r(v501, v512);
																	v514 = orr_r(v509, v513);
																	v515 = any(&v514);
																	if v515 {
																		i9c77e891017e529e(cx, fp.wrapping_add(22016), v501, a0, a1, v422, v134);
																		v519 = fla((fp as u64).wrapping_add(39936), 4);
																		cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(39936), &v501, 48);
																		break 'b113;
																	} else {
																		i4cd594e1ace9c13c(cx, fp.wrapping_add(22016), v501, v506, v510, v422, v134);
																		v523 = fla((fp as u64).wrapping_add(39936), 4);
																		cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(39936), &v501, 48);
																		break 'b113;
																	}
																}
																cpyw((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(19200), &v501, 48);
																v528 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v530 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v532 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v534 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(768u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v536 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v538 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1280u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v540 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v541 = bsl_w(v501, v528, v395);
																v542 = bsl_w(v501, v530, v396);
																v543 = bsl_w(v501, v532, v397);
																v544 = bsl_w(v501, v534, v398);
																v545 = bsl_w(v501, v536, v399);
																v546 = bsl_r(v501, v538, v400);
																v547 = bsl_r(v501, v540, v401);
																v549 = ceq_r(v547, splat(0u32 as u32));
																v550 = and_r(v501, v549);
																v551 = bsl_r(v550, splat(if false { u32::MAX } else { 0 }), v402);
																v552 = orr_r(v394, v550);
																v553 = bic_r(v501, v499);
																v554 = bic_r(v553, v552);
																v555 = any(&v554);
																if v555 {
																	'b120: {
																		v557 = fla((fp as u64).wrapping_add(20736), 4);
																		v795 = (fp as u64).wrapping_add(20736);
																		v558 = i9754b7ad49cb7ee2(cx, fp.wrapping_add(22016), v554, a0, a1, v422, v134, v795);
																		v559 = cne_r(v558, splat(0u32 as u32));
																		v560 = and_r(v559, splat(1));
																		v562 = ceq_r(v403, splat(4294967295u32 as u32));
																		v563 = bic_r(v554, v562);
																		v564 = any(&v563);
																		if v564 {
																			'b123: {
																				v568 = cne_r(a3, splat(1u32 as u32));
																				v569 = bic_r(v563, v568);
																				v570 = any(&v569);
																				if v570 {
																					'b128: {
																						v580 = and_r(v559, ceq_r(v404, R([vdupq_n_u32(0); 2])));
																						v581 = v580;
																						v582 = bic_r(v569, v581);
																						v583 = any(&v582);
																						if v583 {
																							'b129: {
																								v590 = ceq_r(v560, and_r(v404, splat(1)));
																								v591 = v590;
																								v592 = and_r(v582, v591);
																								v593 = any(&v592);
																								if v593 {
																									v600 = fla((fp as u64).wrapping_add(22016), 4);
																									cpyw((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v592, 48);
																									v602 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v603 = ida1944dd57e9d62b(cx, fp.wrapping_add(24064), v592, v602, splat64(65536u64 as u64));
																									v604 = fla((fp as u64).wrapping_add(22272), 4);
																									v605 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v606 = add64(v603, v605);
																									v608 = lt64(v606, v603);
																									v609 = bic_r(v592, v608);
																									v610 = bsl_w(v609, v606, splat64(18446744073709551615u64 as u64));
																									cpyw((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v592, 48);
																									v612 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v613 = ida1944dd57e9d62b(cx, fp.wrapping_add(24064), v592, v612, splat64(65536u64 as u64));
																									v614 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v615 = add64(v613, v614);
																									v617 = lt64(v615, v613);
																									v618 = bic_r(v592, v617);
																									v621 = bsl_r(v592, lt64(v610, bsl_w(v618, v615, splat64(18446744073709551615u64 as u64))), v590);
																									v624 = v621;
																									break 'b129;
																								} else {
																									v624 = v590;
																									break 'b129;
																								}
																							}
																							v625 = bsl_r(v582, v624, v580);
																							v596 = v625;
																							break 'b128;
																						} else {
																							v596 = v580;
																							break 'b128;
																						}
																					}
																					v598 = bsl_r(v569, and_r(v596, splat(1)), splat((0i64 as i32) as u32));
																					v586 = v598;
																					break 'b123;
																				} else {
																					v586 = splat((0i64 as i32) as u32);
																					break 'b123;
																				}
																			}
																			v587 = bsl_r(v563, v586, splat((1i64 as i32) as u32));
																			v573 = v587;
																			break 'b120;
																		} else {
																			v573 = splat((1i64 as i32) as u32);
																			break 'b120;
																		}
																	}
																	v575 = cne_r(v573, R([vdupq_n_u32(0); 2]));
																	v576 = and_r(v554, v575);
																	v577 = any(&v576);
																	if v577 {
																		v627 = bsl_r(v576, v422, v403);
																		{ let v: R<4> = v541; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		{ let v: R<4> = v542; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v630 = bsl_w(v576, v542, v405);
																		{ let v: R<4> = v543; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v632 = bsl_w(v576, v543, v406);
																		{ let v: R<4> = v544; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v634 = bsl_w(v576, v544, v407);
																		{ let v: R<4> = v545; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v636 = bsl_w(v576, v545, v408);
																		{ let v = v546; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v638 = bsl_r(v576, v546, v409);
																		{ let v = v547; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v576, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v640 = bsl_r(v576, v559, v404);
																		(v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487) = (v552, v541, v542, v543, v544, v545, v546, v547, v551, v627, v640, v630, v632, v634, v636, v638);
																		break 'b97;
																	} else {
																		(v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487) = (v552, v541, v542, v543, v544, v545, v546, v547, v551, v403, v404, v405, v406, v407, v408, v409);
																		break 'b97;
																	}
																} else {
																	(v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487) = (v552, v541, v542, v543, v544, v545, v546, v547, v551, v403, v404, v405, v406, v407, v408, v409);
																	break 'b97;
																}
															} else {
																(v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487) = (v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409);
																break 'b97;
															}
														} else {
															(v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487) = (v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409);
															break 'b97;
														}
													}
													v488 = bic_r(v392, v472);
													v489 = any(&v488);
													if v489 {
														v643 = v393.wrapping_add(1u32);
														if v489 {
															if ((v643 < 64u32)) {
																(v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409) = (v488, v643, v472, v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487);
																continue 'l71;
															} else {
																(v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v472, v481, v480, v482, v483, v487, v485, v484, v486, v473, v474, v475, v476, v477, v478, v479);
																break 'b72;
															}
														} else {
															(v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v472, v481, v480, v482, v483, v487, v485, v484, v486, v473, v474, v475, v476, v477, v478, v479);
															break 'b72;
														}
													} else {
														(v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v472, v481, v480, v482, v483, v487, v485, v484, v486, v473, v474, v475, v476, v477, v478, v479);
														break 'b72;
													}
												}
											} else {
												(v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v327, v339, v333, v330, v336, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v450 = bic_r(v297, v434);
										v451 = any(&v450);
										if v451 {
											v652 = ceq_r(v435, splat(4294967295u32 as u32));
											v653 = and_r(v450, v652);
											v654 = bsl_r(v653, splat(if false { u32::MAX } else { 0 }), v436);
											v655 = orr_r(v434, v653);
											v656 = bic_r(v450, v295);
											v657 = bic_r(v656, v655);
											v658 = any(&v657);
											if v658 {
												'b98: {
													v662 = ceq_r(v437, R([vdupq_n_u32(0); 2]));
													v663 = and_r(v657, v662);
													v665 = bsl_r(v663, add_r(v100, splat(1u32 as u32)), v100);
													v666 = i504f46732744966c(cx, fp.wrapping_add(22016), v657, v796, v136, v137);
													v667 = bsl_w(v657, v666, v136);
													v668 = ge64(splat64(4294967295u64 as u64), v137);
													v671 = and_r(v668, ge64(splat64(4294967295u64 as u64), v438));
													v672 = and_r(v657, v671);
													v674 = shr64(mul64(v137, v438), (16u64 as u32) % 64);
													v675 = bic_r(v657, v295);
													v676 = bic_r(v675, v672);
													v677 = any(&v676);
													if v677 {
														v681 = ge64(v137, v438);
														v682 = bic_r(v676, v681);
														v683 = bsl_w(v682, v438, v137);
														v684 = bsl_w(v682, v137, v438);
														v686 = ida1944dd57e9d62b(cx, fp.wrapping_add(23552), v676, shr64(v683, (16u64 as u32) % 64), v684);
														v687 = bsl_w(v676, v686, v674);
														v690 = v687;
														break 'b98;
													} else {
														v690 = v674;
														break 'b98;
													}
												}
												'b108: {
													v691 = bsl_w(v657, v690, v137);
													if a7 {
														v696 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v435), R([vdupq_n_u32(0); 2])));
														sta_u8(v696, v657, and_r(v439, splat(0xff)));
														v699 = add_r(v44, splat(152u32 as u32));
														v703 = add64(a6, cat_w(add_r(v699, mul_r(splat(4u32 as u32), v435)), R([vdupq_n_u32(0); 2])));
														v705 = lt64(splat64(4294967295u64 as u64), v440);
														v706 = bic_r(v657, v705);
														sta_u32(v703, v657, bsl_r(v706, (lo::<2, 4>(v440)), splat(4294967295u32 as u32)));
														v713 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 2])));
														sta_u8(v713, v657, and_r(v435, splat(0xff)));
														break 'b108;
													} else {
														break 'b108;
													}
												}
												v719 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v435, R([vdupq_n_u32(0); 2]))), splat(63)));
												v721 = bsl_w(v657, orr_r(v102, v719), v102);
												v723 = bsl_w(v657, orr_r(v134, v719), v134);
												v725 = bsl_r(v657, add_r(v101, splat(1u32 as u32)), v101);
												(v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320) = (v655, v723, v441, v442, v654, v667, v691, v438, v440, v439, v443, v444, v445, v446, v447, v448, v449, v665, v725, v721);
												break 'b40;
											} else {
												(v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320) = (v655, v134, v441, v442, v654, v136, v137, v438, v440, v439, v443, v444, v445, v446, v447, v448, v449, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320) = (v434, v134, v441, v442, v436, v136, v137, v438, v440, v439, v443, v444, v445, v446, v447, v448, v449, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v321 = bic_r(v110, v301);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v321, v302, v301, v303, v304, v138, v139, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v105 = bic_r(v7, v82);
			v106 = any(&v105);
			if v106 {
				'b29: {
					if a7 {
						if v106 {
							(v738, v739) = (0u32, v101);
							'l34: loop {
								'b47: {
									v740 = (v738 as u64);
									v744 = eq64(and_r(shr64(v102, (v740 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v745 = and_r(v105, v744);
									v746 = any(&v745);
									if v746 {
										v753 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v739), R([vdupq_n_u32(0); 2])));
										sta_u8(v753, v745, splat(((v738 as u8)) as u32));
										v757 = bsl_r(v745, add_r(v739, splat(1u32 as u32)), v739);
										v760 = v757;
										break 'b47;
									} else {
										v760 = v739;
										break 'b47;
									}
								}
								if v106 {
									v762 = v738.wrapping_add(1u32);
									if v106 {
										if ((v762 < 64u32)) {
											(v738, v739) = (v762, v760);
											continue 'l34;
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
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				{ let v: R<4> = v88; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v772 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v772 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v772 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v772 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v776 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v776 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v780 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v780 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v736 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v729 = v736;
				break 'b23;
			} else {
				v729 = v87;
				break 'b23;
			}
		}
		return v729;
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i06ccfcdda3f6aa2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u32, a2: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `ch_agg_result`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i06ee520f990c5ddd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v33: R<2>;
	let mut v51: R<4>;
	let mut v52: i64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v17 = fla((fp as u64).wrapping_add(7936), 376);
	v18 = fla((fp as u64).wrapping_add(19968), 376);
	i2753351bf9a17ad0(cx, fp.wrapping_add(33280), v2, a0, a2, a3);
	v20 = fla((fp as u64).wrapping_add(52736), 376);
	cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(52736), &v2, 376);
	cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19968), &v2, 376);
	v23 = ifff6daba2cbe9df9(cx, fp.wrapping_add(33280), v2, v17);
	(v25, v26, v27, v28) = (v2, v23, v8, splat(if v14 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = cne_r(v26, splat(4294967295u32 as u32));
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b11: {
						v42 = i6241d98bb20dc8c8(cx, fp.wrapping_add(33280), v38, a0, a1, v26);
						v44 = ceq_r(v42, R([vdupq_n_u32(0); 2]));
						v45 = and_r(v38, v44);
						v46 = bic_r(v38, v45);
						v47 = bic_r(v46, v27);
						v48 = any(&v47);
						if v48 {
							'b12: {
								v51 = i8a7470ca59e482e1(cx, fp.wrapping_add(40960), v47, a0, splat(v16 as u32), v26, splat(2u32 as u32));
								v52 = ((-1i64 as i32) as i64);
								v53 = i62edb10463200ed3(cx, fp.wrapping_add(33280), v47, a0, a2, a3, v51, v52, v52);
								v54 = cne_r(v53, splat(4294967295u32 as u32));
								v55 = v54;
								v56 = and_r(v47, v55);
								v57 = any(&v56);
								if v57 {
									v65 = cat_w(v53, R([vdupq_n_u32(0); 2]));
									v66 = fla((fp as u64).wrapping_add(32512), 8);
									v67 = icfd1d4f486fac430(cx, fp.wrapping_add(33280), v56, splat64(a0 as u64), a2, v65, v66);
									v69 = bsl_r(v56, ceq_r(v67, splat(1u32 as u32)), v54);
									v72 = v69;
									break 'b12;
								} else {
									v72 = v54;
									break 'b12;
								}
							}
							v73 = v72;
							v74 = and_r(v47, v73);
							v75 = fla((fp as u64).wrapping_add(32512), 8);
							v76 = ld64n((fp as u64).wrapping_add(32512) as u64);
							v79 = and_r(v72, eq64(v76, a4));
							v80 = and_r(v47, v79);
							v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v28);
							v82 = orr_r(v27, v80);
							(v60, v61) = (v82, v81);
							break 'b11;
						} else {
							(v60, v61) = (v27, v28);
							break 'b11;
						}
					}
					v62 = bic_r(v38, v60);
					v63 = any(&v62);
					if v63 {
						v84 = ifff6daba2cbe9df9(cx, fp.wrapping_add(33280), v62, v17);
						(v25, v26, v27, v28) = (v62, v84, v60, v61);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v61);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
	}
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i072517ba66dc101c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i51bde785418e9ecf(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i08936c4c2943e225(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i26f25e37431c4cfd(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i073f0532f3871abf(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v54);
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
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v97, v48, v101);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `layer_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i076be9ed149cb9ff(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v38 = if7c502eb9662b5bd(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i363604cf1cb770c1(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i579fa1f5bf61f675(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `k0_lit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i076d97e1b176240f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: u64, a7: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v468: R<4>;
	let mut v469: u64;
	let mut v470: u64;
	let mut v471: R<4>;
	let mut v9: R<2>;
	let mut v14: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v267: bool;
	let mut v427: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: i64;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v443: R<4>;
	let mut v444: i64;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v460: u32;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: R<4>;
	let mut v364: i64;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v380: u32;
	'b3: {
		v0 = k;
		v468 = fla((fp as u64).wrapping_add(0), 4);
		v469 = (fp as u64).wrapping_add(0);
		v470 = a6.wrapping_sub(v469);
		v471 = add64(v468, splat64(v470 as u64));
		v9 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v43 = i37095b1c0b0ad295(cx, fp.wrapping_add(6656), v0, a0, a5);
		v44 = and_r(v43, splat(65535u32 as u32));
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v47 = ceq_r(v44, splat(25u32 as u32));
		v48 = and_r(v0, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v48);
			v53 = i6e973561d1afd8f8(cx, fp.wrapping_add(5632), v48, a0, a1, a2, a3, a4, v52, a5, a7);
			(v56, v57) = (v48, v53);
			break 'b3;
		} else {
			(v56, v57) = (v9, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v58 = bic_r(v0, v56);
		v59 = any(&v58);
		if v59 {
			'b11: {
				v62 = ceq_r(v44, splat(26u32 as u32));
				v63 = and_r(v58, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v69 = ib212795a291edba5(cx, fp.wrapping_add(5632), v63, a0, a5, 33u32);
						v71 = ceq_r(v69, splat(4294967295u32 as u32));
						v72 = and_r(v63, v71);
						v73 = any(&v72);
						if v73 {
							sta_u32(a7, v72, a5);
							v82 = bsl_r(v72, splat(9u32 as u32), v57);
							v83 = orr_r(v56, v72);
							(v86, v87) = (v83, v82);
							break 'b12;
						} else {
							(v86, v87) = (v56, v57);
							break 'b12;
						}
					}
					v88 = bic_r(v63, v86);
					v89 = any(&v88);
					if v89 {
						'b22: {
							v91 = i37095b1c0b0ad295(cx, fp.wrapping_add(6656), v88, a0, v69);
							v94 = cne_r(and_r(v91, splat(65535u32 as u32)), splat(25u32 as u32));
							v95 = and_r(v88, v94);
							v96 = any(&v95);
							if v96 {
								sta_u32(a7, v95, v69);
								v100 = bsl_r(v95, splat(10u32 as u32), v87);
								v101 = orr_r(v86, v95);
								(v104, v105) = (v101, v100);
								break 'b22;
							} else {
								(v104, v105) = (v86, v87);
								break 'b22;
							}
						}
						v106 = bic_r(v88, v104);
						v107 = any(&v106);
						if v107 {
							v110 = lda_u64(add64(a0, splat64(192u64 as u64)), v106);
							v111 = i6e973561d1afd8f8(cx, fp.wrapping_add(5632), v106, a0, a1, a2, a3, a4, v110, v69, a7);
							v112 = bsl_r(v106, v111, v105);
							v113 = orr_r(v104, v106);
							(v76, v77) = (v113, v112);
							break 'b11;
						} else {
							(v76, v77) = (v104, v105);
							break 'b11;
						}
					} else {
						(v76, v77) = (v86, v87);
						break 'b11;
					}
				} else {
					(v76, v77) = (v56, v57);
					break 'b11;
				}
			}
			v78 = bic_r(v58, v76);
			v79 = any(&v78);
			if v79 {
				'b21: {
					v117 = cne_r(v44, splat(27u32 as u32));
					v118 = and_r(v78, v117);
					v119 = any(&v118);
					if v119 {
						sta_u32(a7, v118, a5);
						v123 = bsl_r(v118, splat(13u32 as u32), v77);
						v124 = orr_r(v76, v118);
						(v127, v128) = (v124, v123);
						break 'b21;
					} else {
						(v127, v128) = (v76, v77);
						break 'b21;
					}
				}
				v129 = bic_r(v78, v127);
				v130 = any(&v129);
				if v130 {
					'b29: {
						v132 = ib212795a291edba5(cx, fp.wrapping_add(5632), v129, a0, a5, 35u32);
						v134 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v129, v134);
						v136 = any(&v135);
						if v136 {
							sta_u32(a7, v135, a5);
							v140 = bsl_r(v135, splat(11u32 as u32), v128);
							v141 = orr_r(v127, v135);
							(v144, v145) = (v141, v140);
							break 'b29;
						} else {
							(v144, v145) = (v127, v128);
							break 'b29;
						}
					}
					v146 = bic_r(v129, v144);
					v147 = any(&v146);
					if v147 {
						'b34: {
							v149 = ib212795a291edba5(cx, fp.wrapping_add(5632), v146, a0, a5, 34u32);
							v150 = ib212795a291edba5(cx, fp.wrapping_add(5632), v146, a0, a5, 36u32);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v146, v152);
							v154 = any(&v153);
							if v154 {
								v157 = i37095b1c0b0ad295(cx, fp.wrapping_add(6656), v153, a0, v150);
								v159 = bsl_r(v153, and_r(v157, splat(65535u32 as u32)), splat(0u32 as u32));
								v162 = v159;
								break 'b34;
							} else {
								v162 = splat(0u32 as u32);
								break 'b34;
							}
						}
						'b37: {
							v164 = ceq_r(v149, splat(4294967295u32 as u32));
							v165 = bic_r(v146, v164);
							v166 = any(&v165);
							if v166 {
								v168 = i37095b1c0b0ad295(cx, fp.wrapping_add(6656), v165, a0, v149);
								v170 = bsl_r(v165, and_r(v168, splat(65535u32 as u32)), splat(0u32 as u32));
								v173 = v170;
								break 'b37;
							} else {
								v173 = splat(0u32 as u32);
								break 'b37;
							}
						}
						'b42: {
							v174 = ceq_r(v162, splat(35u32 as u32));
							v177 = orr_r(v174, ceq_r(v173, splat(35u32 as u32)));
							v178 = and_r(v146, v177);
							v179 = any(&v178);
							if v179 {
								'b43: {
									v181 = ic3f04f8fbb956094(cx, fp.wrapping_add(5632), v178, a0, v132);
									v183 = lda_u64(add64(a0, splat64(216u64 as u64)), v178);
									v185 = ne64(v181, v183);
									v186 = and_r(v178, v185);
									v187 = any(&v186);
									if v187 {
										v195 = v174;
										v196 = bic_r(v186, v195);
										sta_u32(a7, v186, bsl_r(v196, v149, v150));
										v199 = bsl_r(v186, splat(20u32 as u32), v145);
										v200 = orr_r(v144, v186);
										(v203, v204) = (v200, v199);
										break 'b43;
									} else {
										(v203, v204) = (v144, v145);
										break 'b43;
									}
								}
								v205 = bic_r(v178, v203);
								v206 = any(&v205);
								if v206 {
									{ let v = a5; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v205, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v470 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v209 = bsl_r(v205, splat(4294967295u32 as u32), v204);
									v210 = orr_r(v203, v205);
									(v190, v191) = (v210, v209);
									break 'b42;
								} else {
									(v190, v191) = (v203, v204);
									break 'b42;
								}
							} else {
								(v190, v191) = (v144, v145);
								break 'b42;
							}
						}
						v192 = bic_r(v146, v190);
						v193 = any(&v192);
						if v193 {
							'b50: {
								v213 = ceq_r(v162, splat(31u32 as u32));
								v215 = orr_r(v213, ceq_r(v162, splat(32u32 as u32)));
								v216 = v215;
								v217 = and_r(v192, v216);
								v218 = any(&v217);
								if v218 {
									v221 = ic3f04f8fbb956094(cx, fp.wrapping_add(5632), v217, a0, v132);
									v223 = lda_u64(add64(a0, splat64(216u64 as u64)), v217);
									v225 = bsl_r(v217, eq64(v221, v223), v215);
									v228 = v225;
									break 'b50;
								} else {
									v228 = v215;
									break 'b50;
								}
							}
							'b55: {
								v229 = v228;
								v230 = and_r(v192, v229);
								v231 = any(&v230);
								if v231 {
									'b56: {
										v233 = and_r(v230, v164);
										v234 = any(&v233);
										if v234 {
											sta_u32(a7, v233, a5);
											v243 = bsl_r(v233, splat(12u32 as u32), v191);
											v244 = orr_r(v190, v233);
											(v247, v248) = (v244, v243);
											break 'b56;
										} else {
											(v247, v248) = (v190, v191);
											break 'b56;
										}
									}
									v249 = bic_r(v230, v247);
									v250 = any(&v249);
									if v250 {
										'b69: {
											v252 = v213;
											v253 = and_r(v249, v252);
											v254 = bic_r(v249, v252);
											v255 = any(&v253);
											if v255 {
												'b72: {
													v258 = ib212795a291edba5(cx, fp.wrapping_add(5632), v253, a0, v150, 39u32);
													v260 = ceq_r(v258, splat(4294967295u32 as u32));
													v261 = and_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														sta_u32(a7, v261, v150);
														v270 = bsl_r(v261, splat(16u32 as u32), v248);
														v271 = orr_r(v247, v261);
														(v274, v275) = (v271, v270);
														break 'b72;
													} else {
														(v274, v275) = (v247, v248);
														break 'b72;
													}
												}
												v276 = bic_r(v253, v274);
												v277 = any(&v276);
												if v277 {
													v280 = lda_u64(add64(a0, splat64(176u64 as u64)), v276);
													v281 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v282 = sx64(a3);
													v283 = sx64(a4);
													v285 = lda_u64(add64(a0, splat64(208u64 as u64)), v276);
													v286 = ic3f04f8fbb956094(cx, fp.wrapping_add(5632), v276, a0, v258);
													i2a94a07af7bf3db7(cx, fp.wrapping_add(5632), v276, a1, 1u32, v280, v281, v282, v283, v285, v286);
													v288 = ib212795a291edba5(cx, fp.wrapping_add(5632), v276, a0, v150, 30u32);
													v290 = cne_r(v288, splat(4294967295u32 as u32));
													v291 = and_r(v276, v290);
													v292 = any(&v291);
													if v292 {
														v295 = i7a80a40e3259c9ff(cx, fp.wrapping_add(5632), v291, a0, a1, a2, a3, a4, v288, a7);
														v297 = cne_r(v295, splat(4294967295u32 as u32));
														v298 = and_r(v291, v297);
														v299 = bsl_r(v298, v295, v275);
														v300 = orr_r(v274, v298);
														(v265, v266) = (v299, v300);
														break 'b69;
													} else {
														(v265, v266) = (v275, v274);
														break 'b69;
													}
												} else {
													(v265, v266) = (v275, v274);
													break 'b69;
												}
											} else {
												(v265, v266) = (v248, v247);
												break 'b69;
											}
										}
										'b80: {
											v267 = any(&v254);
											if v267 {
												'b85: {
													v303 = ib212795a291edba5(cx, fp.wrapping_add(5632), v254, a0, v150, 35u32);
													v305 = ceq_r(v303, splat(4294967295u32 as u32));
													v306 = and_r(v254, v305);
													v307 = any(&v306);
													if v307 {
														sta_u32(a7, v306, v150);
														v316 = bsl_r(v306, splat(17u32 as u32), v265);
														v317 = orr_r(v266, v306);
														(v320, v321) = (v317, v316);
														break 'b85;
													} else {
														(v320, v321) = (v266, v265);
														break 'b85;
													}
												}
												v322 = bic_r(v254, v320);
												v323 = any(&v322);
												if v323 {
													v325 = add64(a0, splat64(176u64 as u64));
													v326 = lda_u64(v325, v322);
													v327 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v328 = sx64(a3);
													v329 = sx64(a4);
													v331 = lda_u64(add64(a0, splat64(208u64 as u64)), v322);
													v332 = ic3f04f8fbb956094(cx, fp.wrapping_add(5632), v322, a0, v303);
													i2a94a07af7bf3db7(cx, fp.wrapping_add(5632), v322, a1, 1u32, v326, v327, v328, v329, v331, v332);
													if v323 {
														(v336, v337, v338, v339) = (v322, 0u32, v321, v320);
														'l96: loop {
															'b103: {
																if ((v337 == 0u32)) {
																	v346 = 34u32;
																	break 'b103;
																} else {
																	v346 = 36u32;
																	break 'b103;
																}
															}
															'b108: {
																v347 = ib212795a291edba5(cx, fp.wrapping_add(5632), v336, a0, v150, v346);
																v349 = ceq_r(v347, splat(4294967295u32 as u32));
																v350 = and_r(v336, v349);
																v351 = any(&v350);
																if v351 {
																	sta_u32(a7, v350, v150);
																	v354 = bsl_r(v350, splat(18u32 as u32), v338);
																	v355 = orr_r(v339, v350);
																	(v358, v359) = (v355, v354);
																	break 'b108;
																} else {
																	(v358, v359) = (v339, v338);
																	break 'b108;
																}
															}
															'b111: {
																v360 = bic_r(v336, v358);
																v361 = any(&v360);
																if v361 {
																	v363 = lda_u64(v325, v360);
																	v364 = (v337 as i64);
																	i2a94a07af7bf3db7(cx, fp.wrapping_add(5632), v360, a1, 2u32, v363, v327, v328, v329, splat64(v364 as u64), cat_w(v347, R([vdupq_n_u32(0); 2])));
																	v367 = id0503f479fe17984(cx, fp.wrapping_add(5632), v360, a0, a1, v347, a7);
																	v369 = cne_r(v367, splat(4294967295u32 as u32));
																	v370 = and_r(v360, v369);
																	v371 = bsl_r(v370, v367, v359);
																	v372 = orr_r(v358, v370);
																	(v375, v376) = (v372, v371);
																	break 'b111;
																} else {
																	(v375, v376) = (v358, v359);
																	break 'b111;
																}
															}
															v377 = bic_r(v336, v375);
															v378 = any(&v377);
															if v378 {
																v380 = v337.wrapping_add(1u32);
																if v378 {
																	if ((v380 < 2u32)) {
																		(v336, v337, v338, v339) = (v377, v380, v376, v375);
																		continue 'l96;
																	} else {
																		(v310, v311) = (v375, v376);
																		break 'b80;
																	}
																} else {
																	(v310, v311) = (v375, v376);
																	break 'b80;
																}
															} else {
																(v310, v311) = (v375, v376);
																break 'b80;
															}
														}
													} else {
														(v310, v311) = (v320, v321);
														break 'b80;
													}
												} else {
													(v310, v311) = (v320, v321);
													break 'b80;
												}
											} else {
												(v310, v311) = (v266, v265);
												break 'b80;
											}
										}
										v312 = bic_r(v249, v310);
										v313 = any(&v312);
										if v313 {
											v389 = lda_u64(add64(a0, splat64(176u64 as u64)), v312);
											v390 = cat_w(a2, R([vdupq_n_u32(0); 2]));
											v391 = sx64(a3);
											v392 = sx64(a4);
											v393 = ((-1i64 as i32) as i64);
											i2a94a07af7bf3db7(cx, fp.wrapping_add(5632), v312, a1, 2u32, v389, v390, v391, v392, splat64(v393 as u64), cat_w(v149, R([vdupq_n_u32(0); 2])));
											v396 = id0503f479fe17984(cx, fp.wrapping_add(5632), v312, a0, a1, v149, a7);
											v397 = bsl_r(v312, v396, v311);
											v398 = orr_r(v310, v312);
											(v237, v238) = (v398, v397);
											break 'b55;
										} else {
											(v237, v238) = (v310, v311);
											break 'b55;
										}
									} else {
										(v237, v238) = (v247, v248);
										break 'b55;
									}
								} else {
									(v237, v238) = (v190, v191);
									break 'b55;
								}
							}
							v239 = bic_r(v192, v237);
							v240 = any(&v239);
							if v240 {
								'b66: {
									v401 = add64(a0, splat64(176u64 as u64));
									v402 = lda_u64(v401, v239);
									v403 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v404 = sx64(a3);
									v405 = sx64(a4);
									v407 = lda_u64(add64(a0, splat64(200u64 as u64)), v239);
									v408 = ic3f04f8fbb956094(cx, fp.wrapping_add(5632), v239, a0, v132);
									i2a94a07af7bf3db7(cx, fp.wrapping_add(5632), v239, a1, 1u32, v402, v403, v404, v405, v407, v408);
									if v240 {
										(v412, v413, v414, v415) = (v239, 0u32, v238, v237);
										'l65: loop {
											'b75: {
												if ((v413 == 0u32)) {
													v427 = v149;
													break 'b75;
												} else {
													v427 = v150;
													break 'b75;
												}
											}
											'b88: {
												v429 = ceq_r(v427, splat(4294967295u32 as u32));
												v430 = and_r(v412, v429);
												v431 = any(&v430);
												if v431 {
													sta_u32(a7, v430, a5);
													v434 = bsl_r(v430, splat(12u32 as u32), v414);
													v435 = orr_r(v415, v430);
													(v438, v439) = (v435, v434);
													break 'b88;
												} else {
													(v438, v439) = (v415, v414);
													break 'b88;
												}
											}
											'b95: {
												v440 = bic_r(v412, v438);
												v441 = any(&v440);
												if v441 {
													v443 = lda_u64(v401, v440);
													v444 = (v413 as i64);
													i2a94a07af7bf3db7(cx, fp.wrapping_add(5632), v440, a1, 2u32, v443, v403, v404, v405, splat64(v444 as u64), cat_w(v427, R([vdupq_n_u32(0); 2])));
													v447 = id0503f479fe17984(cx, fp.wrapping_add(5632), v440, a0, a1, v427, a7);
													v449 = cne_r(v447, splat(4294967295u32 as u32));
													v450 = and_r(v440, v449);
													v451 = bsl_r(v450, v447, v439);
													v452 = orr_r(v438, v450);
													(v455, v456) = (v452, v451);
													break 'b95;
												} else {
													(v455, v456) = (v438, v439);
													break 'b95;
												}
											}
											v457 = bic_r(v412, v455);
											v458 = any(&v457);
											if v458 {
												v460 = v413.wrapping_add(1u32);
												if v458 {
													if ((v460 < 2u32)) {
														(v412, v413, v414, v415) = (v457, v460, v456, v455);
														continue 'l65;
													} else {
														(v418, v419) = (v455, v456);
														break 'b66;
													}
												} else {
													(v418, v419) = (v455, v456);
													break 'b66;
												}
											} else {
												(v418, v419) = (v455, v456);
												break 'b66;
											}
										}
									} else {
										(v418, v419) = (v237, v238);
										break 'b66;
									}
								}
								v420 = bic_r(v239, v418);
								v421 = bsl_r(v420, splat(4294967295u32 as u32), v419);
								v67 = v421;
								break 'b8;
							} else {
								v67 = v238;
								break 'b8;
							}
						} else {
							v67 = v191;
							break 'b8;
						}
					} else {
						v67 = v145;
						break 'b8;
					}
				} else {
					v67 = v128;
					break 'b8;
				}
			} else {
				v67 = v77;
				break 'b8;
			}
		} else {
			v67 = v57;
			break 'b8;
		}
	}
	return v67;
}

/// `enc_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i07b8d762e328d002(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `wv_count_before`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i07cb2a21df15faff(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = if09b6b9db80ff292(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i8a7470ca59e482e1(cx, fp.wrapping_add(8192), v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `sk_end_few`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i07e7322e3847d28b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v8: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<2>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<2>;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v214: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v215: u64;
	let mut v167: u32;
	let mut v224: u32;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: i64;
	let mut v240: i64;
	let mut v258: u32;
	let mut v250: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v262: u8;
	let mut v271: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<2, 4>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(((v155 as u32)) as u32), v151, v65); for r in 0..2 { scatter_u32((0u64.wrapping_add((v147 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = iff8476202386b1e8(cx, fp.wrapping_add(2560), v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i15a2b60fb5b96d1d(cx, fp.wrapping_add(2560), v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								if54060e6272ea084(cx, fp.wrapping_add(2560), v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = i45a2fb38c21d901f(cx, fp.wrapping_add(2560), v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				if v184 {
					v214 = 0u32;
					'l56: loop {
						v215 = a0.wrapping_add(51536u64);
						(((v215.wrapping_add((((v214 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v224 = v214.wrapping_add(1u32);
							if v184 {
								if ((v224 < 8192u32)) {
									v214 = v224;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v232 = 0u32;
						'l79: loop {
							v233 = a0.wrapping_add(1360u64);
							v236 = v233.wrapping_add((((v232 as u64)).wrapping_mul(16u64)));
							v238 = (((v236.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v240 = (((v236.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i7f47001a4a3a52ec(cx, fp.wrapping_add(2560), v177, a0, v238, ((v240 as u64)));
							if v184 {
								v250 = v232.wrapping_add(1u32);
								if v184 {
									if ((v250 < v32)) {
										v232 = v250;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i18bbc644227592d5(cx, fp.wrapping_add(2560), v177, a0, a1, a2);
				if v184 {
					v258 = 0u32;
					'l84: loop {
						v259 = a0.wrapping_add(80u64);
						v261 = v259.wrapping_add(((v258 as u64)));
						v262 = i1b1a43db55a54be8(cx, fp.wrapping_add(3584), v177, a0, v258);
						(((v261 as u64)) as *mut u8).write_unaligned(v262);
						if v184 {
							v271 = v258.wrapping_add(1u32);
							if v184 {
								if ((v271 < 256u32)) {
									v258 = v271;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

