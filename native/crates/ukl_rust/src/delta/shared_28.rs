//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i5714c01958111e64(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7: bool, a8: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v7: R<2>;
	let mut v742: R<4>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v747: u64;
	let mut v748: u64;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: R<4>;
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
	let mut v701: R<2>;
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
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v708: R<2>;
	let mut v161: R<4>;
	let mut v754: u64;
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
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v712: u64;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v309: R<4>;
	let mut v770: u64;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v307: R<2>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v277: u32;
	let mut v333: bool;
	let mut v196: R<4>;
	let mut v760: u64;
	let mut v197: R<4>;
	let mut v755: u64;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v335: R<2>;
	let mut v734: u32;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v346: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v380: R<2>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v251: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<4>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v375: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v658: R<4>;
	let mut v659: R<4>;
	let mut v662: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v663: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v615: u32;
	let mut v668: R<4>;
	let mut v671: R<2>;
	let mut v675: R<4>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v685: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v761: u64;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v505: R<4>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v691: R<4>;
	let mut v693: R<4>;
	let mut v695: R<4>;
	let mut v697: R<2>;
	let mut v529: R<4>;
	let mut v769: u64;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v558: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v559: R<2>;
	let mut v599: R<2>;
	let mut v602: R<4>;
	let mut v604: R<4>;
	let mut v606: R<4>;
	let mut v608: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v572: R<4>;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<4>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v570: R<2>;
	let mut v597: R<2>;
	'b4: {
		v7 = k;
		v742 = fla((fp as u64).wrapping_add(0), 4);
		v743 = (fp as u64).wrapping_add(0);
		v744 = a4.wrapping_sub(v743);
		v745 = add64(v742, splat64(v744 as u64));
		v746 = fla((fp as u64).wrapping_add(0), 4);
		v747 = (fp as u64).wrapping_add(0);
		v748 = a5.wrapping_sub(v747);
		v749 = add64(v746, splat64(v748 as u64));
		v750 = fla((fp as u64).wrapping_add(0), 4);
		v751 = (fp as u64).wrapping_add(0);
		v752 = a8.wrapping_sub(v751);
		v753 = add64(v750, splat64(v752 as u64));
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
												v754 = (fp as u64).wrapping_add(15104);
												v162 = { let c0: R<2> = splat(v117 as u32); i3bb945c850e2b921(cx, fp.wrapping_add(22016), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v118[0], v118[1], v118[2], v118[3], v754) };
												v163 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r))));
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = { let c0: R<2> = splat(v117 as u32); i84d186366d78fde2(cx, fp.wrapping_add(22016), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v118[0], v118[1], v118[2], v118[3]) };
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
												v196 = fla((fp as u64).wrapping_add(15360), 4);
												v760 = (fp as u64).wrapping_add(15360);
												v197 = fla((fp as u64).wrapping_add(33536), 4);
												v755 = (fp as u64).wrapping_add(33536);
												{ let c0: R<2> = splat(v117 as u32); i22aede57c68df019(cx, fp.wrapping_add(36864), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v118[0], v118[1], v118[2], v118[3], v755) };
												v199 = fla((fp as u64).wrapping_add(35328), 4);
												cpyw((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(33536), &v193, 48);
												v201 = fla((fp as u64).wrapping_add(16896), 4);
												cpyw((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(35328), &v193, 48);
												cpyw((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(16896), &v193, 48);
												v205 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
												v207 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(768u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
												v209 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(1280u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v211 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r))));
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
														v226 = ia02c1e28a5607164(cx, fp.wrapping_add(22016), v222[0], v222[1], v760, v125[0], v125[1], v125[2], v125[3], v126[0], v126[1], v126[2], v126[3]);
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
															v246 = { let c0: R<4> = shr64(v243, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(23552), v236[0], v236[1], c0[0], c0[1], c0[2], c0[3], v244[0], v244[1], v244[2], v244[3]) };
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
															v256 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v256, v222, and_r(v214, splat(0xff)));
															v259 = add_r(v44, splat(152u32 as u32));
															v263 = add64(a6, cat_w(add_r(v259, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 2])));
															v265 = lt64(splat64(4294967295u64 as u64), v213);
															v266 = bic_r(v222, v265);
															sta_u32(v263, v222, bsl_r(v266, (lo::<2, 4>(v213)), splat(4294967295u32 as u32)));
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
									v309 = fla((fp as u64).wrapping_add(15104), 4);
									v770 = (fp as u64).wrapping_add(15104);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v311 = fla((fp as u64).wrapping_add(15360), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v313 = bsl_w(v283, splat64(0u64 as u64), v90);
									v314 = fla((fp as u64).wrapping_add(15616), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v316 = bsl_w(v283, splat64(0u64 as u64), v132);
									v317 = fla((fp as u64).wrapping_add(15872), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v319 = bsl_w(v283, splat64(0u64 as u64), v91);
									v320 = fla((fp as u64).wrapping_add(16128), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v322 = bsl_w(v283, splat64(0u64 as u64), v133);
									v323 = fla((fp as u64).wrapping_add(16384), 4);
									{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v325 = bsl_r(v283, splat(0u32 as u32), v92);
									v326 = fla((fp as u64).wrapping_add(16512), 4);
									{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v330, v331, v332) = (v283, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v333 = any(&v330);
											if v333 {
												v337 = lda_u32(v45, v330);
												v338 = clt_r(splat(v331 as u32), v337);
												v341 = and_r(v338, ceq_r(v332, R([vdupq_n_u32(0); 2])));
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
															v355 = { let c0: R<2> = splat(v331 as u32); i93e5a1867bc3a489(cx, fp.wrapping_add(22016), v351[0], v351[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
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
															v364 = { let c0: R<2> = splat(v331 as u32); i84d186366d78fde2(cx, fp.wrapping_add(22016), v361[0], v361[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v134[0], v134[1], v134[2], v134[3]) };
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
														v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v379 as u32)), R([vdupq_n_u32(0); 2]))), v398);
														v408 = bsl_r(v399, splat(v379 as u32), v406);
														v409 = lda_u32(v45, v378);
														v410 = cge_r(v408, v409);
														v415 = orr_r(v410, ne64(and_r(shrv64(v134, and_r(lo::<2, 4>(cat_w(v408, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v416 = v415;
														v417 = bic_r(v378, v416);
														v418 = any(&v417);
														if v418 {
															v441 = i93e5a1867bc3a489(cx, fp.wrapping_add(22016), v417[0], v417[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v408[0], v408[1]);
															v443 = bsl_r(v417, ceq_r(v441, R([vdupq_n_u32(0); 2])), v415);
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
																	v477 = i84d186366d78fde2(cx, fp.wrapping_add(22016), v454[0], v454[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v408[0], v408[1], v134[0], v134[1], v134[2], v134[3]);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 2])), v335);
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
																v490 = fla((fp as u64).wrapping_add(17664), 4);
																v491 = fla((fp as u64).wrapping_add(33536), 4);
																v761 = (fp as u64).wrapping_add(33536);
																i22aede57c68df019(cx, fp.wrapping_add(36864), v487[0], v487[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v408[0], v408[1], v134[0], v134[1], v134[2], v134[3], v761);
																v493 = fla((fp as u64).wrapping_add(35328), 4);
																cpyw((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(33536), &v487, 48);
																v495 = fla((fp as u64).wrapping_add(19200), 4);
																cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(35328), &v487, 48);
																cpyw((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(19200), &v487, 48);
																v499 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v501 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v503 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v505 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(768u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v507 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v509 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1280u64)).wrapping_add(0) as *const u32).add(4 * r))));
																v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r))));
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
																		v529 = fla((fp as u64).wrapping_add(20736), 4);
																		v769 = (fp as u64).wrapping_add(20736);
																		v530 = i3bb945c850e2b921(cx, fp.wrapping_add(22016), v525[0], v525[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v408[0], v408[1], v134[0], v134[1], v134[2], v134[3], v769);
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
																						v552 = and_r(v531, ceq_r(v390, R([vdupq_n_u32(0); 2])));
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
																									v572 = fla((fp as u64).wrapping_add(22016), 4);
																									cpyw((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v564, 48);
																									v574 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v575 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(24064), v564[0], v564[1], v574[0], v574[1], v574[2], v574[3], c0[0], c0[1], c0[2], c0[3]) };
																									v576 = fla((fp as u64).wrapping_add(22272), 4);
																									v577 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v578 = add64(v575, v577);
																									v580 = lt64(v578, v575);
																									v581 = bic_r(v564, v580);
																									v582 = bsl_w(v581, v578, splat64(18446744073709551615u64 as u64));
																									cpyw((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v564, 48);
																									v584 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v585 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(24064), v564[0], v564[1], v584[0], v584[1], v584[2], v584[3], c0[0], c0[1], c0[2], c0[3]) };
																									v586 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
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
																	v547 = cne_r(v545, R([vdupq_n_u32(0); 2]));
																	v548 = and_r(v525, v547);
																	v549 = any(&v548);
																	if v549 {
																		v599 = bsl_r(v548, v408, v389);
																		{ let v: R<4> = v512; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		{ let v: R<4> = v513; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v602 = bsl_w(v548, v513, v391);
																		{ let v: R<4> = v514; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v604 = bsl_w(v548, v514, v392);
																		{ let v: R<4> = v515; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v606 = bsl_w(v548, v515, v393);
																		{ let v: R<4> = v516; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v608 = bsl_w(v548, v516, v394);
																		{ let v = v517; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v610 = bsl_r(v548, v517, v395);
																		{ let v = v518; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
													v634 = ceq_r(v423, R([vdupq_n_u32(0); 2]));
													v635 = and_r(v629, v634);
													v637 = bsl_r(v635, add_r(v100, splat(1u32 as u32)), v100);
													v638 = ia02c1e28a5607164(cx, fp.wrapping_add(22016), v629[0], v629[1], v770, v136[0], v136[1], v136[2], v136[3], v137[0], v137[1], v137[2], v137[3]);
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
														v658 = { let c0: R<4> = shr64(v655, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(23552), v648[0], v648[1], c0[0], c0[1], c0[2], c0[3], v656[0], v656[1], v656[2], v656[3]) };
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
														v668 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v421), R([vdupq_n_u32(0); 2])));
														sta_u8(v668, v629, and_r(v425, splat(0xff)));
														v671 = add_r(v44, splat(152u32 as u32));
														v675 = add64(a6, cat_w(add_r(v671, mul_r(splat(4u32 as u32), v421)), R([vdupq_n_u32(0); 2])));
														v677 = lt64(splat64(4294967295u64 as u64), v426);
														v678 = bic_r(v629, v677);
														sta_u32(v675, v629, bsl_r(v678, (lo::<2, 4>(v426)), splat(4294967295u32 as u32)));
														v685 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 2])));
														sta_u8(v685, v629, and_r(v421, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v691 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v421, R([vdupq_n_u32(0); 2]))), splat(63)));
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
										v725 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v711), R([vdupq_n_u32(0); 2])));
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
				{ let v: R<4> = v88; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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

/// `cand_id`, called.
pub(super) unsafe extern "C" fn i57177d162ae34ec6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
			v24 = v23;
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				v33 = add64(a1, splat64(12u64 as u64));
				v34 = lda_u32(v33, v26);
				v35 = add64(a1, splat64(8u64 as u64));
				v36 = lda_u32(v35, v26);
				v39 = clt_r(a2, sub_r(v34, v36));
				v40 = and_r(v26, v39);
				v41 = lda_u32(v35, v40);
				v43 = bsl_r(v40, add_r(v41, a2), a2);
				v44 = orr_r(v25, v40);
				v45 = bic_r(v26, v44);
				v46 = any(&v45);
				if v46 {
					v49 = lda_u32(v33, v45);
					v50 = lda_u32(v35, v45);
					v52 = sub_r(a2, sub_r(v49, v50));
					v54 = lda_u32(add64(a1, splat64(4u64 as u64)), v45);
					(v57, v58, v59, v60, v61, v62) = (v45, v54, splat(v5 as u32), v52, v43, v44);
					'l8: loop {
						'b13: {
							v63 = any(&v57);
							if v63 {
								v68 = lda_u32(a1, v57);
								v69 = cne_r(v58, v68);
								v72 = and_r(v69, cne_r(v58, splat(4294967295u32 as u32)));
								v73 = and_r(v57, v72);
								v74 = any(&v73);
								if v74 {
									'b16: {
										v77 = fla((fp as u64).wrapping_add(6912), 80);
										v78 = fla((fp as u64).wrapping_add(9472), 80);
										v79 = (l64(a0)[first(&v73) & 7] as u64);
										v81 = eq64(a0, splat64(v79 as u64));
										v82 = bic_r(v73, v81);
										v83 = any(&v82);
										if v83 {
											i12cad7b607542d85(cx, fp.wrapping_add(13312), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1]);
											v87 = fla((fp as u64).wrapping_add(22016), 80);
											cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v73, 80);
											break 'b16;
										} else {
											i4ef657b8f2763438(cx, fp.wrapping_add(13312), v73[0], v73[1], v79, v58[0], v58[1]);
											v91 = fla((fp as u64).wrapping_add(22016), 80);
											cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v73, 80);
											break 'b16;
										}
									}
									'b19: {
										cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v73, 80);
										v96 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v97 = bsl_r(v73, v96, v59);
										v98 = ibdef143e38c1715e(cx, fp.wrapping_add(13312), v73[0], v73[1], v77[0], v77[1], v77[2], v77[3]);
										v100 = clt_r(v60, v98);
										v101 = and_r(v73, v100);
										v102 = any(&v101);
										if v102 {
											v104 = i60d128c0c4d46a20(cx, fp.wrapping_add(13312), v101[0], v101[1], a0[0], a0[1], a0[2], a0[3], v77[0], v77[1], v77[2], v77[3], v60[0], v60[1]);
											v105 = lda_u32(v35, v101);
											v107 = clt_r(v104, v105);
											v108 = bic_r(v101, v107);
											v110 = bsl_r(v101, bsl_r(v108, splat(4294967295u32 as u32), v104), v61);
											v111 = orr_r(v62, v101);
											(v114, v115) = (v111, v110);
											break 'b19;
										} else {
											(v114, v115) = (v62, v61);
											break 'b19;
										}
									}
									v116 = bic_r(v73, v114);
									v118 = bsl_r(v116, sub_r(v60, v98), v60);
									v119 = bsl_r(v116, v97, v58);
									(v57, v58, v59, v60, v61, v62) = (v116, v119, v97, v118, v115, v114);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						v65 = bic_r(v45, v62);
						v66 = bsl_r(v65, splat(4294967295u32 as u32), v61);
						v31 = v66;
						break 'b5;
					}
				} else {
					v31 = v43;
					break 'b5;
				}
			} else {
				v31 = a2;
				break 'b5;
			}
		} else {
			v29 = i266869256c8629b1(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, a2[0], a2[1]);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `same_key`, called.
pub(super) unsafe extern "C" fn i57449d96b77c4ba0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<2, 4>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i4575c124eb42ae82(cx, fp.wrapping_add(9216), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v36[0], v36[1]);
					v38 = i4575c124eb42ae82(cx, fp.wrapping_add(9216), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v36[0], v36[1]);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `fx_own`, called.
pub(super) unsafe extern "C" fn i575644dad12e662b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `ch_reaches`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i576388de1b1db264(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v16: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v33: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v53: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v54: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v58: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v171: bool;
	let mut v59: bool;
	let mut v82: u32;
	let mut v87: u32;
	let mut v91: u32;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v157: u32;
	let mut v93: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: bool;
	let mut v176: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v95: u32;
	let mut v99: u32;
	let mut v100: bool;
	let mut v178: u32;
	let mut v182: u32;
	let mut v183: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	let mut v197: u32;
	let mut v199: bool;
	let mut v202: bool;
	let mut v122: u32;
	let mut v127: u32;
	let mut v131: u32;
	let mut v206: u32;
	let mut v211: u32;
	let mut v215: u32;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v104: bool;
	let mut v137: u32;
	let mut v222: u32;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v149: u32;
	let mut v106: bool;
	let mut v227: bool;
	let mut v228: R<2>;
	let mut v236: u32;
	let mut v145: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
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
	'l4: loop {
		'b12: {
			if v17 {
				(v43, v44) = (0u32, false);
				'l11: loop {
					'b19: {
						v46 = 2560u32.wrapping_add(24u32.wrapping_mul(v43));
						v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v51 = (v50 == 0u32);
						if v51 {
							v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v65 = (v64 > 0u32);
							v68 = v65;
							break 'b19;
						} else {
							v68 = v51;
							break 'b19;
						}
					}
					'b27: {
						if ((!v68)) {
							v58 = v44;
							break 'b27;
						} else {
							v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
							v75 = (((v74 as u64)) as *const u32).read_unaligned();
							if ((((v75 & 4u32)) != 0u32)) {
								v58 = v44;
								break 'b27;
							} else {
								v82 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
								v87 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v82)) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v87.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v17 {
									v93 = 0u32;
									'l42: loop {
										'b50: {
											v95 = 2560u32.wrapping_add(24u32.wrapping_mul(v93));
											v99 = (((a0.wrapping_add(((v95.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v100 = (v99 == 0u32);
											if v100 {
												v112 = (((a0.wrapping_add(((v95.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v113 = (v112 > 0u32);
												v116 = v113;
												break 'b50;
											} else {
												v116 = v100;
												break 'b50;
											}
										}
										'b56: {
											if ((!v116)) {
												break 'b56;
											} else {
												'b66: {
													v122 = (((a0.wrapping_add(((v95 as u64))) as u64)) as *const u32).read_unaligned();
													v127 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v122)) as u64))) as u64)) as *const u32).read_unaligned();
													v131 = (((a0.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v131 != a3)) {
														v137 = (((a0.wrapping_add(((v95.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v137 & 4u32)) == 0u32)) {
															break 'b56;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v106 = iaadcc71f6baec626(cx, fp.wrapping_add(3072), v2[0], v2[1], a0, a2, v93, v91);
												if ((!v106)) {
													break 'b56;
												} else {
													v145 = (((v74 as u64)) as *const u32).read_unaligned();
													(((v74 as u64)) as *mut u32).write_unaligned(((v145 | 4u32)));
													v58 = true;
													break 'b27;
												}
											}
										}
										v104 = any(&v2);
										if v104 {
											v149 = v93.wrapping_add(1u32);
											if v104 {
												if ((v149 < a1)) {
													v93 = v149;
													continue 'l42;
												} else {
													v58 = v44;
													break 'b27;
												}
											} else {
												v58 = v44;
												break 'b27;
											}
										} else {
											v58 = v44;
											break 'b27;
										}
									}
								} else {
									v58 = v44;
									break 'b27;
								}
							}
						}
					}
					v59 = any(&v2);
					if v59 {
						v157 = v43.wrapping_add(1u32);
						if v59 {
							if ((v157 < a1)) {
								(v43, v44) = (v157, v58);
								continue 'l11;
							} else {
								v53 = v58;
								break 'b12;
							}
						} else {
							v53 = v58;
							break 'b12;
						}
					} else {
						v53 = v58;
						break 'b12;
					}
				}
			} else {
				v53 = false;
				break 'b12;
			}
		}
		'b22: {
			v54 = any(&v2);
			if v54 {
				if v53 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v54 {
				'b39: {
					if v54 {
						if v17 {
							(v173, v174, v175, v176) = (v2, 0u32, v16, v9);
							'l43: loop {
								'b51: {
									v178 = 2560u32.wrapping_add(24u32.wrapping_mul(v174));
									v182 = (((base_on(&v173, (a0.wrapping_add(((v178.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v183 = (v182 == 0u32);
									if v183 {
										v197 = (((base_on(&v173, (a0.wrapping_add(((v178.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v199 = if any(&v173) { ((v197 > 0u32)) } else { v183 };
										v202 = v199;
										break 'b51;
									} else {
										v202 = v183;
										break 'b51;
									}
								}
								'b61: {
									if v202 {
										v206 = (((base_on(&v173, (a0.wrapping_add(((v178 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v211 = (((base_on(&v173, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v206)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v215 = (((base_on(&v173, (a0.wrapping_add(((v211.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v215 == a4)) {
											v222 = (((base_on(&v173, (a0.wrapping_add(((v178.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((((v222 & 4u32)) != 0u32)) {
												v227 = if any(&v173) { true } else { v175 };
												v228 = orr_r(v176, v173);
												(v231, v232) = (v228, v227);
												break 'b61;
											} else {
												(v231, v232) = (v176, v175);
												break 'b61;
											}
										} else {
											(v231, v232) = (v176, v175);
											break 'b61;
										}
									} else {
										(v231, v232) = (v176, v175);
										break 'b61;
									}
								}
								v233 = bic_r(v173, v231);
								v234 = any(&v233);
								if v234 {
									v236 = v174.wrapping_add(1u32);
									if v234 {
										if ((v236 < a1)) {
											(v173, v174, v175, v176) = (v233, v236, v232, v231);
											continue 'l43;
										} else {
											(v185, v186) = (v231, v232);
											break 'b39;
										}
									} else {
										(v185, v186) = (v231, v232);
										break 'b39;
									}
								} else {
									(v185, v186) = (v231, v232);
									break 'b39;
								}
							}
						} else {
							(v185, v186) = (v9, v16);
							break 'b39;
						}
					} else {
						(v185, v186) = (v9, v16);
						break 'b39;
					}
				}
				v187 = bic_r(v2, v185);
				v188 = if any(&v187) { false } else { v186 };
				v171 = v188;
				break 'b32;
			} else {
				v171 = v16;
				break 'b32;
			}
		}
		return v171;
	}
}

/// `probe_built`, called.
pub(super) unsafe extern "C" fn i576d1e79df802223(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v94 = fla((fp as u64).wrapping_add(0), 4);
		v95 = (fp as u64).wrapping_add(0);
		v96 = a4.wrapping_sub(v95);
		v97 = add64(v94, splat64(v96 as u64));
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ib6d82fabe521f90d(cx, fp.wrapping_add(12800), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = fla((fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i12cad7b607542d85(cx, fp.wrapping_add(12800), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], v35[0], v35[1]);
									v60 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i4ef657b8f2763438(cx, fp.wrapping_add(12800), v46[0], v46[1], v52, v35[0], v35[1]);
									v64 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i50f054267057617d(cx, fp.wrapping_add(12800), v46[0], v46[1], v50[0], v50[1], v50[2], v50[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									{ let v: R<4> = add64(v87, v86); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v82, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v82, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i57769928965c527e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = id452f5a3df6d985e(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = id452f5a3df6d985e(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn i5793ec6c16195f48(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i6dd0aaea10bba260(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `packed_col`, called.
pub(super) unsafe extern "C" fn i57b0c8c4a34f60d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i71b77df53d5e168a(cx, fp.wrapping_add(0), v3[0], v3[1], v8, a1[0], a1[1]);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `house_hash_items`'s chunk of every lane.
pub(super) unsafe fn i57c53aae8ab32151(cx: Cx) {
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
	i4de911900416ffbb(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_head_col`, called.
pub(super) unsafe extern "C" fn i581c0c2f05356710(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v58: R<4>;
	let mut v88: R<4>;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v81: i64;
	let mut v86: i64;
	'b3: {
		v2 = k;
		v23 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(((v39.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			v46 = (fp as u64).wrapping_add(39168);
			iabb595b296e44915(cx, fp.wrapping_add(57856), v2[0], v2[1], a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v48 = (fp as u64).wrapping_add(77312);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 288);
			v50 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v46 as u64) as *const u8, (v50 as u64) as *mut u8, 288);
			v52 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v50 as u64) as *const u8, (v52 as u64) as *mut u8, 288);
			v58 = i2ab4066c4a845970(cx, fp.wrapping_add(30720), v2[0], v2[1], v52, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v58;
			break 'b3;
		} else {
			v60 = (((v24 as u64)) as *const u32).read_unaligned();
			v67 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v60.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v68 = (fp as u64).wrapping_add(18944);
			v69 = (fp as u64).wrapping_add(24576);
			i1ccd0e43431b94f4(cx, fp.wrapping_add(30720), v2[0], v2[1], a0, a2, v67, a3, v23);
			v71 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
			core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
			v80 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v67).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v81 = (v80 as i64);
			v86 = i453638381566e8e9(cx, fp.wrapping_add(30720), v2[0], v2[1], a1, v68, v81, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = splat64(v86 as u64);
			break 'b3;
		}
	}
	return v88;
}

/// `wv_pcol`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i582a4eefda5d94f5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v65: R<2>;
	let mut v73: u32;
	let mut v76: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35) = (0u32, v5, v15);
					'l6: loop {
						'b12: {
							v39 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))));
							v43 = (((v19.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v46 = (((v19.wrapping_add(((v39 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v46 == 2u32)) {
								if ((((v43 & 255u32)) == v21)) {
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v65 = orr_r(v34, v0);
										(v68, v69) = (v65, v33);
										break 'b12;
									} else {
										(v68, v69) = (v34, v35);
										break 'b12;
									}
								} else {
									(v68, v69) = (v34, v35);
									break 'b12;
								}
							} else {
								(v68, v69) = (v34, v35);
								break 'b12;
							}
						}
						v70 = bic_r(v0, v68);
						v71 = any(&v70);
						if v71 {
							v73 = v33.wrapping_add(1u32);
							if v71 {
								v76 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v73 < v76)) {
									(v33, v34, v35) = (v73, v68, v69);
									continue 'l6;
								} else {
									(v49, v50) = (v68, v69);
									break 'b7;
								}
							} else {
								(v49, v50) = (v68, v69);
								break 'b7;
							}
						} else {
							(v49, v50) = (v68, v69);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v5, v15);
					break 'b7;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = if any(&v51) { 4294967295u32 } else { v50 };
			v31 = v52;
			break 'b3;
		}
	}
	return v31;
}

/// `intern_hash_inner`, called.
pub(super) unsafe extern "C" fn i5876e809159061a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<4>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(37376), v7[0], v7[1]);
	v59 = (fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(37376), v7[0], v7[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(37376), v7[0], v7[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 176);
					v109 = fla((fp as u64).wrapping_add(25600), 176);
					i6d7d0ac99ab9e60b(cx, fp.wrapping_add(37376), v105[0], v105[1], v56, v70, v73);
					v111 = fla((fp as u64).wrapping_add(50176), 176);
					cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(50176), &v105, 176);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25600), &v105, 176);
					v114 = (fp as u64).wrapping_add(31232);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v105[0], v105[1], v56, v116);
					v118 = (fp as u64).wrapping_add(37632);
					core::ptr::write_bytes((v118 as u64) as *mut u8, 0, 16);
					(((v118 as u64)) as *mut u64).write_unaligned(v117);
					v121 = (fp as u64).wrapping_add(37640);
					v123 = (((v117.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v121 as u64)) as *mut u32).write_unaligned(v123);
					v125 = (fp as u64).wrapping_add(38400);
					core::ptr::copy((v118 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
					v127 = (fp as u64).wrapping_add(31744);
					core::ptr::copy((v125 as u64) as *const u8, (v127 as u64) as *mut u8, 16);
					core::ptr::copy((v127 as u64) as *const u8, (v114 as u64) as *mut u8, 16);
					v130 = fla((fp as u64).wrapping_add(32256), 56);
					v131 = fla((fp as u64).wrapping_add(34048), 56);
					i792c41f2e8b538f4(cx, fp.wrapping_add(37376), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3], v96[0], v96[1]);
					v133 = fla((fp as u64).wrapping_add(40960), 56);
					cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(40960), &v105, 56);
					v135 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(0u64), iota(0), 56), &v105, 24);
					v138 = add64(v130, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(24u64), iota(0), 56), &v105, 24);
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v146 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v147 = v142;
					v148 = and_r(v105, v147);
					v149 = any(&v148);
					if v149 {
						v152 = i1b893cb7988fc24d(cx, fp.wrapping_add(37376), v148[0], v148[1], v130[0], v130[1], v130[2], v130[3]);
						v153 = { let c0: R<4> = splat64(v114 as u64); ifef1bdd3bd83b4e6(cx, fp.wrapping_add(37376), v148[0], v148[1], c0[0], c0[1], c0[2], c0[3], v130[0], v130[1], v130[2], v130[3], v152[0], v152[1], v152[2], v152[3]) };
						v154 = bsl_r(v148, v153, splat(0u32 as u32));
						v156 = ceq_r(v154, splat(4294967295u32 as u32));
						v157 = and_r(v148, v156);
						v158 = v144;
						v159 = bic_r(v157, v158);
						v161 = bsl_r(v157, bsl_r(v159, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v154);
						v164 = v161;
						break 'b12;
					} else {
						v164 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = v146;
					v166 = and_r(v105, v165);
					v167 = any(&v166);
					if v167 {
						v169 = i1b893cb7988fc24d(cx, fp.wrapping_add(37376), v166[0], v166[1], v138[0], v138[1], v138[2], v138[3]);
						v170 = { let c0: R<4> = splat64(v114 as u64); ifef1bdd3bd83b4e6(cx, fp.wrapping_add(37376), v166[0], v166[1], c0[0], c0[1], c0[2], c0[3], v138[0], v138[1], v138[2], v138[3], v169[0], v169[1], v169[2], v169[3]) };
						v171 = bsl_r(v166, v170, splat(0u32 as u32));
						v173 = ceq_r(v171, splat(4294967295u32 as u32));
						v174 = and_r(v166, v173);
						v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
						v178 = v175;
						break 'b15;
					} else {
						v178 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v180 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = ifb64803d849ff25c(cx, fp.wrapping_add(37376), v105[0], v105[1], v56, v180);
				v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v184 = cat_w(v183, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v183); stj_u32(v105, v164, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				{ let i = words2(v183); stj_u32(v105, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

