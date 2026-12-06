//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38420c39a1d20c7f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: R<1>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<2>;
	let mut v58: u32;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v64: R<1>;
	let mut v70: bool;
	let mut v103: bool;
	let mut v72: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v128: bool;
	let mut v701: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v150: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v710: u32;
	let mut v711: R<1>;
	let mut v708: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v712: u64;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: R<1>;
	let mut v307: R<1>;
	let mut v725: R<2>;
	let mut v729: R<1>;
	let mut v732: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v277: u32;
	let mut v333: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v335: R<1>;
	let mut v734: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v346: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v251: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v375: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v663: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v615: u32;
	let mut v668: R<2>;
	let mut v671: R<1>;
	let mut v675: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v685: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v695: R<2>;
	let mut v697: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v558: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<1>;
	let mut v559: R<1>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v570: R<1>;
	let mut v597: R<1>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 1]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v44 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v45 = add64(a1, splat64(52u64 as u64));
		v46 = lda_u32(v45, v7);
		v48 = ceq_r(v46, splat(64u32 as u32));
		v49 = bic_r(v7, v48);
		v50 = lda_u32(v45, v49);
		v54 = bsl_w(v49, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v50, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v58 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v58 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v64 = add_r(v44, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v64, splat(4u32.wrapping_mul(v58) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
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
												v161 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v162 = i5f291dab2c9993b5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v157, a0, a1, splat(v117 as u32), v118, v161);
												v163 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(16 * r))));
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = i9a8a7663166f6b17(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v166, a0, a1, splat(v117 as u32), v118);
													v185 = bsl_r(v166, ceq_r(v183, R([vdupq_n_u32(0); 1])), v164);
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
												v196 = fla((cx.fp as u64).wrapping_add(13312), 48);
												v197 = fla((cx.fp as u64).wrapping_add(29440), 48);
												id99237ebff68735e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v193, a0, a1, splat(v117 as u32), v118, v197);
												v199 = fla((cx.fp as u64).wrapping_add(31232), 48);
												cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(29440), &v193, 48);
												v201 = fla((cx.fp as u64).wrapping_add(14848), 48);
												cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(31232), &v193, 48);
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v193, 48);
												v205 = ld_u64(((cx.fp as u64).wrapping_add(14848).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v207 = ld_u64(((cx.fp as u64).wrapping_add(14848).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v209 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v211 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v212 = bsl_w(v193, v205, v120);
												v213 = bsl_w(v193, v207, v121);
												v214 = bsl_r(v193, v209, v122);
												v215 = bsl_r(v193, v211, v123);
												v217 = ceq_r(v215, splat(0u32 as u32));
												v218 = and_r(v193, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v124);
												v220 = orr_r(v119, v218);
												v221 = bic_r(v193, v191);
												v222 = bic_r(v221, v220);
												v223 = any(&v222);
												if v223 {
													'b69: {
														v226 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v222, v196, v125, v126);
														v227 = bsl_w(v222, v226, v125);
														v228 = ge64(splat64(4294967295u64 as u64), v126);
														v231 = and_r(v228, ge64(splat64(4294967295u64 as u64), v212));
														v232 = and_r(v222, v231);
														v234 = shr64(mul64(v126, v212), (16u64 as u32) % 64);
														v235 = bic_r(v222, v191);
														v236 = bic_r(v235, v232);
														v237 = any(&v236);
														if v237 {
															v241 = ge64(v126, v212);
															v242 = bic_r(v236, v241);
															v243 = bsl_w(v242, v212, v126);
															v244 = bsl_w(v242, v126, v212);
															v246 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v236, shr64(v243, (16u64 as u32) % 64), v244);
															v247 = bsl_w(v236, v246, v234);
															v250 = v247;
															break 'b69;
														} else {
															v250 = v234;
															break 'b69;
														}
													}
													'b81: {
														v251 = bsl_w(v222, v250, v126);
														if a7 {
															v256 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u8(v256, v222, and_r(v214, splat(0xff)));
															v259 = add_r(v44, splat(152u32 as u32));
															v263 = add64(a6, cat_w(add_r(v259, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 1])));
															v265 = lt64(splat64(4294967295u64 as u64), v213);
															v266 = bic_r(v222, v265);
															sta_u32(v263, v222, bsl_r(v266, (lo::<1, 2>(v213)), splat(4294967295u32 as u32)));
															break 'b81;
														} else {
															break 'b81;
														}
													}
													v274 = bsl_w(v222, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v275 = bsl_r(v222, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v274, v212, v213, v214, v215, v219, v227, v251, v275);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v118, v212, v213, v214, v215, v219, v125, v126, v127);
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
										v277 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v277, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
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
								v280 = v131;
								v281 = and_r(v140, v280);
								v282 = bic_r(v140, v281);
								v283 = bic_r(v282, v130);
								v284 = any(&v283);
								if v284 {
									v309 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v311 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v313 = bsl_w(v283, splat64(0u64 as u64), v90);
									v314 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v316 = bsl_w(v283, splat64(0u64 as u64), v132);
									v317 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v319 = bsl_w(v283, splat64(0u64 as u64), v91);
									v320 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v322 = bsl_w(v283, splat64(0u64 as u64), v133);
									v323 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words1(iota(0)); stj_u32(v283, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v325 = bsl_r(v283, splat(0u32 as u32), v92);
									v326 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words1(iota(0)); stj_u32(v283, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v330, v331, v332) = (v283, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v333 = any(&v330);
											if v333 {
												v337 = lda_u32(v45, v330);
												v338 = clt_r(splat(v331 as u32), v337);
												v341 = and_r(v338, ceq_r(v332, R([vdupq_n_u32(0); 1])));
												v342 = and_r(v330, v341);
												v343 = any(&v342);
												if v343 {
													'b70: {
														v346 = (v331 as u64);
														v349 = eq64(and_r(shr64(v134, (v346 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v350 = v349;
														v351 = and_r(v342, v350);
														v352 = any(&v351);
														if v352 {
															v355 = ib01d43f193ad8ff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v351, a0, a1, splat(v331 as u32));
															v356 = bsl_r(v351, v355, v349);
															v359 = v356;
															break 'b70;
														} else {
															v359 = v349;
															break 'b70;
														}
													}
													'b82: {
														v360 = v359;
														v361 = and_r(v342, v360);
														v362 = any(&v361);
														if v362 {
															v364 = i9a8a7663166f6b17(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v361, a0, a1, splat(v331 as u32), v134);
															v365 = bsl_r(v361, v364, v359);
															v368 = v365;
															break 'b82;
														} else {
															v368 = v359;
															break 'b82;
														}
													}
													v369 = v368;
													v370 = and_r(v342, v369);
													v371 = bsl_r(v370, splat(if true { u32::MAX } else { 0 }), v332);
													v372 = bic_r(v342, v130);
													v373 = any(&v372);
													if v373 {
														v375 = v331.wrapping_add(1u32);
														(v330, v331, v332) = (v372, v375, v371);
														continue 'l46;
													} else {
														v335 = v371;
														break 'b58;
													}
												} else {
													v335 = v332;
													break 'b58;
												}
											} else {
												v335 = v332;
												break 'b58;
											}
										}
										'b72: {
											if v284 {
												(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v283, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v313, v316, v319, v322, v325);
												'l71: loop {
													'b83: {
														v397 = ceq_r(a3, splat(2u32 as u32));
														v398 = and_r(v378, v397);
														v399 = bic_r(v378, v397);
														v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
														v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v379 as u32)), R([vdupq_n_u32(0); 1]))), v398);
														v408 = bsl_r(v399, splat(v379 as u32), v406);
														v409 = lda_u32(v45, v378);
														v410 = cge_r(v408, v409);
														v415 = orr_r(v410, ne64(and_r(shrv64(v134, and_r(lo::<1, 2>(cat_w(v408, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v416 = v415;
														v417 = bic_r(v378, v416);
														v418 = any(&v417);
														if v418 {
															v441 = ib01d43f193ad8ff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v417, a0, a1, v408);
															v443 = bsl_r(v417, ceq_r(v441, R([vdupq_n_u32(0); 1])), v415);
															v446 = v443;
															break 'b83;
														} else {
															v446 = v415;
															break 'b83;
														}
													}
													'b94: {
														v447 = v446;
														v448 = and_r(v378, v447);
														v449 = bic_r(v378, v448);
														v450 = bic_r(v449, v380);
														v451 = any(&v450);
														if v451 {
															'b96: {
																v453 = v335;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = i9a8a7663166f6b17(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v408, v134);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 1])), v335);
																	v482 = v479;
																	break 'b96;
																} else {
																	v482 = v335;
																	break 'b96;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v380);
															v488 = any(&v487);
															if v488 {
																v490 = fla((cx.fp as u64).wrapping_add(15616), 48);
																v491 = fla((cx.fp as u64).wrapping_add(29440), 48);
																id99237ebff68735e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, a0, a1, v408, v134, v491);
																v493 = fla((cx.fp as u64).wrapping_add(31232), 48);
																cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(29440), &v487, 48);
																v495 = fla((cx.fp as u64).wrapping_add(17152), 48);
																cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(31232), &v487, 48);
																cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v487, 48);
																v499 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v503 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v505 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v507 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v509 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v511 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v512 = bsl_w(v487, v499, v381);
																v513 = bsl_w(v487, v501, v382);
																v514 = bsl_w(v487, v503, v383);
																v515 = bsl_w(v487, v505, v384);
																v516 = bsl_w(v487, v507, v385);
																v517 = bsl_r(v487, v509, v386);
																v518 = bsl_r(v487, v511, v387);
																v520 = ceq_r(v518, splat(0u32 as u32));
																v521 = and_r(v487, v520);
																v522 = bsl_r(v521, splat(if false { u32::MAX } else { 0 }), v388);
																v523 = orr_r(v380, v521);
																v524 = bic_r(v487, v485);
																v525 = bic_r(v524, v523);
																v526 = any(&v525);
																if v526 {
																	'b114: {
																		v529 = fla((cx.fp as u64).wrapping_add(18688), 4);
																		v530 = i5f291dab2c9993b5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v525, a0, a1, v408, v134, v529);
																		v531 = cne_r(v530, splat(0u32 as u32));
																		v532 = and_r(v531, splat(1));
																		v534 = ceq_r(v389, splat(4294967295u32 as u32));
																		v535 = bic_r(v525, v534);
																		v536 = any(&v535);
																		if v536 {
																			'b117: {
																				v540 = cne_r(a3, splat(1u32 as u32));
																				v541 = bic_r(v535, v540);
																				v542 = any(&v541);
																				if v542 {
																					'b122: {
																						v552 = and_r(v531, ceq_r(v390, R([vdupq_n_u32(0); 1])));
																						v553 = v552;
																						v554 = bic_r(v541, v553);
																						v555 = any(&v554);
																						if v555 {
																							'b123: {
																								v562 = ceq_r(v532, and_r(v390, splat(1)));
																								v563 = v562;
																								v564 = and_r(v554, v563);
																								v565 = any(&v564);
																								if v565 {
																									v572 = fla((cx.fp as u64).wrapping_add(19968), 48);
																									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v564, 48);
																									v574 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v575 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v564, v574, 65536u64);
																									v576 = fla((cx.fp as u64).wrapping_add(19976), 48);
																									v577 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v578 = add64(v575, v577);
																									v580 = lt64(v578, v575);
																									v581 = bic_r(v564, v580);
																									v582 = bsl_w(v581, v578, splat64(18446744073709551615u64 as u64));
																									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v564, 48);
																									v584 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v585 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v564, v584, 65536u64);
																									v586 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v587 = add64(v585, v586);
																									v589 = lt64(v587, v585);
																									v590 = bic_r(v564, v589);
																									v593 = bsl_r(v564, lt64(v582, bsl_w(v590, v587, splat64(18446744073709551615u64 as u64))), v562);
																									v596 = v593;
																									break 'b123;
																								} else {
																									v596 = v562;
																									break 'b123;
																								}
																							}
																							v597 = bsl_r(v554, v596, v552);
																							v568 = v597;
																							break 'b122;
																						} else {
																							v568 = v552;
																							break 'b122;
																						}
																					}
																					v570 = bsl_r(v541, and_r(v568, splat(1)), splat((0i64 as i32) as u32));
																					v558 = v570;
																					break 'b117;
																				} else {
																					v558 = splat((0i64 as i32) as u32);
																					break 'b117;
																				}
																			}
																			v559 = bsl_r(v535, v558, splat((1i64 as i32) as u32));
																			v545 = v559;
																			break 'b114;
																		} else {
																			v545 = splat((1i64 as i32) as u32);
																			break 'b114;
																		}
																	}
																	v547 = cne_r(v545, R([vdupq_n_u32(0); 1]));
																	v548 = and_r(v525, v547);
																	v549 = any(&v548);
																	if v549 {
																		v599 = bsl_r(v548, v408, v389);
																		{ let i = words1(iota(0)); stj_u64(v548, v512, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		{ let i = words1(iota(0)); stj_u64(v548, v513, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v602 = bsl_w(v548, v513, v391);
																		{ let i = words1(iota(0)); stj_u64(v548, v514, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v604 = bsl_w(v548, v514, v392);
																		{ let i = words1(iota(0)); stj_u64(v548, v515, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v606 = bsl_w(v548, v515, v393);
																		{ let i = words1(iota(0)); stj_u64(v548, v516, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v608 = bsl_w(v548, v516, v394);
																		{ let i = words1(iota(0)); stj_u32(v548, v517, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v610 = bsl_r(v548, v517, v395);
																		{ let i = words1(iota(0)); stj_u32(v548, v518, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v612 = bsl_r(v548, v531, v390);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v599, v612, v602, v604, v606, v608, v610);
																		break 'b94;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																		break 'b94;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																	break 'b94;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
																break 'b94;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
															break 'b94;
														}
													}
													v474 = bic_r(v378, v458);
													v475 = any(&v474);
													if v475 {
														v615 = v379.wrapping_add(1u32);
														if v475 {
															if ((v615 < 64u32)) {
																(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v474, v615, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l71;
															} else {
																(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b72;
															}
														} else {
															(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b72;
														}
													} else {
														(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b72;
													}
												}
											} else {
												(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v313, v325, v319, v316, v322, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v436 = bic_r(v283, v420);
										v437 = any(&v436);
										if v437 {
											v624 = ceq_r(v421, splat(4294967295u32 as u32));
											v625 = and_r(v436, v624);
											v626 = bsl_r(v625, splat(if false { u32::MAX } else { 0 }), v422);
											v627 = orr_r(v420, v625);
											v628 = bic_r(v436, v281);
											v629 = bic_r(v628, v627);
											v630 = any(&v629);
											if v630 {
												'b95: {
													v634 = ceq_r(v423, R([vdupq_n_u32(0); 1]));
													v635 = and_r(v629, v634);
													v637 = bsl_r(v635, add_r(v100, splat(1u32 as u32)), v100);
													v638 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v629, v309, v136, v137);
													v639 = bsl_w(v629, v638, v136);
													v640 = ge64(splat64(4294967295u64 as u64), v137);
													v643 = and_r(v640, ge64(splat64(4294967295u64 as u64), v424));
													v644 = and_r(v629, v643);
													v646 = shr64(mul64(v137, v424), (16u64 as u32) % 64);
													v647 = bic_r(v629, v281);
													v648 = bic_r(v647, v644);
													v649 = any(&v648);
													if v649 {
														v653 = ge64(v137, v424);
														v654 = bic_r(v648, v653);
														v655 = bsl_w(v654, v424, v137);
														v656 = bsl_w(v654, v137, v424);
														v658 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v648, shr64(v655, (16u64 as u32) % 64), v656);
														v659 = bsl_w(v648, v658, v646);
														v662 = v659;
														break 'b95;
													} else {
														v662 = v646;
														break 'b95;
													}
												}
												'b105: {
													v663 = bsl_w(v629, v662, v137);
													if a7 {
														v668 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v421), R([vdupq_n_u32(0); 1])));
														sta_u8(v668, v629, and_r(v425, splat(0xff)));
														v671 = add_r(v44, splat(152u32 as u32));
														v675 = add64(a6, cat_w(add_r(v671, mul_r(splat(4u32 as u32), v421)), R([vdupq_n_u32(0); 1])));
														v677 = lt64(splat64(4294967295u64 as u64), v426);
														v678 = bic_r(v629, v677);
														sta_u32(v675, v629, bsl_r(v678, (lo::<1, 2>(v426)), splat(4294967295u32 as u32)));
														v685 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 1])));
														sta_u8(v685, v629, and_r(v421, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v691 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v421, R([vdupq_n_u32(0); 1]))), splat(63)));
												v693 = bsl_w(v629, orr_r(v102, v691), v102);
												v695 = bsl_w(v629, orr_r(v134, v691), v134);
												v697 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v695, v427, v428, v626, v639, v663, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v637, v697, v693);
												break 'b40;
											} else {
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v134, v427, v428, v626, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v420, v134, v427, v428, v422, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v307 = bic_r(v110, v287);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v307, v288, v287, v289, v290, v138, v139, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306);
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
							(v710, v711) = (0u32, v101);
							'l34: loop {
								'b47: {
									v712 = (v710 as u64);
									v716 = eq64(and_r(shr64(v102, (v712 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v717 = and_r(v105, v716);
									v718 = any(&v717);
									if v718 {
										v725 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v711), R([vdupq_n_u32(0); 1])));
										sta_u8(v725, v717, splat(((v710 as u8)) as u32));
										v729 = bsl_r(v717, add_r(v711, splat(1u32 as u32)), v711);
										v732 = v729;
										break 'b47;
									} else {
										v732 = v711;
										break 'b47;
									}
								}
								if v106 {
									v734 = v710.wrapping_add(1u32);
									if v106 {
										if ((v734 < 64u32)) {
											(v710, v711) = (v734, v732);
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
				sta_u64(a4, v105, v88);
				sta_u32(a5, v105, v100);
				sta_u32(a8, v105, v101);
				v708 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v701 = v708;
				break 'b23;
			} else {
				v701 = v87;
				break 'b23;
			}
		}
		return v701;
	}
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38850196adb9f787(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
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
				v31 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i4a00b41e6cf76f88(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38ad931d04172b2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ic726e338676325fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_flips`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38e9e3623db0ad1d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = id6dd96fb42dfbd88(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = id6dd96fb42dfbd88(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38ed3038a5ca1cac(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v44: R<2>;
	v3 = k;
	v13 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla((cx.fp as u64).wrapping_add(7168), 248);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(7176), 248);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(7184), 248);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(7188), 248);
	v30 = fla((cx.fp as u64).wrapping_add(15104), 64);
	i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, splat(v13 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 16], &v3, 216);
	v44 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i390422e8dcea5c8f(cx: Cx) {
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
	ia5067ba23334f43c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39084dffd2d9e86c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = ib55ab3c23b41a08d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i390a73179e845c56(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: bool;
	let mut v29: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v54: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				'b7: {
					v31 = (v25 < a2);
					if v31 {
						v35 = bsl_r(v24, clt_r(splat(v25 as u32), v21), splat(if v31 { u32::MAX } else { 0 }));
						v38 = v35;
						break 'b7;
					} else {
						v38 = splat(if v31 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v39 = v38;
				v40 = and_r(v24, v39);
				v41 = any(&v40);
				if v41 {
					v43 = add_r(v26, splat(8u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v40, v43), 1);
					v51 = bsl_r(v40, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46)))), v26);
					if v41 {
						v54 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v40, v54, v51);
						continue 'l1;
					} else {
						v29 = v51;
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

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i393b832dd4f695b4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = ib05233b776792c57(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = ib05233b776792c57(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i396bab42171d8544(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i396f562d32f8a57b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v17: u64;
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
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v69: R<1>;
	let mut v81: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	'b5: {
		v2 = k;
		v14 = 0u32;
		v17 = (l64(a0)[first(&v2) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a1)[first(&v2) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a2)[first(&v2) & 15] as u64);
		v28 = eq64(a2, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			'b7: {
				v33 = ifeb2945ae28a2716(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v35 = lo::<1, 2>(shr64(v33, (32u64 as u32) % 64));
				v36 = lo::<1, 2>(v33);
				v41 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v44 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v41)), v36);
				v45 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, v44, 1u32);
				v46 = lo::<1, 2>(v45);
				v47 = cge_r(v46, splat(240u32 as u32));
				v50 = and_r(v47, cne_r(v46, splat(255u32 as u32)));
				v51 = bic_r(v2, v50);
				v53 = bsl_r(v51, splat(0u32 as u32), sub_r(v46, splat(239u32 as u32)));
				v54 = sub_r(a3, v53);
				v56 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, sub_r(v44, v53), 1u32);
				v57 = lo::<1, 2>(v56);
				v59 = ceq_r(v57, splat(255u32 as u32));
				v60 = and_r(v2, v59);
				v61 = any(&v60);
				if v61 {
					(v78, v79, v80) = (v60, v60, splat(v14 as u32));
					'l6: loop {
						v81 = any(&v78);
						if v81 {
							v83 = iota(cx.lid0 % 32);
							v84 = (words1(v83)[first(&v78) & 15] as u32);
							v86 = ceq_r(v83, splat(v84 as u32));
							v87 = and_r(v78, v86);
							v88 = (l64(a0)[first(&v87) & 15] as u64);
							v89 = (l64(a1)[first(&v87) & 15] as u64);
							v90 = (l64(a2)[first(&v87) & 15] as u64);
							v91 = (words1(v54)[first(&v87) & 15] as u32);
							v92 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v87, v88, v89, v90, 4u32, v91);
							v93 = bsl_r(v87, splat(v92 as u32), v80);
							v94 = bic_r(v78, v87);
							(v78, v79, v80) = (v94, v87, v93);
							continue 'l6;
						} else {
							v96 = bsl_r(v60, v80, v57);
							v69 = v96;
							break 'b7;
						}
					}
				} else {
					v69 = v57;
					break 'b7;
				}
			}
			v70 = ceq_r(v69, splat(0u32 as u32));
			v73 = orr_r(v70, cgt_r(v69, v54));
			v74 = bic_r(v2, v73);
			v76 = bsl_r(v74, sub_r(v54, v69), splat(4294967295u32 as u32));
			v65 = v76;
			break 'b5;
		} else {
			v63 = ia561495b63de69be(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i397e7f32d6d05b4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i864d0f3580253ba8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i397f77a5a1bfdbe7(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v114: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 36);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v56 = fla((cx.fp as u64).wrapping_add(3360), 36);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3360)).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
				v59 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 36);
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v63, v64, splat(0u32 as u32), a2);
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v66, v67, splat(1u32 as u32), a3);
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, v80, v81, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v90, v91, splat(3u32 as u32), a5);
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v93, v94, splat(4u32 as u32), a6);
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v87, v96, v97, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 1])))), v36, v104);
			i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v101, v102, v104);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b41cbcf5e557d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v20: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: i64;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v74: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v94: bool;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v105: i64;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v131: bool;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v144: i64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v158: i64;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v31 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = a0.wrapping_add(8u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v34 = a0.wrapping_add(40u64);
		v35 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v33, v34, v35, a2);
		v38 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v36));
		v41 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = and_r(v41, splat(65535u32 as u32));
		v44 = ceq_r(v42, splat(42u32 as u32));
		v45 = and_r(v2, v44);
		v46 = bic_r(v2, v44);
		v47 = any(&v45);
		if v47 {
			v50 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v51 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v55 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
			v58 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v45, v55), 1);
			i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, a1, 3u32, splat64(v50 as u64), v51, cat_w(v58, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v63 = any(&v46);
		if v63 {
			'b11: {
				v66 = ceq_r(v42, splat(46u32 as u32));
				v67 = and_r(v46, v66);
				v68 = bic_r(v46, v66);
				v69 = any(&v67);
				if v69 {
					'b12: {
						v77 = a0.wrapping_add(16u64);
						v78 = (((v77 as u64)) as *const u64).read_unaligned();
						v80 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v83 = add64(cat_w(v80, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v85 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v78 as u64))) as *const u8, ix_on(v67, v80), 1);
						v87 = ceq_r(v85, splat(0u32 as u32));
						v88 = and_r(v67, v87);
						v89 = any(&v88);
						if v89 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v88)] as u32));
							(v99, v100) = (v88, 0u32);
							break 'b12;
						} else {
							(v99, v100) = (v7, v20);
							break 'b12;
						}
					}
					v101 = bic_r(v67, v99);
					v102 = any(&v101);
					if v102 {
						v105 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
						v106 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v107 = (((v77 as u64)) as *const u64).read_unaligned();
						v109 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v107 as u64))) as *const u8, ix_on(v101, v80), 1);
						i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v101, a1, 4u32, splat64(v105 as u64), v106, cat_w(v109, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v92, v93) = (v100, v99);
						break 'b11;
					} else {
						(v92, v93) = (v100, v99);
						break 'b11;
					}
				} else {
					(v92, v93) = (v20, v7);
					break 'b11;
				}
			}
			v94 = any(&v68);
			if v94 {
				'b21: {
					v115 = ceq_r(v42, splat(44u32 as u32));
					v116 = and_r(v68, v115);
					v117 = bic_r(v68, v115);
					v118 = any(&v116);
					if v118 {
						'b22: {
							v121 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v122 = i2a45bca514d8a0ec(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v116, splat64(a0 as u64), a2, v121);
							v124 = ceq_r(v122, R([vdupq_n_u32(0); 1]));
							v125 = and_r(v116, v124);
							v126 = any(&v125);
							if v126 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v125)] as u32));
								v134 = bsl_r(v125, splat(1u32 as u32), splat(v92 as u32));
								v135 = orr_r(v93, v125);
								(v138, v139) = (v135, v134);
								break 'b22;
							} else {
								(v138, v139) = (v93, splat(v92 as u32));
								break 'b22;
							}
						}
						v140 = bic_r(v116, v138);
						v141 = any(&v140);
						if v141 {
							v144 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v145 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v146 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v140, a1, 5u32, splat64(v144 as u64), v145, v146, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v129, v130) = (v139, v138);
							break 'b21;
						} else {
							(v129, v130) = (v139, v138);
							break 'b21;
						}
					} else {
						(v129, v130) = (splat(v92 as u32), v93);
						break 'b21;
					}
				}
				v131 = any(&v117);
				if v131 {
					'b29: {
						v151 = ceq_r(v42, splat(43u32 as u32));
						v152 = and_r(v117, v151);
						v153 = bic_r(v117, v151);
						v154 = any(&v152);
						if v154 {
							v158 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v152, a1, 6u32, splat64(v158 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v163 = any(&v153);
					if v163 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v153)] as u32));
						v166 = bsl_r(v153, splat(2u32 as u32), v129);
						v167 = orr_r(v130, v153);
						(v72, v73) = (v167, v166);
						break 'b8;
					} else {
						(v72, v73) = (v130, v129);
						break 'b8;
					}
				} else {
					(v72, v73) = (v130, v129);
					break 'b8;
				}
			} else {
				(v72, v73) = (v93, splat(v92 as u32));
				break 'b8;
			}
		} else {
			(v72, v73) = (v7, splat(v20 as u32));
			break 'b8;
		}
	}
	v74 = bic_r(v2, v72);
	return bsl_r(v74, splat(4294967295u32 as u32), v73);
}

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b7d7bc78ae977a(cx: Cx) {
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
	i9fc52055edc430cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39d7be5fef05c30c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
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
			v62 = iacadf8296e4eb6cf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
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
		v140 = ia450ecf87a0a08cd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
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
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a5b404992617db9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = id299375415d3197d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a9441b2595e4032(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ad13d9deeed287a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i62dc61bcad6d2217(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i0106a54539b5c076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i62dc61bcad6d2217(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i0106a54539b5c076(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = id6ebd3c1c73f215f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b00c6e591daa592(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: i64;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a0, splat64(180u64 as u64));
				v26 = lda_u32(v25, v1);
				v27 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v26, a4, splat(2u32 as u32));
				v28 = lda_u32(v25, v1);
				v29 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v28, a4, splat(3u32 as u32));
				v30 = lda_u32(v25, v1);
				v31 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v30, a4, splat(4u32 as u32));
				v33 = lda_u32(add64(a1, splat64(440u64 as u64)), v1);
				v35 = eq64(v31, cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = v35;
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = add_r(a5, splat(1u32 as u32));
					v45 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v37, a0, a2, a3, v27, v29);
					v47 = bsl_r(v37, ceq_r(v44, v45), v35);
					v50 = v47;
					break 'b6;
				} else {
					v50 = v35;
					break 'b6;
				}
			}
			v51 = v50;
			v52 = bic_r(v1, v51);
			v53 = ((-1i64 as i32) as i64);
			v56 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v27, v29, bsl_w(v52, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v53 as u64)));
			v42 = v56;
			break 'b5;
		} else {
			v40 = i5f6bd9d419325792(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, v18, a2, a3, a4, a5);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

