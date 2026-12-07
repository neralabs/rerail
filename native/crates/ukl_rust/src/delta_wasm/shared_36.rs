//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68ef48b471706f77(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: R<4>, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v730: R<4>;
	let mut v731: u64;
	let mut v732: u64;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v735: u64;
	let mut v736: u64;
	let mut v737: R<4>;
	let mut v738: R<4>;
	let mut v739: u64;
	let mut v740: u64;
	let mut v741: R<4>;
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
	let mut v689: R<2>;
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
	let mut v698: u32;
	let mut v699: R<2>;
	let mut v696: R<2>;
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
	let mut v700: u64;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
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
	let mut v713: R<4>;
	let mut v717: R<2>;
	let mut v720: R<2>;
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
	let mut v722: u32;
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
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v245: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v395: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v257: R<4>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<4>;
	let mut v627: R<4>;
	let mut v628: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v369: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v452: R<2>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<4>;
	let mut v644: R<4>;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v650: R<4>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v651: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v603: u32;
	let mut v656: R<4>;
	let mut v659: R<2>;
	let mut v663: R<4>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v673: R<4>;
	let mut v484: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v679: R<4>;
	let mut v681: R<4>;
	let mut v683: R<4>;
	let mut v685: R<2>;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v533: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v546: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v556: R<2>;
	let mut v547: R<2>;
	let mut v587: R<2>;
	let mut v590: R<4>;
	let mut v592: R<4>;
	let mut v594: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v560: R<4>;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<4>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v558: R<2>;
	let mut v585: R<2>;
	'b4: {
		v7 = k;
		v730 = fla((fp as u64).wrapping_add(0), 4);
		v731 = (fp as u64).wrapping_add(0);
		v732 = a4.wrapping_sub(v731);
		v733 = add64(v730, splat64(v732 as u64));
		v734 = fla((fp as u64).wrapping_add(0), 4);
		v735 = (fp as u64).wrapping_add(0);
		v736 = a5.wrapping_sub(v735);
		v737 = add64(v734, splat64(v736 as u64));
		v738 = fla((fp as u64).wrapping_add(0), 4);
		v739 = (fp as u64).wrapping_add(0);
		v740 = a8.wrapping_sub(v739);
		v741 = add64(v738, splat64(v740 as u64));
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
												v162 = ia12066d9d5503a67(cx, fp.wrapping_add(19968), v157, a0, a1, splat(v117 as u32), v118, v161);
												v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = i2103ef2326a24224(cx, fp.wrapping_add(19968), v166, a0, a1, splat(v117 as u32), v118);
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
												iea4890c5f6941f90(cx, fp.wrapping_add(32768), v193, a0, a1, splat(v117 as u32), v118, v196);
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
														v220 = iee33231b0e736224(cx, fp.wrapping_add(19968), v216, v196, v125, v126);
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
															v240 = ia535c5f3056ad31d(cx, fp.wrapping_add(21504), v230, shr64(v237, (16u64 as u32) % 64), v238);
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
															v349 = ife7e62aed77031cb(cx, fp.wrapping_add(19968), v345, a0, a1, splat(v325 as u32));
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
															v358 = i2103ef2326a24224(cx, fp.wrapping_add(19968), v355, a0, a1, splat(v325 as u32), v134);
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
														v395 = lda_u64(add64(a1, splat64(16u64 as u64)), v392);
														v400 = lda_u8(add64(v395, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v373 as u32)), R([vdupq_n_u32(0); 2]))), v392);
														v402 = bsl_r(v393, splat(v373 as u32), v400);
														v403 = lda_u32(v45, v372);
														v404 = cge_r(v402, v403);
														v409 = orr_r(v404, ne64(and_r(shrv64(v134, and_r(lo::<2, 4>(cat_w(v402, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v410 = v409;
														v411 = bic_r(v372, v410);
														v412 = any(&v411);
														if v412 {
															v435 = ife7e62aed77031cb(cx, fp.wrapping_add(19968), v411, a0, a1, v402);
															v437 = bsl_r(v411, ceq_r(v435, R([vdupq_n_u32(0); 2])), v409);
															v440 = v437;
															break 'b83;
														} else {
															v440 = v409;
															break 'b83;
														}
													}
													'b94: {
														v441 = v440;
														v442 = and_r(v372, v441);
														v443 = bic_r(v372, v442);
														v444 = bic_r(v443, v374);
														v445 = any(&v444);
														if v445 {
															'b96: {
																v447 = v329;
																v448 = and_r(v444, v447);
																v449 = any(&v448);
																if v449 {
																	v471 = i2103ef2326a24224(cx, fp.wrapping_add(19968), v448, a0, a1, v402, v134);
																	v473 = bsl_r(v448, ceq_r(v471, R([vdupq_n_u32(0); 2])), v329);
																	v476 = v473;
																	break 'b96;
																} else {
																	v476 = v329;
																	break 'b96;
																}
															}
															v477 = v476;
															v478 = and_r(v444, v477);
															v479 = orr_r(v442, v478);
															v480 = bic_r(v444, v479);
															v481 = bic_r(v480, v374);
															v482 = any(&v481);
															if v482 {
																v484 = fla((fp as u64).wrapping_add(15616), 48);
																iea4890c5f6941f90(cx, fp.wrapping_add(32768), v481, a0, a1, v402, v134, v484);
																v487 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v489 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v491 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v493 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v495 = ld_u64(((fp as u64).wrapping_add(15616).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v497 = ld_u32(((fp as u64).wrapping_add(15616).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v499 = ld_u32(((fp as u64).wrapping_add(15616).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v500 = bsl_w(v481, v487, v375);
																v501 = bsl_w(v481, v489, v376);
																v502 = bsl_w(v481, v491, v377);
																v503 = bsl_w(v481, v493, v378);
																v504 = bsl_w(v481, v495, v379);
																v505 = bsl_r(v481, v497, v380);
																v506 = bsl_r(v481, v499, v381);
																v508 = ceq_r(v506, splat(0u32 as u32));
																v509 = and_r(v481, v508);
																v510 = bsl_r(v509, splat(if false { u32::MAX } else { 0 }), v382);
																v511 = orr_r(v374, v509);
																v512 = bic_r(v481, v479);
																v513 = bic_r(v512, v511);
																v514 = any(&v513);
																if v514 {
																	'b114: {
																		v517 = fla((fp as u64).wrapping_add(18688), 4);
																		v518 = ia12066d9d5503a67(cx, fp.wrapping_add(19968), v513, a0, a1, v402, v134, v517);
																		v519 = cne_r(v518, splat(0u32 as u32));
																		v520 = and_r(v519, splat(1));
																		v522 = ceq_r(v383, splat(4294967295u32 as u32));
																		v523 = bic_r(v513, v522);
																		v524 = any(&v523);
																		if v524 {
																			'b117: {
																				v528 = cne_r(a3, splat(1u32 as u32));
																				v529 = bic_r(v523, v528);
																				v530 = any(&v529);
																				if v530 {
																					'b122: {
																						v540 = and_r(v519, ceq_r(v384, R([vdupq_n_u32(0); 2])));
																						v541 = v540;
																						v542 = bic_r(v529, v541);
																						v543 = any(&v542);
																						if v543 {
																							'b123: {
																								v550 = ceq_r(v520, and_r(v384, splat(1)));
																								v551 = v550;
																								v552 = and_r(v542, v551);
																								v553 = any(&v552);
																								if v553 {
																									v560 = fla((fp as u64).wrapping_add(19968), 48);
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(15616), &v552, 48);
																									v562 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v563 = ia535c5f3056ad31d(cx, fp.wrapping_add(22016), v552, v562, splat64(65536u64 as u64));
																									v564 = fla((fp as u64).wrapping_add(19976), 48);
																									v565 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v566 = add64(v563, v565);
																									v568 = lt64(v566, v563);
																									v569 = bic_r(v552, v568);
																									v570 = bsl_w(v569, v566, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(13056), &v552, 48);
																									v572 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v573 = ia535c5f3056ad31d(cx, fp.wrapping_add(22016), v552, v572, splat64(65536u64 as u64));
																									v574 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v575 = add64(v573, v574);
																									v577 = lt64(v575, v573);
																									v578 = bic_r(v552, v577);
																									v581 = bsl_r(v552, lt64(v570, bsl_w(v578, v575, splat64(18446744073709551615u64 as u64))), v550);
																									v584 = v581;
																									break 'b123;
																								} else {
																									v584 = v550;
																									break 'b123;
																								}
																							}
																							v585 = bsl_r(v542, v584, v540);
																							v556 = v585;
																							break 'b122;
																						} else {
																							v556 = v540;
																							break 'b122;
																						}
																					}
																					v558 = bsl_r(v529, and_r(v556, splat(1)), splat((0i64 as i32) as u32));
																					v546 = v558;
																					break 'b117;
																				} else {
																					v546 = splat((0i64 as i32) as u32);
																					break 'b117;
																				}
																			}
																			v547 = bsl_r(v523, v546, splat((1i64 as i32) as u32));
																			v533 = v547;
																			break 'b114;
																		} else {
																			v533 = splat((1i64 as i32) as u32);
																			break 'b114;
																		}
																	}
																	v535 = cne_r(v533, R([vdupq_n_u32(0); 2]));
																	v536 = and_r(v513, v535);
																	v537 = any(&v536);
																	if v537 {
																		v587 = bsl_r(v536, v402, v383);
																		stj_u64(v536, v500, |j| (((fp as u64).wrapping_add(13056)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v536, v501, |j| (((fp as u64).wrapping_add(13064)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v590 = bsl_w(v536, v501, v385);
																		stj_u64(v536, v502, |j| (((fp as u64).wrapping_add(13072)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v592 = bsl_w(v536, v502, v386);
																		stj_u64(v536, v503, |j| (((fp as u64).wrapping_add(13080)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v594 = bsl_w(v536, v503, v387);
																		stj_u64(v536, v504, |j| (((fp as u64).wrapping_add(13088)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v596 = bsl_w(v536, v504, v388);
																		stj_u32(v536, v505, |j| (((fp as u64).wrapping_add(13096)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v598 = bsl_r(v536, v505, v389);
																		stj_u32(v536, v506, |j| (((fp as u64).wrapping_add(13100)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v600 = bsl_r(v536, v519, v384);
																		(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v511, v500, v501, v502, v503, v504, v505, v506, v510, v587, v600, v590, v592, v594, v596, v598);
																		break 'b94;
																	} else {
																		(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v511, v500, v501, v502, v503, v504, v505, v506, v510, v383, v384, v385, v386, v387, v388, v389);
																		break 'b94;
																	}
																} else {
																	(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v511, v500, v501, v502, v503, v504, v505, v506, v510, v383, v384, v385, v386, v387, v388, v389);
																	break 'b94;
																}
															} else {
																(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389);
																break 'b94;
															}
														} else {
															(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389);
															break 'b94;
														}
													}
													v468 = bic_r(v372, v452);
													v469 = any(&v468);
													if v469 {
														v603 = v373.wrapping_add(1u32);
														if v469 {
															if ((v603 < 64u32)) {
																(v372, v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389) = (v468, v603, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467);
																continue 'l71;
															} else {
																(v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429) = (v452, v461, v460, v462, v463, v467, v465, v464, v466, v453, v454, v455, v456, v457, v458, v459);
																break 'b72;
															}
														} else {
															(v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429) = (v452, v461, v460, v462, v463, v467, v465, v464, v466, v453, v454, v455, v456, v457, v458, v459);
															break 'b72;
														}
													} else {
														(v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429) = (v452, v461, v460, v462, v463, v467, v465, v464, v466, v453, v454, v455, v456, v457, v458, v459);
														break 'b72;
													}
												}
											} else {
												(v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v307, v319, v313, v310, v316, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v430 = bic_r(v277, v414);
										v431 = any(&v430);
										if v431 {
											v612 = ceq_r(v415, splat(4294967295u32 as u32));
											v613 = and_r(v430, v612);
											v614 = bsl_r(v613, splat(if false { u32::MAX } else { 0 }), v416);
											v615 = orr_r(v414, v613);
											v616 = bic_r(v430, v275);
											v617 = bic_r(v616, v615);
											v618 = any(&v617);
											if v618 {
												'b95: {
													v622 = ceq_r(v417, R([vdupq_n_u32(0); 2]));
													v623 = and_r(v617, v622);
													v625 = bsl_r(v623, add_r(v100, splat(1u32 as u32)), v100);
													v626 = iee33231b0e736224(cx, fp.wrapping_add(19968), v617, v303, v136, v137);
													v627 = bsl_w(v617, v626, v136);
													v628 = ge64(splat64(4294967295u64 as u64), v137);
													v631 = and_r(v628, ge64(splat64(4294967295u64 as u64), v418));
													v632 = and_r(v617, v631);
													v634 = shr64(mul64(v137, v418), (16u64 as u32) % 64);
													v635 = bic_r(v617, v275);
													v636 = bic_r(v635, v632);
													v637 = any(&v636);
													if v637 {
														v641 = ge64(v137, v418);
														v642 = bic_r(v636, v641);
														v643 = bsl_w(v642, v418, v137);
														v644 = bsl_w(v642, v137, v418);
														v646 = ia535c5f3056ad31d(cx, fp.wrapping_add(21504), v636, shr64(v643, (16u64 as u32) % 64), v644);
														v647 = bsl_w(v636, v646, v634);
														v650 = v647;
														break 'b95;
													} else {
														v650 = v634;
														break 'b95;
													}
												}
												'b105: {
													v651 = bsl_w(v617, v650, v137);
													if a7 {
														v656 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v415), R([vdupq_n_u32(0); 2])));
														sta_u8(v656, v617, and_r(v419, splat(0xff)));
														v659 = add_r(v44, splat(152u32 as u32));
														v663 = add64(a6, cat_w(add_r(v659, mul_r(splat(4u32 as u32), v415)), R([vdupq_n_u32(0); 2])));
														v665 = lt64(splat64(4294967295u64 as u64), v420);
														v666 = bic_r(v617, v665);
														sta_u32(v663, v617, bsl_r(v666, (lo::<2, 4>(v420)), splat(4294967295u32 as u32)));
														v673 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 2])));
														sta_u8(v673, v617, and_r(v415, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v679 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v415, R([vdupq_n_u32(0); 2]))), splat(63)));
												v681 = bsl_w(v617, orr_r(v102, v679), v102);
												v683 = bsl_w(v617, orr_r(v134, v679), v134);
												v685 = bsl_r(v617, add_r(v101, splat(1u32 as u32)), v101);
												(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v615, v683, v421, v422, v614, v627, v651, v418, v420, v419, v423, v424, v425, v426, v427, v428, v429, v625, v685, v681);
												break 'b40;
											} else {
												(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v615, v134, v421, v422, v614, v136, v137, v418, v420, v419, v423, v424, v425, v426, v427, v428, v429, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300) = (v414, v134, v421, v422, v416, v136, v137, v418, v420, v419, v423, v424, v425, v426, v427, v428, v429, v100, v101, v102);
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
							(v698, v699) = (0u32, v101);
							'l34: loop {
								'b47: {
									v700 = (v698 as u64);
									v704 = eq64(and_r(shr64(v102, (v700 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v705 = and_r(v105, v704);
									v706 = any(&v705);
									if v706 {
										v713 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v699), R([vdupq_n_u32(0); 2])));
										sta_u8(v713, v705, splat(((v698 as u8)) as u32));
										v717 = bsl_r(v705, add_r(v699, splat(1u32 as u32)), v699);
										v720 = v717;
										break 'b47;
									} else {
										v720 = v699;
										break 'b47;
									}
								}
								if v106 {
									v722 = v698.wrapping_add(1u32);
									if v106 {
										if ((v722 < 64u32)) {
											(v698, v699) = (v722, v720);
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
				{ let v: R<4> = v88; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v736 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v736 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v740 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v740 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v696 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v689 = v696;
				break 'b23;
			} else {
				v689 = v87;
				break 'b23;
			}
		}
		return v689;
	}
}

/// `merge_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68ef76637f276a4b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v8: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v123: R<2>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v209: bool;
	let mut v206: u32;
	let mut v207: bool;
	let mut v212: R<4>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v231: R<4>;
	let mut v232: u64;
	let mut v233: u64;
	v8 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(81920);
	ifda0216f638d56dc(cx, fp.wrapping_add(65024), v8, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v8) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(65024), v8, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(65024), v8, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			'b16: {
				v126 = fla((fp as u64).wrapping_add(20992), 216);
				v127 = (fp as u64).wrapping_add(20992);
				v128 = (fp as u64).wrapping_add(84992);
				ibee455cb5e74e79b(cx, fp.wrapping_add(65024), v8, v56, v71, v74, false, v127.wrapping_sub(v128));
				v132 = ld_u64(((fp as u64).wrapping_add(20992).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = v71.wrapping_add(4u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = if4efe24dd03617c6(cx, fp.wrapping_add(65024), v8, v56, v136);
				v138 = (fp as u64).wrapping_add(34816);
				v139 = (fp as u64).wrapping_add(68096);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(65024), v8, v137, v134, v138.wrapping_sub(v139));
				v142 = (((v135 as u64)) as *const u32).read_unaligned();
				v143 = if4efe24dd03617c6(cx, fp.wrapping_add(65024), v8, v56, v142);
				v144 = fla((fp as u64).wrapping_add(34816), 64);
				iaabf41445b900c3a(cx, fp.wrapping_add(65024), v8, v144, a30, a31, a27);
				v146 = cne_r(a30, splat(0u32 as u32));
				v147 = v146;
				v148 = bic_r(v8, v147);
				v149 = any(&v148);
				if v149 {
					v151 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v148, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					v154 = (((fp as u64).wrapping_add(65024).wrapping_add(first(&v148) as u64 * 64)) as *const u64).read_unaligned();
					v156 = (((v154.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v158 = bsl_r(v148, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), v146);
					v161 = v158;
					break 'b16;
				} else {
					v161 = v146;
					break 'b16;
				}
			}
			v162 = v161;
			v163 = and_r(v8, v162);
			v164 = bic_r(v8, v163);
			v165 = any(&v164);
			if v165 {
				v168 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v169 = if4efe24dd03617c6(cx, fp.wrapping_add(65024), v164, v56, v168);
				v171 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v172 = v143.wrapping_add(432u64);
				v173 = (((fp as u64).wrapping_add(20992).wrapping_add(192u64).wrapping_add(first(&v164) as u64 * 216)) as *const u64).read_unaligned();
				v174 = ie4c1c02f1366153b(cx, fp.wrapping_add(65024), v164, v173, v169, v171, v172);
				if ((!v174)) {
					v178 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
					v180 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v164); if b != 0 { let a = l64(add64(v180, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v165 {
						'b25: {
							v186 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = if4efe24dd03617c6(cx, fp.wrapping_add(65024), v164, v56, v186);
							v188 = fla((fp as u64).wrapping_add(65024), 64);
							cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
							v190 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
							v192 = lda_u32_o(add64(v190, splat64(4u64 as u64)), v164);
							v193 = (fp as u64).wrapping_add(39168);
							v194 = (fp as u64).wrapping_add(78848);
							ic5e057b97ffab36b(cx, fp.wrapping_add(65024), v164, splat64(v187 as u64), v126, v192, v193.wrapping_sub(v194));
							v197 = fla((fp as u64).wrapping_add(39168), 104);
							ic0b98d3877f7c5ae(cx, fp.wrapping_add(65024), v164, v126, v144, v143, v197, 2u32, v82);
							v199 = v82.wrapping_add(360u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = (v200 != 0u32);
							if v201 {
								v209 = v201;
								break 'b25;
							} else {
								v206 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v207 = (v206 != 0u32);
								v209 = v207;
								break 'b25;
							}
						}
						'b28: {
							if ((!v209)) {
								v212 = fla((fp as u64).wrapping_add(45824), 288);
								v213 = (fp as u64).wrapping_add(45824);
								v214 = (fp as u64).wrapping_add(90112);
								ie3a98a2bd22c32d0(cx, fp.wrapping_add(65024), v164, v126, splat64(v143 as u64), v213.wrapping_sub(v214));
								i80686fe821ec18e8(cx, fp.wrapping_add(65024), v164, v126, v143, v212, v82);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v220 = (((v199 as u64)) as *const u32).read_unaligned();
							v221 = (v220 != 0u32);
							if v221 {
								v228 = v221;
								break 'b31;
							} else {
								v225 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								v228 = v226;
								break 'b31;
							}
						}
						if ((!v228)) {
							v231 = fla((fp as u64).wrapping_add(55040), 288);
							v232 = (fp as u64).wrapping_add(55040);
							v233 = (fp as u64).wrapping_add(90112);
							ie3a98a2bd22c32d0(cx, fp.wrapping_add(65024), v164, v126, splat64(v143 as u64), v232.wrapping_sub(v233));
							i984140fa0426ca7d(cx, fp.wrapping_add(65024), v164, v126, v143, v231, v82);
							return ;
						} else {
							return ;
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i691249832d837907(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

