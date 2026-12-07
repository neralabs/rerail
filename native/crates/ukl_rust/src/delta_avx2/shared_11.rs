//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i213651417cf2bc52(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: R<2>, a7: bool, a8: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v730: R<2>;
	let mut v731: u64;
	let mut v732: u64;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v736: u64;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: u64;
	let mut v740: u64;
	let mut v741: R<2>;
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
	let mut v689: R<1>;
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
	let mut v698: u32;
	let mut v699: R<1>;
	let mut v696: R<1>;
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
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v700: u64;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v324: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v301: R<1>;
	let mut v713: R<2>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v271: u32;
	let mut v327: bool;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v329: R<1>;
	let mut v722: u32;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v340: u64;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v245: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v395: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v369: u32;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v651: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v603: u32;
	let mut v656: R<2>;
	let mut v659: R<1>;
	let mut v663: R<2>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v673: R<2>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v685: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v533: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v546: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v556: R<1>;
	let mut v547: R<1>;
	let mut v587: R<1>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v558: R<1>;
	let mut v585: R<1>;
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
												v161 = fla((fp as u64).wrapping_add(13056), 4);
												v162 = i588068fe6a19cbaf(cx, fp.wrapping_add(19968), v157, a0, a1, splat(v117 as u32), v118, v161);
												v163 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13056)) as *const u32).add(8 * r)) }]);
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = ibaa1d98847d24438(cx, fp.wrapping_add(19968), v166, a0, a1, splat(v117 as u32), v118);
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
												v196 = fla((fp as u64).wrapping_add(13312), 48);
												i36ad83e9dd5e42e8(cx, fp.wrapping_add(32768), v193, a0, a1, splat(v117 as u32), v118, v196);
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
														v220 = id195966df0d9b9bc(cx, fp.wrapping_add(19968), v216, v196, v125, v126);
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
															v240 = if5da3d5a5da37f56(cx, fp.wrapping_add(21504), v230, shr64(v237, (16u64 as u32) % 64), v238);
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
															v250 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u8(v250, v216, and_r(v208, splat(0xff)));
															v253 = add_r(v44, splat(152u32 as u32));
															v257 = add64(a6, cat_w(add_r(v253, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 1])));
															v259 = lt64(splat64(4294967295u64 as u64), v207);
															v260 = bic_r(v216, v259);
															sta_u32(v257, v216, bsl_r(v260, (lo::<1, 2>(v207)), splat(4294967295u32 as u32)));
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
												v335 = and_r(v332, ceq_r(v326, R([vdupq_n_u32(0); 1])));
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
															v349 = ic6a7a7b23b08d86b(cx, fp.wrapping_add(19968), v345, a0, a1, splat(v325 as u32));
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
															v358 = ibaa1d98847d24438(cx, fp.wrapping_add(19968), v355, a0, a1, splat(v325 as u32), v134);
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
														v400 = lda_u8(add64(v395, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v373 as u32)), R([vdupq_n_u32(0); 1]))), v392);
														v402 = bsl_r(v393, splat(v373 as u32), v400);
														v403 = lda_u32(v45, v372);
														v404 = cge_r(v402, v403);
														v409 = orr_r(v404, ne64(and_r(shrv64(v134, and_r(lo::<1, 2>(cat_w(v402, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v410 = v409;
														v411 = bic_r(v372, v410);
														v412 = any(&v411);
														if v412 {
															v435 = ic6a7a7b23b08d86b(cx, fp.wrapping_add(19968), v411, a0, a1, v402);
															v437 = bsl_r(v411, ceq_r(v435, R([vdupq_n_u32(0); 1])), v409);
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
																	v471 = ibaa1d98847d24438(cx, fp.wrapping_add(19968), v448, a0, a1, v402, v134);
																	v473 = bsl_r(v448, ceq_r(v471, R([vdupq_n_u32(0); 1])), v329);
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
																i36ad83e9dd5e42e8(cx, fp.wrapping_add(32768), v481, a0, a1, v402, v134, v484);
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
																		v518 = i588068fe6a19cbaf(cx, fp.wrapping_add(19968), v513, a0, a1, v402, v134, v517);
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
																						v540 = and_r(v519, ceq_r(v384, R([vdupq_n_u32(0); 1])));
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
																									v563 = if5da3d5a5da37f56(cx, fp.wrapping_add(22016), v552, v562, splat64(65536u64 as u64));
																									v564 = fla((fp as u64).wrapping_add(19976), 48);
																									v565 = ld_u64(((fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v566 = add64(v563, v565);
																									v568 = lt64(v566, v563);
																									v569 = bic_r(v552, v568);
																									v570 = bsl_w(v569, v566, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(13056), &v552, 48);
																									v572 = ld_u64(((fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v573 = if5da3d5a5da37f56(cx, fp.wrapping_add(22016), v552, v572, splat64(65536u64 as u64));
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
																	v535 = cne_r(v533, R([vdupq_n_u32(0); 1]));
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
													v622 = ceq_r(v417, R([vdupq_n_u32(0); 1]));
													v623 = and_r(v617, v622);
													v625 = bsl_r(v623, add_r(v100, splat(1u32 as u32)), v100);
													v626 = id195966df0d9b9bc(cx, fp.wrapping_add(19968), v617, v303, v136, v137);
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
														v646 = if5da3d5a5da37f56(cx, fp.wrapping_add(21504), v636, shr64(v643, (16u64 as u32) % 64), v644);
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
														v656 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v415), R([vdupq_n_u32(0); 1])));
														sta_u8(v656, v617, and_r(v419, splat(0xff)));
														v659 = add_r(v44, splat(152u32 as u32));
														v663 = add64(a6, cat_w(add_r(v659, mul_r(splat(4u32 as u32), v415)), R([vdupq_n_u32(0); 1])));
														v665 = lt64(splat64(4294967295u64 as u64), v420);
														v666 = bic_r(v617, v665);
														sta_u32(v663, v617, bsl_r(v666, (lo::<1, 2>(v420)), splat(4294967295u32 as u32)));
														v673 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 1])));
														sta_u8(v673, v617, and_r(v415, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v679 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v415, R([vdupq_n_u32(0); 1]))), splat(63)));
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
										v713 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v699), R([vdupq_n_u32(0); 1])));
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
				{ let v: R<2> = v88; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v105, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v105, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v732 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v736 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v105, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v736 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v740 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v105, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v740 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i215034cb12c523b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21731486b9965433(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i217fcda369c8f66c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = id360ee0b8b092c13(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i55597ab92e11996d(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i1426f4aa33195dc7(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i228d036e901101c1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v196: i64;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v193: R<1>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 1]);
	v28 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v30 = add64(a1, cat_w(v28, R([vdupq_n_u32(0); 1])));
	sta_u32(v30, v5, splat(0u32 as u32));
	v34 = add64(a1, cat_w(add_r(v28, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
	sta_u32(v34, v5, splat(0u32 as u32));
	v38 = add64(a1, cat_w(add_r(v28, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
	sta_u32(v38, v5, splat(0u32 as u32));
	v42 = add64(a1, cat_w(add_r(v28, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
	sta_u32(v42, v5, splat(0u32 as u32));
	v44 = i83bfcdc4331ea1ca(cx, fp.wrapping_add(12288), v5, a0, a2);
	v46 = ceq_r(v44, splat(4294967295u32 as u32));
	v47 = and_r(v5, v46);
	v48 = bic_r(v5, v47);
	v49 = any(&v48);
	if v49 {
		v51 = add64(a0, splat64(176u64 as u64));
		v52 = lda_u32(v51, v48);
		v53 = id8d8d095ff8afe34(cx, fp.wrapping_add(12288), v48, a0, v52, a2, splat(0u32 as u32));
		v54 = lda_u32(v51, v48);
		v55 = id8d8d095ff8afe34(cx, fp.wrapping_add(12288), v48, a0, v54, a2, splat(1u32 as u32));
		v56 = iaa49e231165bc8f0(cx, fp.wrapping_add(12288), v48, a0, a1, v53, v55);
		v57 = i650a58af331f822b(cx, fp.wrapping_add(12288), v48, a0, v53, v55, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v48, v57, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v70 = any(&v60);
				if v70 {
					v79 = cne_r(v61, splat(4294967295u32 as u32));
					v80 = and_r(v60, v79);
					v81 = any(&v80);
					if v81 {
						'b15: {
							v84 = add64(a0, splat64(180u64 as u64));
							v85 = lda_u32(v84, v80);
							v86 = id8d8d095ff8afe34(cx, fp.wrapping_add(19968), v80, a0, v85, v61, splat(2u32 as u32));
							v87 = bsl_w(v80, v86, v62);
							v88 = lda_u32(v84, v80);
							v89 = id8d8d095ff8afe34(cx, fp.wrapping_add(19968), v80, a0, v88, v61, splat(3u32 as u32));
							v90 = bsl_w(v80, v89, v63);
							v91 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v64);
							v92 = i2cd96c94feb38a4a(cx, fp.wrapping_add(12288), v80, a0, v53, v55, v87, v90);
							v94 = bsl_r(v80, add_r(v65, splat(1u32 as u32)), v65);
							v95 = cgt_r(v92, splat(16u32 as u32));
							v98 = and_r(v95, ceq_r(v66, splat(0u32 as u32)));
							v99 = and_r(v80, v98);
							v100 = bsl_r(v99, splat(2u32 as u32), v66);
							v101 = lda_u32(v84, v80);
							v102 = id8d8d095ff8afe34(cx, fp.wrapping_add(12288), v80, a0, v101, v61, splat(4u32 as u32));
							v104 = lda_u32(add64(a1, splat64(440u64 as u64)), v80);
							v107 = eq64(v102, cat_w(v104, R([vdupq_n_u32(0); 1])));
							v108 = and_r(v80, v107);
							v109 = any(&v108);
							if v109 {
								'b18: {
									v112 = lda_u32(v84, v108);
									v113 = id8d8d095ff8afe34(cx, fp.wrapping_add(12288), v108, a0, v112, v61, splat(5u32 as u32));
									v115 = ceq_r(v92, splat(0u32 as u32));
									v116 = bic_r(v108, v115);
									v119 = id92477af89e224fe(cx, fp.wrapping_add(12288), v108, a1, v113, bsl_r(v116, sub_r(v92, splat(1u32 as u32)), splat(0u32 as u32)));
									v121 = cne_r(v119, splat(4294967295u32 as u32));
									v122 = and_r(v108, v121);
									v123 = bic_r(v108, v121);
									v124 = any(&v122);
									if v124 {
										v134 = i5745e7e6502abd86(cx, fp.wrapping_add(12288), v122, a1, v119);
										v136 = cgt_r(v134, v92);
										v137 = bic_r(v122, v136);
										v140 = bsl_r(v122, add_r(v67, bsl_r(v137, v92, v134)), v67);
										v143 = v140;
										break 'b18;
									} else {
										v143 = v67;
										break 'b18;
									}
								}
								v145 = ceq_r(v100, splat(0u32 as u32));
								v146 = and_r(v123, v145);
								v147 = bsl_r(v146, splat(10u32 as u32), v100);
								(v127, v128, v129) = (v108, v143, v147);
								break 'b15;
							} else {
								(v127, v128, v129) = (v16, v67, v100);
								break 'b15;
							}
						}
						'b24: {
							v130 = bic_r(v80, v127);
							v131 = bic_r(v130, v47);
							v132 = any(&v131);
							if v132 {
								v150 = bsl_r(v131, add_r(v128, v92), v128);
								v151 = lda_u32(v84, v131);
								v152 = id8d8d095ff8afe34(cx, fp.wrapping_add(12288), v131, a0, v151, v61, splat(4u32 as u32));
								v154 = lda_u32(add64(a1, splat64(436u64 as u64)), v131);
								v157 = eq64(v152, cat_w(v154, R([vdupq_n_u32(0); 1])));
								v158 = and_r(v131, v157);
								v159 = orr_r(v127, v158);
								v160 = bic_r(v131, v159);
								v161 = bic_r(v160, v47);
								v162 = any(&v161);
								if v162 {
									v173 = bsl_r(v161, add_r(v68, splat(1u32 as u32)), v68);
									v174 = lda_u32(v84, v161);
									v175 = id8d8d095ff8afe34(cx, fp.wrapping_add(12288), v161, a0, v174, v61, splat(5u32 as u32));
									v176 = i367b1137230b68c8(cx, fp.wrapping_add(12288), v161, a1, v175, v92);
									v178 = ceq_r(v176, splat(4294967295u32 as u32));
									v179 = and_r(v161, v178);
									v180 = bic_r(v161, v178);
									v182 = bsl_r(v179, add_r(v69, splat(1u32 as u32)), v69);
									v183 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
									v185 = and_r(v183, cne_r(v176, splat(6u32 as u32)));
									v188 = and_r(v185, ceq_r(v129, splat(0u32 as u32)));
									v189 = and_r(v180, v188);
									v190 = bsl_r(v189, splat(3u32 as u32), v129);
									(v165, v166, v167, v168) = (v190, v150, v173, v182);
									break 'b24;
								} else {
									(v165, v166, v167, v168) = (v129, v150, v68, v69);
									break 'b24;
								}
							} else {
								(v165, v166, v167, v168) = (v129, v128, v68, v69);
								break 'b24;
							}
						}
						v169 = bic_r(v80, v47);
						v170 = any(&v169);
						if v170 {
							v193 = i650a58af331f822b(cx, fp.wrapping_add(12288), v169, a0, v53, v55, v91, v87, v90);
							(v60, v61, v62, v63, v64, v65, v66, v67, v68, v69) = (v169, v193, v87, v90, v91, v94, v165, v166, v167, v168);
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76) = (v94, v165, v166, v167, v168);
							break 'b8;
						}
					} else {
						(v72, v73, v74, v75, v76) = (v65, v66, v67, v68, v69);
						break 'b8;
					}
				} else {
					(v72, v73, v74, v75, v76) = (v65, v66, v67, v68, v69);
					break 'b8;
				}
			}
			if v49 {
				'b21: {
					v196 = ((-1i64 as i32) as i64);
					v197 = i2cd96c94feb38a4a(cx, fp.wrapping_add(12288), v48, a0, v53, v55, splat64(v196 as u64), splat64(v196 as u64));
					v199 = cgt_r(v72, splat(64u32 as u32));
					v200 = and_r(v48, v199);
					v201 = bic_r(v48, v199);
					v202 = bsl_r(v200, splat(1u32 as u32), v73);
					v203 = cgt_r(v197, splat(16u32 as u32));
					v206 = and_r(v203, ceq_r(v202, splat(0u32 as u32)));
					v207 = and_r(v201, v206);
					v208 = bsl_r(v207, splat(2u32 as u32), v202);
					v210 = cne_r(v208, splat(0u32 as u32));
					v211 = and_r(v48, v210);
					v212 = any(&v211);
					if v212 {
						sta_u32(v42, v211, v208);
						v216 = orr_r(v47, v211);
						v219 = v216;
						break 'b21;
					} else {
						v219 = v47;
						break 'b21;
					}
				}
				v220 = bic_r(v48, v219);
				v221 = any(&v220);
				if v221 {
					v223 = v56;
					v224 = bic_r(v220, v223);
					v226 = add_r(v72, bsl_r(v224, splat(1u32 as u32), splat(0u32 as u32)));
					v229 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v226, splat(1u32 as u32))));
					sta_u32(v30, v220, add_r(v229, mul_r(splat(4u32 as u32), add_r(v74, v197))));
					sta_u32(v34, v220, bsl_r(v224, add_r(splat(2u32 as u32), v75), splat(1u32 as u32)));
					sta_u32(v38, v220, orr_r(v226, R([{ let r = 0usize; vshlq_u32(v76.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])));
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

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22b75a7fc4f533b4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	id95e2ea900d63525(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2309f3ad0dc59115(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v26 = fla((fp as u64).wrapping_add(0), 4);
		v27 = (fp as u64).wrapping_add(0);
		v29 = add64(v26, splat64(a4.wrapping_sub(v27) as u64));
		v11 = id5d84390b1da9e72(cx, fp.wrapping_add(7168), v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = id5d84390b1da9e72(cx, fp.wrapping_add(7168), v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23291bf70dc66d1a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233eb36c8fa5bf2a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v141: u32;
	let mut v167: R<1>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v41 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<1, 2>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 1])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R([{ let r = 0usize; vshlq_u32(v52.0[r], vdupq_n_s32(-2)) }]);
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v62, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v67 = shlv64(v65, and_r(lo::<1, 2>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 1]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<1, 2>(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, R([{ let r = 0usize; vshlq_u32(v52.0[r], vdupq_n_s32(-2)) }])), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
					(v91, v92, v93, v94) = (v79, 0u32, v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(splat(v92 as u32), v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v108 = v92.wrapping_mul(776u32);
										v109 = add_r(v45, splat(v108 as u32));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = ib848aff8ca9a41ef(cx, fp.wrapping_add(4608), v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v141 = v92.wrapping_add(1u32);
										(v91, v92, v93, v94) = (v125, v141, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v144 = add_r(v52, splat(1u32 as u32));
								{ let i = words1(v46); stj_u32(v99, v144, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v146 = add_r(v26, splat(4u32 as u32));
								v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
								v149 = R([{ let r = 0usize; vshlq_u32(v144.0[r], vdupq_n_s32(-2)) }]);
								v153 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v149, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v66), splat(63)));
								v155 = cat_w(and_r(v144, splat(3)), R([vdupq_n_u32(0); 1]));
								{ let i = words1(v146); stj_u32(v99, (lo::<1, 2>(add64(v153, mul64(v155, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, v149), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v167 = add_r(v52, splat(1u32 as u32));
							(v51, v52, v53, v54) = (v99, v167, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v170 = add_r(v26, splat(0u32 as u32));
				v172 = add64(splat64(a0 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
				v173 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v170), 1);
				{ let i = words1(v170); stj_u32(v59, add_r(v173, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v176 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v179 = v176;
				break 'b12;
			} else {
				v179 = v58;
				break 'b12;
			}
		}
		return v179;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233f28a619269064(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = i1426f4aa33195dc7(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = if828d34f1a218f25(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i238ea9be3fafadc3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: u32;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			(v20, v21, v22) = (v0, 0u32, splat(0u32 as u32));
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
					v30 = clt_r(splat(v21 as u32), v28);
					v31 = and_r(v20, v30);
					v32 = any(&v31);
					if v32 {
						v41 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32)), R([vdupq_n_u32(0); 1]))), v31);
						v42 = ceq_r(v41, splat(2u32 as u32));
						v44 = orr_r(v42, ceq_r(v41, splat(4u32 as u32)));
						v47 = orr_r(v44, ceq_r(v41, splat(5u32 as u32)));
						v48 = and_r(v31, v47);
						v51 = bsl_r(v48, orr_r(v22, splat(1u32.wrapping_shl(v21 as u32) as u32)), v22);
						if v32 {
							v54 = v21.wrapping_add(1u32);
							(v20, v21, v22) = (v31, v54, v51);
							continue 'l3;
						} else {
							v18 = v51;
							break 'b4;
						}
					} else {
						v18 = v22;
						break 'b4;
					}
				} else {
					v18 = v22;
					break 'b4;
				}
			}
		} else {
			v16 = i0c4817e3c6c33556(cx, fp.wrapping_add(0), v0, v9, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2390cb4d3563c00b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32_o(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i1e9cef0f8b145824(cx, fp.wrapping_add(10240), v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i12d138cd452d45f5(cx, fp.wrapping_add(10240), v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23baac4bf607e4f4(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(55808);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(38912), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = (fp as u64).wrapping_add(19968);
				v105 = (fp as u64).wrapping_add(58880);
				i141ad6184d17b940(cx, fp.wrapping_add(38912), v100, v50, v65, v68, true, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v65.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				v114 = (fp as u64).wrapping_add(35840);
				v115 = (fp as u64).wrapping_add(41984);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(38912), v100, v112, v109, v114.wrapping_sub(v115));
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v122 = (((v110 as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v50, v122);
				v124 = icdfadd92358153df(cx, fp.wrapping_add(38912), v100, v103, v109, v91);
				sta_u32_o(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 1]))), v100, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23bc78215341d52d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]);
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i11b68601c6a9a2e6(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i11b68601c6a9a2e6(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = i11b68601c6a9a2e6(cx, fp.wrapping_add(3072), v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24142b5009ba775c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v46: u32;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: i64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v96: u8;
	let mut v97: u32;
	let mut v99: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v127: R<2>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v111: u32;
	let mut v148: u32;
	let mut v144: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v163: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = i3da52405010071fc(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b7: {
					v34 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v38 = (((base_on(&v29, (v24.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v43 = (((base_on(&v29, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v46 = (((base_on(&v29, (v24.wrapping_add(((v34 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((v46 & 16u32)) != 0u32);
					if v48 {
						v58 = (((base_on(&v29, (a0.wrapping_add(304u64) as u64)) as u64)) as *const u32).read_unaligned();
						v60 = bsl_r(v29, splat(if ((v38 == v58)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
						v63 = v60;
						break 'b7;
					} else {
						v63 = splat(if v48 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v65 = and_r(v63, splat(if ((v43 != 0u64)) { u32::MAX } else { 0 }));
				(v67, v68, v69) = (v29, 0u32, v65);
				'l8: loop {
					'b13: {
						v70 = any(&v67);
						if v70 {
							'b14: {
								v81 = (v68 < v38);
								if v81 {
									v84 = bsl_r(v67, v69, splat(if v81 { u32::MAX } else { 0 }));
									v87 = v84;
									break 'b14;
								} else {
									v87 = splat(if v81 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v67, v88);
							v90 = any(&v89);
							if v90 {
								v96 = (((v24.wrapping_add(((v34.wrapping_add(8u32).wrapping_add(v68) as u64))) as u64)) as *const u8).read_unaligned();
								v97 = (v96 as u32);
								v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v106 = bsl_r(v89, splat(if ((v97 == ((((v99.wrapping_shr(((4u32.wrapping_mul(v68) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v69);
								v107 = bic_r(v89, v31);
								v108 = any(&v107);
								if v108 {
									v111 = v68.wrapping_add(1u32);
									(v67, v68, v69) = (v107, v111, v106);
									continue 'l8;
								} else {
									v72 = v106;
									break 'b13;
								}
							} else {
								v72 = v69;
								break 'b13;
							}
						} else {
							v72 = v69;
							break 'b13;
						}
					}
					'b21: {
						v73 = bic_r(v29, v31);
						v75 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
						v76 = and_r(v73, v75);
						v77 = bic_r(v73, v76);
						v78 = bic_r(v77, v31);
						v79 = any(&v78);
						if v79 {
							'b26: {
								v114 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4096), v78, a0, 0u32);
								v115 = a0.wrapping_add(304u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4096), v78, a0, v139);
													v142 = i86097075667e1903(cx, fp.wrapping_add(4096), v78, 0u64, 0u32, v138, ((v140 as u64)));
													if v79 {
														v154 = v139.wrapping_add(1u32);
														if v79 {
															v157 = (((v115 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l34;
															} else {
																v144 = v142;
																break 'b31;
															}
														} else {
															v144 = v142;
															break 'b31;
														}
													} else {
														v144 = v142;
														break 'b31;
													}
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b31;
											}
										} else {
											v144 = splat64(2611923443488327891u64 as u64);
											break 'b31;
										}
									}
									v145 = i86097075667e1903(cx, fp.wrapping_add(4096), v78, 0u64, 0u32, v144, 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = i020a3a000bdafbcf(cx, fp.wrapping_add(4096), v78, 0u64, 0u32, v127);
							v131 = i1da2454da8c064bf(cx, fp.wrapping_add(4096), v78, v23, v128, v130);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v78, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v32);
							v136 = orr_r(v31, v134);
							(v120, v121) = (v136, v135);
							break 'b21;
						} else {
							(v120, v121) = (v31, v32);
							break 'b21;
						}
					}
					v122 = bic_r(v29, v120);
					v123 = any(&v122);
					if v123 {
						v163 = v30.wrapping_add(1u32);
						if v123 {
							if ((v163 < v26)) {
								(v29, v30, v31, v32) = (v122, v163, v120, v121);
								continue 'l3;
							} else {
								(v50, v51) = (v120, v121);
								break 'b4;
							}
						} else {
							(v50, v51) = (v120, v121);
							break 'b4;
						}
					} else {
						(v50, v51) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v50, v51) = (v12, splat(if v22 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v52 = bic_r(v8, v50);
	return bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
}

/// `ix_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i246f24e940490e2d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(20u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 1]))), v2);
	v21 = lo::<1, 2>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

