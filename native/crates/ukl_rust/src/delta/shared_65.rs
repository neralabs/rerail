//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn icc118b2fcb86f662(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7: bool, a8: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v7: R<2>;
	let mut v735: R<4>;
	let mut v736: u64;
	let mut v737: u64;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v740: u64;
	let mut v741: u64;
	let mut v742: R<4>;
	let mut v743: R<4>;
	let mut v744: u64;
	let mut v745: u64;
	let mut v746: R<4>;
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
	let mut v694: R<2>;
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
	let mut v703: u32;
	let mut v704: R<2>;
	let mut v701: R<2>;
	let mut v161: R<4>;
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
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v705: u64;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v324: R<2>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v301: R<2>;
	let mut v718: R<4>;
	let mut v722: R<2>;
	let mut v725: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v271: u32;
	let mut v327: bool;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v329: R<2>;
	let mut v727: u32;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v340: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v245: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v257: R<4>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v418: R<4>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v631: R<4>;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v639: R<4>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v369: u32;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v656: R<4>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<2>;
	let mut v661: R<4>;
	let mut v664: R<2>;
	let mut v668: R<4>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v678: R<4>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v684: R<4>;
	let mut v686: R<4>;
	let mut v688: R<4>;
	let mut v690: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v608: u32;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v494: R<4>;
	let mut v496: R<4>;
	let mut v498: R<4>;
	let mut v500: R<4>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v538: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v551: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v561: R<2>;
	let mut v552: R<2>;
	let mut v592: R<2>;
	let mut v595: R<4>;
	let mut v597: R<4>;
	let mut v599: R<4>;
	let mut v601: R<4>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v565: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v563: R<2>;
	let mut v590: R<2>;
	'b4: {
		v7 = k;
		v735 = fla((fp as u64).wrapping_add(0), 4);
		v736 = (fp as u64).wrapping_add(0);
		v737 = a4.wrapping_sub(v736);
		v738 = add64(v735, splat64(v737 as u64));
		v739 = fla((fp as u64).wrapping_add(0), 4);
		v740 = (fp as u64).wrapping_add(0);
		v741 = a5.wrapping_sub(v740);
		v742 = add64(v739, splat64(v741 as u64));
		v743 = fla((fp as u64).wrapping_add(0), 4);
		v744 = (fp as u64).wrapping_add(0);
		v745 = a8.wrapping_sub(v744);
		v746 = add64(v743, splat64(v745 as u64));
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
												v161 = fla((fp as u64).wrapping_add(13056), 4);
												v162 = { let c0: R<2> = splat(v117 as u32); i2dbdfb2fce65f870(cx, fp.wrapping_add(19968), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v118[0], v118[1], v118[2], v118[3], v161[0], v161[1], v161[2], v161[3]) };
												v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = { let c0: R<2> = splat(v117 as u32); i9fea292159da116d(cx, fp.wrapping_add(19968), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v118[0], v118[1], v118[2], v118[3]) };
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
												v196 = fla((fp as u64).wrapping_add(13312), 48);
												{ let c0: R<2> = splat(v117 as u32); i9371dc4a79bebc52(cx, fp.wrapping_add(32768), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v118[0], v118[1], v118[2], v118[3], v196[0], v196[1], v196[2], v196[3]) };
												v199 = ld_u64(((fp as u64).wrapping_add(13312).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v201 = ld_u64(((fp as u64).wrapping_add(13312).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v203 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v205 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v206 = bsl_w(v193, v199, v120);
												v207 = bsl_w(v193, v201, v121);
												v208 = bsl_r(v193, v203, v122);
												v209 = bsl_r(v193, v205, v123);
												v211 = ceq_r(v209, splat(0u32 as u32));
												v212 = and_r(v193, v211);
												v213 = bsl_r(v212, splat(if false { u32::MAX } else { 0 }), v124);
												v214 = orr_r(v119, v212);
												v215 = bic_r(v193, v191);
												v216 = bic_r(v215, v214);
												v217 = any(&v216);
												if v217 {
													'b69: {
														v220 = i80fd93a1451f0f28(cx, fp.wrapping_add(19968), v216[0], v216[1], v196[0], v196[1], v196[2], v196[3], v125[0], v125[1], v125[2], v125[3], v126[0], v126[1], v126[2], v126[3]);
														v221 = bsl_w(v216, v220, v125);
														v222 = ge64(splat64(4294967295u64 as u64), v126);
														v225 = and_r(v222, ge64(splat64(4294967295u64 as u64), v206));
														v226 = and_r(v216, v225);
														v228 = shr64(mul64(v126, v206), (16u64 as u32) % 64);
														v229 = bic_r(v216, v191);
														v230 = bic_r(v229, v226);
														v231 = any(&v230);
														if v231 {
															v235 = ge64(v126, v206);
															v236 = bic_r(v230, v235);
															v237 = bsl_w(v236, v206, v126);
															v238 = bsl_w(v236, v126, v206);
															v240 = { let c0: R<4> = shr64(v237, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(21504), v230[0], v230[1], c0[0], c0[1], c0[2], c0[3], v238[0], v238[1], v238[2], v238[3]) };
															v241 = bsl_w(v230, v240, v228);
															v244 = v241;
															break 'b69;
														} else {
															v244 = v228;
															break 'b69;
														}
													}
													'b81: {
														v245 = bsl_w(v216, v244, v126);
														if a7 {
															v250 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v250, v216, and_r(v208, splat(0xff)));
															v253 = add_r(v44, splat(152u32 as u32));
															v257 = add64(a6, cat_w(add_r(v253, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 2])));
															v259 = lt64(splat64(4294967295u64 as u64), v207);
															v260 = bic_r(v216, v259);
															sta_u32(v257, v216, bsl_r(v260, (lo::<2, 4>(v207)), splat(4294967295u32 as u32)));
															break 'b81;
														} else {
															break 'b81;
														}
													}
													v268 = bsl_w(v216, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v269 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v214, v268, v206, v207, v208, v209, v213, v221, v245, v269);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v214, v118, v206, v207, v208, v209, v213, v125, v126, v127);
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
										v271 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v271, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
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
								v274 = v131;
								v275 = and_r(v140, v274);
								v276 = bic_r(v140, v275);
								v277 = bic_r(v276, v130);
								v278 = any(&v277);
								if v278 {
									v303 = fla((fp as u64).wrapping_add(13056), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13056)).wrapping_add(j as u64 * 48)) as *mut u8);
									v305 = fla((fp as u64).wrapping_add(13064), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13064)).wrapping_add(j as u64 * 48)) as *mut u8);
									v307 = bsl_w(v277, splat64(0u64 as u64), v90);
									v308 = fla((fp as u64).wrapping_add(13072), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13072)).wrapping_add(j as u64 * 48)) as *mut u8);
									v310 = bsl_w(v277, splat64(0u64 as u64), v132);
									v311 = fla((fp as u64).wrapping_add(13080), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13080)).wrapping_add(j as u64 * 48)) as *mut u8);
									v313 = bsl_w(v277, splat64(0u64 as u64), v91);
									v314 = fla((fp as u64).wrapping_add(13088), 48);
									stj_u64(v277, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13088)).wrapping_add(j as u64 * 48)) as *mut u8);
									v316 = bsl_w(v277, splat64(0u64 as u64), v133);
									v317 = fla((fp as u64).wrapping_add(13096), 48);
									stj_u32(v277, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(13096)).wrapping_add(j as u64 * 48)) as *mut u8);
									v319 = bsl_r(v277, splat(0u32 as u32), v92);
									v320 = fla((fp as u64).wrapping_add(13100), 48);
									stj_u32(v277, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(13100)).wrapping_add(j as u64 * 48)) as *mut u8);
									(v324, v325, v326) = (v277, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v327 = any(&v324);
											if v327 {
												v331 = lda_u32(v45, v324);
												v332 = clt_r(splat(v325 as u32), v331);
												v335 = and_r(v332, ceq_r(v326, R([vdupq_n_u32(0); 2])));
												v336 = and_r(v324, v335);
												v337 = any(&v336);
												if v337 {
													'b70: {
														v340 = (v325 as u64);
														v343 = eq64(and_r(shr64(v134, (v340 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v344 = v343;
														v345 = and_r(v336, v344);
														v346 = any(&v345);
														if v346 {
															v349 = { let c0: R<2> = splat(v325 as u32); ic3399e88337b2963(cx, fp.wrapping_add(19968), v345[0], v345[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
															v350 = bsl_r(v345, v349, v343);
															v353 = v350;
															break 'b70;
														} else {
															v353 = v343;
															break 'b70;
														}
													}
													'b82: {
														v354 = v353;
														v355 = and_r(v336, v354);
														v356 = any(&v355);
														if v356 {
															v358 = { let c0: R<2> = splat(v325 as u32); i9fea292159da116d(cx, fp.wrapping_add(19968), v355[0], v355[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v134[0], v134[1], v134[2], v134[3]) };
															v359 = bsl_r(v355, v358, v353);
															v362 = v359;
															break 'b82;
														} else {
															v362 = v353;
															break 'b82;
														}
													}
													v363 = v362;
													v364 = and_r(v336, v363);
													v365 = bsl_r(v364, splat(if true { u32::MAX } else { 0 }), v326);
													v366 = bic_r(v336, v130);
													v367 = any(&v366);
													if v367 {
														v369 = v325.wrapping_add(1u32);
														(v324, v325, v326) = (v366, v369, v365);
														continue 'l46;
													} else {
														v329 = v365;
														break 'b58;
													}
												} else {
													v329 = v326;
													break 'b58;
												}
											} else {
												v329 = v326;
												break 'b58;
											}
										}
										'b72: {
											if v278 {
												(v372, v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389) = (v277, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v307, v310, v313, v316, v319);
												'l71: loop {
													'b83: {
														v391 = ceq_r(a3, splat(2u32 as u32));
														v392 = and_r(v372, v391);
														v393 = bic_r(v372, v391);
														v394 = any(&v392);
														if v394 {
															v418 = lda_u64(add64(a1, splat64(16u64 as u64)), v392);
															v423 = lda_u8(add64(v418, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v373 as u32)), R([vdupq_n_u32(0); 2]))), v392);
															v424 = v423;
															v427 = v424;
															break 'b83;
														} else {
															v427 = splat(v35 as u32);
															break 'b83;
														}
													}
													'b92: {
														v428 = bsl_r(v393, splat(v373 as u32), v427);
														v429 = lda_u32(v45, v372);
														v430 = cge_r(v428, v429);
														v435 = orr_r(v430, ne64(and_r(shrv64(v134, and_r(lo::<2, 4>(cat_w(v428, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v436 = v435;
														v437 = bic_r(v372, v436);
														v438 = any(&v437);
														if v438 {
															v440 = ic3399e88337b2963(cx, fp.wrapping_add(19968), v437[0], v437[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v428[0], v428[1]);
															v442 = bsl_r(v437, ceq_r(v440, R([vdupq_n_u32(0); 2])), v435);
															v445 = v442;
															break 'b92;
														} else {
															v445 = v435;
															break 'b92;
														}
													}
													'b100: {
														v446 = v445;
														v447 = and_r(v372, v446);
														v448 = bic_r(v372, v447);
														v449 = bic_r(v448, v374);
														v450 = any(&v449);
														if v450 {
															'b102: {
																v452 = v329;
																v453 = and_r(v449, v452);
																v454 = any(&v453);
																if v454 {
																	v476 = i9fea292159da116d(cx, fp.wrapping_add(19968), v453[0], v453[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v428[0], v428[1], v134[0], v134[1], v134[2], v134[3]);
																	v478 = bsl_r(v453, ceq_r(v476, R([vdupq_n_u32(0); 2])), v329);
																	v481 = v478;
																	break 'b102;
																} else {
																	v481 = v329;
																	break 'b102;
																}
															}
															v482 = v481;
															v483 = and_r(v449, v482);
															v484 = orr_r(v447, v483);
															v485 = bic_r(v449, v484);
															v486 = bic_r(v485, v374);
															v487 = any(&v486);
															if v487 {
																v489 = fla((fp as u64).wrapping_add(15616), 48);
																i9371dc4a79bebc52(cx, fp.wrapping_add(32768), v486[0], v486[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v428[0], v428[1], v134[0], v134[1], v134[2], v134[3], v489[0], v489[1], v489[2], v489[3]);
																v492 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v494 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v496 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v498 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v500 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v502 = ld_u32(((fp as u64).wrapping_add(15616).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v504 = ld_u32(((fp as u64).wrapping_add(15616).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v505 = bsl_w(v486, v492, v375);
																v506 = bsl_w(v486, v494, v376);
																v507 = bsl_w(v486, v496, v377);
																v508 = bsl_w(v486, v498, v378);
																v509 = bsl_w(v486, v500, v379);
																v510 = bsl_r(v486, v502, v380);
																v511 = bsl_r(v486, v504, v381);
																v513 = ceq_r(v511, splat(0u32 as u32));
																v514 = and_r(v486, v513);
																v515 = bsl_r(v514, splat(if false { u32::MAX } else { 0 }), v382);
																v516 = orr_r(v374, v514);
																v517 = bic_r(v486, v484);
																v518 = bic_r(v517, v516);
																v519 = any(&v518);
																if v519 {
																	'b117: {
																		v522 = fla((fp as u64).wrapping_add(18688), 4);
																		v523 = i2dbdfb2fce65f870(cx, fp.wrapping_add(19968), v518[0], v518[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v428[0], v428[1], v134[0], v134[1], v134[2], v134[3], v522[0], v522[1], v522[2], v522[3]);
																		v524 = cne_r(v523, splat(0u32 as u32));
																		v525 = and_r(v524, splat(1));
																		v527 = ceq_r(v383, splat(4294967295u32 as u32));
																		v528 = bic_r(v518, v527);
																		v529 = any(&v528);
																		if v529 {
																			'b120: {
																				v533 = cne_r(a3, splat(1u32 as u32));
																				v534 = bic_r(v528, v533);
																				v535 = any(&v534);
																				if v535 {
																					'b125: {
																						v545 = and_r(v524, ceq_r(v384, R([vdupq_n_u32(0); 2])));
																						v546 = v545;
																						v547 = bic_r(v534, v546);
																						v548 = any(&v547);
																						if v548 {
																							'b126: {
																								v555 = ceq_r(v525, and_r(v384, splat(1)));
																								v556 = v555;
																								v557 = and_r(v547, v556);
																								v558 = any(&v557);
																								if v558 {
																									v565 = fla((fp as u64).wrapping_add(19968), 48);
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(15616), &v557, 48);
																									v567 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v568 = { let c0: R<4> = splat64(65536u64 as u64); i361fa68a319969e2(cx, fp.wrapping_add(22016), v557[0], v557[1], v567[0], v567[1], v567[2], v567[3], c0[0], c0[1], c0[2], c0[3]) };
																									v569 = fla((fp as u64).wrapping_add(19976), 48);
																									v570 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v571 = add64(v568, v570);
																									v573 = lt64(v571, v568);
																									v574 = bic_r(v557, v573);
																									v575 = bsl_w(v574, v571, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(13056), &v557, 48);
																									v577 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v578 = { let c0: R<4> = splat64(65536u64 as u64); i361fa68a319969e2(cx, fp.wrapping_add(22016), v557[0], v557[1], v577[0], v577[1], v577[2], v577[3], c0[0], c0[1], c0[2], c0[3]) };
																									v579 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v580 = add64(v578, v579);
																									v582 = lt64(v580, v578);
																									v583 = bic_r(v557, v582);
																									v586 = bsl_r(v557, lt64(v575, bsl_w(v583, v580, splat64(18446744073709551615u64 as u64))), v555);
																									v589 = v586;
																									break 'b126;
																								} else {
																									v589 = v555;
																									break 'b126;
																								}
																							}
																							v590 = bsl_r(v547, v589, v545);
																							v561 = v590;
																							break 'b125;
																						} else {
																							v561 = v545;
																							break 'b125;
																						}
																					}
																					v563 = bsl_r(v534, and_r(v561, splat(1)), splat((0i64 as i32) as u32));
																					v551 = v563;
																					break 'b120;
																				} else {
																					v551 = splat((0i64 as i32) as u32);
																					break 'b120;
																				}
																			}
																			v552 = bsl_r(v528, v551, splat((1i64 as i32) as u32));
																			v538 = v552;
																			break 'b117;
																		} else {
																			v538 = splat((1i64 as i32) as u32);
																			break 'b117;
																		}
																	}
																	v540 = cne_r(v538, R([vdupq_n_u32(0); 2]));
																	v541 = and_r(v518, v540);
																	v542 = any(&v541);
																	if v542 {
																		v592 = bsl_r(v541, v428, v383);
																		stj_u64(v541, v505, |j| (((fp as u64).wrapping_add(13056)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v541, v506, |j| (((fp as u64).wrapping_add(13064)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v595 = bsl_w(v541, v506, v385);
																		stj_u64(v541, v507, |j| (((fp as u64).wrapping_add(13072)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v597 = bsl_w(v541, v507, v386);
																		stj_u64(v541, v508, |j| (((fp as u64).wrapping_add(13080)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v599 = bsl_w(v541, v508, v387);
																		stj_u64(v541, v509, |j| (((fp as u64).wrapping_add(13088)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v601 = bsl_w(v541, v509, v388);
																		stj_u32(v541, v510, |j| (((fp as u64).wrapping_add(13096)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v603 = bsl_r(v541, v510, v389);
																		stj_u32(v541, v511, |j| (((fp as u64).wrapping_add(13100)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v605 = bsl_r(v541, v524, v384);
																		(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v516, v505, v506, v507, v508, v509, v510, v511, v515, v592, v605, v595, v597, v599, v601, v603);
																		break 'b100;
																	} else {
																		(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v516, v505, v506, v507, v508, v509, v510, v511, v515, v383, v384, v385, v386, v387, v388, v389);
																		break 'b100;
																	}
																} else {
																	(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v516, v505, v506, v507, v508, v509, v510, v511, v515, v383, v384, v385, v386, v387, v388, v389);
																	break 'b100;
																}
															} else {
																(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389);
																break 'b100;
															}
														} else {
															(v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389);
															break 'b100;
														}
													}
													v473 = bic_r(v372, v457);
													v474 = any(&v473);
													if v474 {
														v608 = v373.wrapping_add(1u32);
														if v474 {
															if ((v608 < 64u32)) {
																(v372, v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389) = (v473, v608, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472);
																continue 'l71;
															} else {
																(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v457, v466, v465, v467, v468, v472, v470, v469, v471, v458, v459, v460, v461, v462, v463, v464);
																break 'b72;
															}
														} else {
															(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v457, v466, v465, v467, v468, v472, v470, v469, v471, v458, v459, v460, v461, v462, v463, v464);
															break 'b72;
														}
													} else {
														(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v457, v466, v465, v467, v468, v472, v470, v469, v471, v458, v459, v460, v461, v462, v463, v464);
														break 'b72;
													}
												}
											} else {
												(v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v307, v319, v313, v310, v316, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v412 = bic_r(v277, v396);
										v413 = any(&v412);
										if v413 {
											v617 = ceq_r(v397, splat(4294967295u32 as u32));
											v618 = and_r(v412, v617);
											v619 = bsl_r(v618, splat(if false { u32::MAX } else { 0 }), v398);
											v620 = orr_r(v396, v618);
											v621 = bic_r(v412, v275);
											v622 = bic_r(v621, v620);
											v623 = any(&v622);
											if v623 {
												'b93: {
													v627 = ceq_r(v399, R([vdupq_n_u32(0); 2]));
													v628 = and_r(v622, v627);
													v630 = bsl_r(v628, add_r(v100, splat(1u32 as u32)), v100);
													v631 = i80fd93a1451f0f28(cx, fp.wrapping_add(19968), v622[0], v622[1], v303[0], v303[1], v303[2], v303[3], v136[0], v136[1], v136[2], v136[3], v137[0], v137[1], v137[2], v137[3]);
													v632 = bsl_w(v622, v631, v136);
													v633 = ge64(splat64(4294967295u64 as u64), v137);
													v636 = and_r(v633, ge64(splat64(4294967295u64 as u64), v400));
													v637 = and_r(v622, v636);
													v639 = shr64(mul64(v137, v400), (16u64 as u32) % 64);
													v640 = bic_r(v622, v275);
													v641 = bic_r(v640, v637);
													v642 = any(&v641);
													if v642 {
														v646 = ge64(v137, v400);
														v647 = bic_r(v641, v646);
														v648 = bsl_w(v647, v400, v137);
														v649 = bsl_w(v647, v137, v400);
														v651 = { let c0: R<4> = shr64(v648, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(21504), v641[0], v641[1], c0[0], c0[1], c0[2], c0[3], v649[0], v649[1], v649[2], v649[3]) };
														v652 = bsl_w(v641, v651, v639);
														v655 = v652;
														break 'b93;
													} else {
														v655 = v639;
														break 'b93;
													}
												}
												'b101: {
													v656 = bsl_w(v622, v655, v137);
													if a7 {
														v661 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v397), R([vdupq_n_u32(0); 2])));
														sta_u8(v661, v622, and_r(v401, splat(0xff)));
														v664 = add_r(v44, splat(152u32 as u32));
														v668 = add64(a6, cat_w(add_r(v664, mul_r(splat(4u32 as u32), v397)), R([vdupq_n_u32(0); 2])));
														v670 = lt64(splat64(4294967295u64 as u64), v402);
														v671 = bic_r(v622, v670);
														sta_u32(v668, v622, bsl_r(v671, (lo::<2, 4>(v402)), splat(4294967295u32 as u32)));
														v678 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 2])));
														sta_u8(v678, v622, and_r(v397, splat(0xff)));
														break 'b101;
													} else {
														break 'b101;
													}
												}
												v684 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v397, R([vdupq_n_u32(0); 2]))), splat(63)));
												v686 = bsl_w(v622, orr_r(v102, v684), v102);
												v688 = bsl_w(v622, orr_r(v134, v684), v134);
												v690 = bsl_r(v622, add_r(v101, splat(1u32 as u32)), v101);
												(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v620, v688, v403, v404, v619, v632, v656, v400, v402, v401, v405, v406, v407, v408, v409, v410, v411, v630, v690, v686);
												break 'b40;
											} else {
												(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v620, v134, v403, v404, v619, v136, v137, v400, v402, v401, v405, v406, v407, v408, v409, v410, v411, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v396, v134, v403, v404, v398, v136, v137, v400, v402, v401, v405, v406, v407, v408, v409, v410, v411, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v301 = bic_r(v110, v281);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v301, v282, v281, v283, v284, v138, v139, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300);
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
							(v703, v704) = (0u32, v101);
							'l34: loop {
								'b47: {
									v705 = (v703 as u64);
									v709 = eq64(and_r(shr64(v102, (v705 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v710 = and_r(v105, v709);
									v711 = any(&v710);
									if v711 {
										v718 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v704), R([vdupq_n_u32(0); 2])));
										sta_u8(v718, v710, splat(((v703 as u8)) as u32));
										v722 = bsl_r(v710, add_r(v704, splat(1u32 as u32)), v704);
										v725 = v722;
										break 'b47;
									} else {
										v725 = v704;
										break 'b47;
									}
								}
								if v106 {
									v727 = v703.wrapping_add(1u32);
									if v106 {
										if ((v727 < 64u32)) {
											(v703, v704) = (v727, v725);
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
				{ let v: R<4> = v88; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v737 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v741 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v741 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v745 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v745 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v701 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v694 = v701;
				break 'b23;
			} else {
				v694 = v87;
				break 'b23;
			}
		}
		return v694;
	}
}

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe extern "C" fn icc668b942b358a25(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `wv_pcol`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn icc68f55b44ee9745(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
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
		v17 = (((a0.wrapping_add(260u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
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
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a2)) {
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

/// `ch_counted_mark`, called.
pub(super) unsafe extern "C" fn icce01f7ce133eeda(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v47: u32;
	let mut v53: u32;
	'b4: {
		v1 = k;
		v18 = (((a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_add(48u32);
		v28 = (((a0.wrapping_add(((v23.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v28)) {
			(v31, v32) = (v24, 0u32);
			'l3: loop {
				v36 = (((a0.wrapping_add(((v31.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v31.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v53 = v32.wrapping_add(1u32);
					if v41 {
						if ((v53 < v28)) {
							(v31, v32) = (v40, v53);
							continue 'l3;
						} else {
							v43 = v40;
							break 'b4;
						}
					} else {
						v43 = v40;
						break 'b4;
					}
				} else {
					v43 = v40;
					break 'b4;
				}
			}
		} else {
			v43 = v24;
			break 'b4;
		}
	}
	v47 = (((a0.wrapping_add(((v43.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
	return ((((v47 & 16777216u32)) != 0u32));
}

/// `semi_change_clear_inner`, called.
pub(super) unsafe extern "C" fn icd0fc89e6fa9af38(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v145: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v162: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v8[0], v8[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v8[0], v8[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v8[0], v8[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = v71.wrapping_add(60u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v127 = clt_r(v94, splat(v125 as u32));
					v128 = and_r(v103, v127);
					v129 = any(&v128);
					if v129 {
						v131 = v68.wrapping_add(8u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v128[0], v128[1], v53, v132);
						v134 = (((v131 as u64)) as *const u32).read_unaligned();
						v135 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v128[0], v128[1], v53, v134);
						v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
						stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v145 = (((v106 as u64)) as *const u32).read_unaligned();
					if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v151 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v152 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v53, v151);
						v154 = (((v152.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v155 = 320u32.wrapping_add(v154);
						v157 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v159 = v155.wrapping_sub(v157).checked_div(4u32).unwrap_or(0);
						v162 = v159;
						break 'b18;
					} else {
						v162 = 0u32;
						break 'b18;
					}
				}
				v164 = clt_r(v94, splat(v162 as u32));
				v165 = and_r(v103, v164);
				v166 = any(&v165);
				if v166 {
					v168 = v68.wrapping_add(16u64);
					v169 = (((v168 as u64)) as *const u32).read_unaligned();
					v170 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v165[0], v165[1], v53, v169);
					v171 = (((v168 as u64)) as *const u32).read_unaligned();
					v172 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v165[0], v165[1], v53, v171);
					v174 = (((v172.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = add_r(splat(v174 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v170 as u64))) as *mut u8, v176, 1, v165, splat(0u32 as u32));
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

/// `ch_first2`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn icd10ff6482bc6d4f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v20: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v20 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla((fp as u64).wrapping_add(6400), 368);
			v12 = fla((fp as u64).wrapping_add(18176), 368);
			v13 = (fp as u64).wrapping_add(18176);
			v14 = (fp as u64).wrapping_add(61440);
			ife57c07d947a6150(cx, fp.wrapping_add(30720), v0[0], v0[1], a0, a1, 0u32, a2[0], a2[1], a2[2], a2[3], 1u32, a3[0], a3[1], a3[2], a3[3], v13.wrapping_sub(v14));
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v0, 368);
			v18 = ib2fa988c16469591(cx, fp.wrapping_add(30720), v0[0], v0[1], v11[0], v11[1], v11[2], v11[3]);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_arg`, called.
pub(super) unsafe extern "C" fn icd32903c5d492b67(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 368);
			v23 = fla((fp as u64).wrapping_add(19968), 368);
			v24 = (fp as u64).wrapping_add(19968);
			v25 = (fp as u64).wrapping_add(63488);
			ife57c07d947a6150(cx, fp.wrapping_add(32768), v0[0], v0[1], a0, v18, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v29 = ib2fa988c16469591(cx, fp.wrapping_add(32768), v0[0], v0[1], v22[0], v22[1], v22[2], v22[3]);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(2u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v46[0], v46[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(3u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v53[0], v53[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
									v59 = bsl_r(v53, eq64(v57, a4), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(4u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v64[0], v64[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(5u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v74[0], v74[1], a0, c0[0], c0[1], v34[0], v34[1], c1[0], c1[1]) };
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = ib2fa988c16469591(cx, fp.wrapping_add(32768), v85[0], v85[1], v22[0], v22[1], v22[2], v22[3]);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe extern "C" fn icd42be2efb346c44(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i865e546b5a8a383b(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_ends_here`, called.
pub(super) unsafe extern "C" fn icd8ea561c97f5fc5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(1536), v1[0], v1[1], a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe extern "C" fn icd98e229fd62dbfb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i77633baa331b0c96(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `phase_ixopen`, called.
pub(super) unsafe extern "C" fn icda2b5b390ed0f96(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v74: R<4>;
	let mut v76: u64;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v84: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v102: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v218: R<4>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v294: u32;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v272: R<2>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v29, v30, v31) = (v2, 0u32, v8);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = lda_u32(a2, v29);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = add64(a0, splat64(184u64 as u64));
				v42 = lda_u64(v41, v37);
				v43 = (l64(v42)[first(&v37) & 7] as u64);
				v44 = ia51eb65f00ffaab7(cx, fp.wrapping_add(19968), v37[0], v37[1], v43, a2[0], a2[1], a2[2], a2[3], v30);
				v45 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v30 as u32); i4f9071272bdb08ca(cx, fp.wrapping_add(19968), v37[0], v37[1], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1], a2[2], a2[3], c1[0], c1[1]) };
				v46 = (words2(v44)[first(&v37) & 7] as u32);
				v47 = ia24c94215107552e(cx, fp.wrapping_add(19968), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v46);
				v48 = add_r(v45, splat(0u32 as u32));
				{ let i = words2(v48); stj_u32(v37, v47, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v54, v55) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v56 = any(&v54);
						if v56 {
							v67 = clt_r(splat(v55 as u32), v47);
							v68 = and_r(v54, v67);
							v69 = any(&v68);
							if v69 {
								'b16: {
									v74 = add64(add64(splat64(a1 as u64), cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
									v76 = (2u32.wrapping_mul(v55) as u64);
									v77 = add64(v74, splat64(v76 as u64));
									v79 = ceq_r(v44, splat(4294967295u32 as u32));
									v80 = bic_r(v68, v79);
									v81 = any(&v80);
									if v81 {
										v84 = lda_u64(v41, v80);
										v91 = lda_u8(add64(v84, cat_w(add_r(add_r(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), splat(8u32 as u32)), splat(v55 as u32)), R([vdupq_n_u32(0); 2]))), v80);
										v93 = bsl_r(v80, v91, splat(v55 as u32));
										v96 = v93;
										break 'b16;
									} else {
										v96 = splat(v55 as u32);
										break 'b16;
									}
								}
								{ let i = words2(v45); stj_u16(v68, and_r(v96, splat(0xffff)), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64).wrapping_add((v76 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v99 = bic_r(v68, v31);
								v100 = any(&v99);
								if v100 {
									v102 = v55.wrapping_add(1u32);
									(v54, v55) = (v99, v102);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b19: {
						v58 = bic_r(v37, v31);
						v60 = lda_u32(add64(a2, splat64(4u64 as u64)), v58);
						v62 = cge_r(splat(v30 as u32), v60);
						v63 = and_r(v58, v62);
						v64 = any(&v63);
						if v64 {
							'b22: {
								v106 = ceq_r(v44, splat(4294967295u32 as u32));
								v107 = bic_r(v63, v106);
								v108 = any(&v107);
								if v108 {
									v117 = lda_u64(v41, v107);
									v122 = lda_u32(add64(v117, cat_w(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v107);
									v123 = bsl_r(v107, v122, splat(8u32 as u32));
									v126 = v123;
									break 'b22;
								} else {
									v126 = splat(8u32 as u32);
									break 'b22;
								}
							}
							'b30: {
								v129 = cne_r(and_r(v126, splat(2u32 as u32)), splat(0u32 as u32));
								v130 = and_r(v63, v129);
								v131 = bic_r(v63, v129);
								v132 = any(&v130);
								if v132 {
									v135 = lda_u32(add64(a2, splat64(24u64 as u64)), v130);
									v138 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v135, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
									v141 = v138;
									break 'b30;
								} else {
									v141 = splat(v13 as u32);
									break 'b30;
								}
							}
							v142 = bsl_r(v131, splat(0u32 as u32), v141);
							v145 = cne_r(and_r(v126, splat(4u32 as u32)), splat(0u32 as u32));
							v146 = and_r(v63, v145);
							v147 = bic_r(v63, v145);
							v148 = add64(a2, splat64(24u64 as u64));
							v149 = lda_u32(v148, v146);
							v150 = bsl_r(v147, splat(0u32 as u32), v149);
							v151 = lda_u32(v148, v63);
							v153 = { let c0: R<2> = mul_r(splat(4u32 as u32), v151); i4ea2373f728da1bc(cx, fp.wrapping_add(19968), v63[0], v63[1], a3, 1u32, c0[0], c0[1], 8u32) };
							v155 = { let c0: R<2> = mul_r(splat(8u32 as u32), v142); i4ea2373f728da1bc(cx, fp.wrapping_add(19968), v63[0], v63[1], a3, 1u32, c0[0], c0[1], 8u32) };
							v156 = i4ea2373f728da1bc(cx, fp.wrapping_add(19968), v63[0], v63[1], a3, 1u32, v150[0], v150[1], 8u32);
							v157 = ceq_r(v153, splat(4294967295u32 as u32));
							v159 = orr_r(v157, ceq_r(v155, splat(4294967295u32 as u32)));
							v162 = orr_r(v159, ceq_r(v156, splat(4294967295u32 as u32)));
							v163 = and_r(v63, v162);
							v164 = orr_r(v31, v163);
							v165 = bic_r(v63, v164);
							v166 = any(&v165);
							if v166 {
								v168 = add_r(v45, splat(4u32 as u32));
								{ let i = words2(v168); stj_u32(v165, splat(2u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v172 = add_r(v45, splat(40u32 as u32));
								v173 = lda_u32(v148, v165);
								i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v165[0], v165[1], a1, v172[0], v172[1], v153[0], v153[1], v173[0], v173[1], 4u32);
								{ let c0: R<2> = add_r(v45, splat(56u32 as u32)); i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v165[0], v165[1], a1, c0[0], c0[1], v155[0], v155[1], v142[0], v142[1], 8u32) };
								{ let c0: R<2> = add_r(v45, splat(72u32 as u32)); i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v165[0], v165[1], a1, c0[0], c0[1], v156[0], v156[1], v150[0], v150[1], 1u32) };
								(v111, v112) = (v165, v164);
								break 'b19;
							} else {
								(v111, v112) = (v8, v164);
								break 'b19;
							}
						} else {
							(v111, v112) = (v8, v31);
							break 'b19;
						}
					}
					'b29: {
						v113 = bic_r(v58, v111);
						v114 = bic_r(v113, v112);
						v115 = any(&v114);
						if v115 {
							'b33: {
								v181 = ceq_r(v47, splat(1u32 as u32));
								v182 = v181;
								v183 = and_r(v114, v182);
								v184 = add64(a2, splat64(20u64 as u64));
								v185 = lda_u32(v184, v183);
								v186 = add_r(v185, splat(32u32 as u32));
								v189 = ld_u32(base_on(&v183, 0u64.wrapping_add((a1 as u64))), ix_on(v183, v186), 1);
								v191 = and_r(v181, ceq_r(v189, splat(1u32 as u32)));
								v192 = v191;
								v193 = and_r(v114, v192);
								v194 = any(&v193);
								if v194 {
									'b38: {
										v201 = lda_u32(v184, v193);
										v205 = ld_u16((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v193, v201), 1);
										v206 = v205;
										v208 = ceq_r(v44, splat(4294967295u32 as u32));
										v209 = bic_r(v193, v208);
										v210 = any(&v209);
										if v210 {
											v218 = lda_u64(v41, v209);
											v225 = lda_u8(add64(v218, cat_w(add_r(add_r(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), splat(8u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
											v227 = bsl_r(v209, v225, splat(0u32 as u32));
											v230 = v227;
											break 'b38;
										} else {
											v230 = splat(0u32 as u32);
											break 'b38;
										}
									}
									v232 = bsl_r(v193, ceq_r(v206, v230), v191);
									v213 = v232;
									break 'b33;
								} else {
									v213 = v191;
									break 'b33;
								}
							}
							'b41: {
								v214 = v213;
								v215 = and_r(v114, v214);
								v216 = any(&v215);
								if v216 {
									v234 = add_r(v45, splat(4u32 as u32));
									{ let i = words2(v234); stj_u32(v215, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v238 = orr_r(v111, v215);
									v241 = v238;
									break 'b41;
								} else {
									v241 = v111;
									break 'b41;
								}
							}
							v242 = bic_r(v114, v241);
							v243 = bic_r(v242, v112);
							v244 = any(&v243);
							if v244 {
								v246 = add64(a2, splat64(32u64 as u64));
								v247 = lda_u32(v246, v243);
								v250 = { let c0: R<2> = mul_r(splat(4u32 as u32), add_r(v247, splat(1u32 as u32))); i4ea2373f728da1bc(cx, fp.wrapping_add(19968), v243[0], v243[1], a3, 1u32, c0[0], c0[1], 8u32) };
								v251 = add64(a2, splat64(24u64 as u64));
								v252 = lda_u32(v251, v243);
								v254 = cgt_r(v252, splat(1u32 as u32));
								v255 = and_r(v243, v254);
								v256 = bic_r(v243, v254);
								v257 = lda_u32(v251, v255);
								v260 = { let c0: R<2> = mul_r(splat(8u32 as u32), bsl_r(v256, splat(1u32 as u32), v257)); i4ea2373f728da1bc(cx, fp.wrapping_add(19968), v243[0], v243[1], a3, 1u32, c0[0], c0[1], 8u32) };
								v261 = ceq_r(v250, splat(4294967295u32 as u32));
								v264 = orr_r(v261, ceq_r(v260, splat(4294967295u32 as u32)));
								v265 = and_r(v243, v264);
								v266 = orr_r(v112, v265);
								v267 = bic_r(v243, v241);
								v268 = bic_r(v267, v266);
								v269 = any(&v268);
								if v269 {
									v272 = add_r(v45, splat(24u32 as u32));
									v274 = add64(splat64(a1 as u64), cat_w(v272, R([vdupq_n_u32(0); 2])));
									v275 = lda_u32(v246, v268);
									{ let i = words2(v272); stj_u64(v268, cat_w(sub_r(v275, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v279 = add_r(v45, splat(32u32 as u32));
									v280 = lda_u32(v246, v268);
									{ let c0: R<2> = add_r(v280, splat(1u32 as u32)); i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v268[0], v268[1], a1, v279[0], v279[1], v250[0], v250[1], c0[0], c0[1], 4u32) };
									v283 = add_r(v45, splat(40u32 as u32));
									v284 = lda_u32(v251, v268);
									i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v268[0], v268[1], a1, v283[0], v283[1], v260[0], v260[1], v284[0], v284[1], 4u32);
									v286 = add_r(v45, splat(48u32 as u32));
									v287 = lda_u32(v251, v268);
									v289 = add_r(v260, mul_r(splat(4u32 as u32), v287));
									v290 = lda_u32(v251, v268);
									i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v268[0], v268[1], a1, v286[0], v286[1], v289[0], v289[1], v290[0], v290[1], 4u32);
									v197 = v266;
									break 'b29;
								} else {
									v197 = v266;
									break 'b29;
								}
							} else {
								v197 = v112;
								break 'b29;
							}
						} else {
							v197 = v112;
							break 'b29;
						}
					}
					v198 = bic_r(v37, v197);
					v199 = any(&v198);
					if v199 {
						v294 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v198, v294, v197);
						continue 'l1;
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

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn icdb0cc4ffde56a23(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	v1 = k;
	v8 = ic93f82079bb25fb7(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = { let c0: R<2> = (lo::<2, 4>(v8)); i958c5bda1bee2885(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, v10[0], v10[1], c0[0], c0[1], 0u32, 1u32, a3[0], a3[1]) };
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `merge_sketch_items_n`, called.
pub(super) unsafe extern "C" fn icdb210c31663100f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v40: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(46080);
		i0cabbe0a0052c585(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v3[0], v3[1], v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v40 = 0u32;
			break 'b3;
		} else {
			v33 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v33 as u64) as *mut u8, 216);
			v35 = (fp as u64).wrapping_add(26296);
			v36 = (((v35 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn icdc52f5c1934cd2b(cx: Cx) {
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
	i4c850f7291a70d93(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `house_clear_items_n`, called.
pub(super) unsafe extern "C" fn ice0a2de2e72f3b64(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `work_of`, called.
pub(super) unsafe extern "C" fn ice6a4c104062c553(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v24: u32;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: R<4>;
	let mut v70: R<4>;
	v1 = k;
	v24 = (!63u32);
	v27 = a0.wrapping_add(((((623u32 & v24)) as u64)));
	v30 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v31 = 4u32.wrapping_mul(a1);
	v34 = (64u32.wrapping_add(v31).wrapping_add(63u32) & v24);
	v37 = (v34.wrapping_add(v31).wrapping_add(63u32) & v24);
	v40 = (v37.wrapping_add(v31).wrapping_add(63u32) & v24);
	v42 = 4u32.wrapping_mul(v30.wrapping_add(1u32));
	v45 = (v40.wrapping_add(v42).wrapping_add(63u32) & v24);
	v48 = (v45.wrapping_add(v42).wrapping_add(63u32) & v24);
	v51 = (v48.wrapping_add(v31).wrapping_add(63u32) & v24);
	v54 = (v51.wrapping_add(v31).wrapping_add(63u32) & v24);
	v57 = (v54.wrapping_add(v31).wrapping_add(63u32) & v24);
	v59 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v62 = (v57.wrapping_add(v59).wrapping_add(63u32) & v24);
	v65 = (v62.wrapping_add(v31).wrapping_add(63u32) & v24);
	v68 = (v65.wrapping_add(v59).wrapping_add(63u32) & v24);
	v69 = fla((fp as u64).wrapping_add(3072), 64);
	v70 = add64(splat64(a2 as u64), v69);
	stj_u64(v1, splat64(v27 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(a1 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v30 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v34 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v37 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v40 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v45 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v48 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v51 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v54 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v57 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v62 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v65 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v68 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

