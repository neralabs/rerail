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
pub(super) unsafe fn i03c0f2717fa70cfb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: R<2>, a7: bool, a8: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v742: R<2>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: u64;
	let mut v748: u64;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: R<2>;
	let mut v21: R<1>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v65: R<1>;
	let mut v71: bool;
	let mut v104: bool;
	let mut v73: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v129: bool;
	let mut v695: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v151: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v704: u32;
	let mut v705: R<1>;
	let mut v702: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v706: u64;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v716: R<2>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v325: R<1>;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v302: R<1>;
	let mut v725: R<2>;
	let mut v729: R<1>;
	let mut v732: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v272: u32;
	let mut v328: bool;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v330: R<1>;
	let mut v734: u32;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v341: u64;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v246: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v419: R<2>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v370: u32;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v657: R<2>;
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
	let mut v662: R<2>;
	let mut v665: R<1>;
	let mut v669: R<2>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v679: R<2>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v685: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v691: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v609: u32;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v539: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v552: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v562: R<1>;
	let mut v553: R<1>;
	let mut v593: R<1>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v564: R<1>;
	let mut v591: R<1>;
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
		v21 = R([vdupq_n_u32(0); 1]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v45 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v46 = add64(a1, splat64(52u64 as u64));
		v47 = lda_u32(v46, v7);
		v49 = ceq_r(v47, splat(64u32 as u32));
		v50 = bic_r(v7, v49);
		v51 = lda_u32(v46, v50);
		v55 = bsl_w(v50, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v51, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v59 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v59 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v65 = add_r(v45, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v65, splat(4u32.wrapping_mul(v59) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
				v71 = any(&v7);
				if v71 {
					v73 = v59.wrapping_add(1u32);
					if v71 {
						if ((v73 < 64u32)) {
							v59 = v73;
							continue 'l3;
						} else {
							(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v104 = any(&v81);
			if v104 {
				v110 = ne64(v82, v55);
				v111 = and_r(v81, v110);
				v112 = any(&v111);
				if v112 {
					(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v111, 0u32, v82, v83, v84, v85, v86, v87, v88, v89, v90, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v129 = any(&v117);
							if v129 {
								v144 = lda_u32(v46, v117);
								v146 = clt_r(splat(v118 as u32), v144);
								v147 = and_r(v117, v146);
								v148 = any(&v147);
								if v148 {
									'b38: {
										v151 = (v118 as u64);
										v155 = ne64(and_r(shr64(v119, (v151 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v156 = and_r(v147, v155);
										v157 = bic_r(v147, v156);
										v158 = bic_r(v157, v120);
										v159 = any(&v158);
										if v159 {
											'b44: {
												v162 = fla((fp as u64).wrapping_add(15104), 4);
												v163 = i0e28cc999b01852b(cx, fp.wrapping_add(22016), v158, a0, a1, splat(v118 as u32), v119, v162);
												v164 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)) as *const u32).add(8 * r)) }]);
												v165 = ceq_r(v164, splat(0u32 as u32));
												v166 = v165;
												v167 = bic_r(v158, v166);
												v168 = any(&v167);
												if v168 {
													v184 = i4e328d201d5f4fa9(cx, fp.wrapping_add(22016), v167, a0, a1, splat(v118 as u32), v119);
													v186 = bsl_r(v167, ceq_r(v184, R([vdupq_n_u32(0); 1])), v165);
													v189 = v186;
													break 'b44;
												} else {
													v189 = v165;
													break 'b44;
												}
											}
											v190 = v189;
											v191 = and_r(v158, v190);
											v192 = orr_r(v156, v191);
											v193 = bic_r(v158, v192);
											v194 = bic_r(v193, v120);
											v195 = any(&v194);
											if v195 {
												v197 = fla((fp as u64).wrapping_add(15360), 48);
												i0f9589824722ccd4(cx, fp.wrapping_add(36864), v194, a0, a1, splat(v118 as u32), v119, v197);
												v200 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v202 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v204 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v206 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v207 = bsl_w(v194, v200, v121);
												v208 = bsl_w(v194, v202, v122);
												v209 = bsl_r(v194, v204, v123);
												v210 = bsl_r(v194, v206, v124);
												v212 = ceq_r(v210, splat(0u32 as u32));
												v213 = and_r(v194, v212);
												v214 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v125);
												v215 = orr_r(v120, v213);
												v216 = bic_r(v194, v192);
												v217 = bic_r(v216, v215);
												v218 = any(&v217);
												if v218 {
													'b70: {
														v221 = ic1376c555f57ce09(cx, fp.wrapping_add(22016), v217, v197, v126, v127);
														v222 = bsl_w(v217, v221, v126);
														v223 = ge64(splat64(4294967295u64 as u64), v127);
														v226 = and_r(v223, ge64(splat64(4294967295u64 as u64), v207));
														v227 = and_r(v217, v226);
														v229 = shr64(mul64(v127, v207), (16u64 as u32) % 64);
														v230 = bic_r(v217, v192);
														v231 = bic_r(v230, v227);
														v232 = any(&v231);
														if v232 {
															v236 = ge64(v127, v207);
															v237 = bic_r(v231, v236);
															v238 = bsl_w(v237, v207, v127);
															v239 = bsl_w(v237, v127, v207);
															v241 = ia85e6cf51a4b2785(cx, fp.wrapping_add(23552), v231, shr64(v238, (16u64 as u32) % 64), v239);
															v242 = bsl_w(v231, v241, v229);
															v245 = v242;
															break 'b70;
														} else {
															v245 = v229;
															break 'b70;
														}
													}
													'b82: {
														v246 = bsl_w(v217, v245, v127);
														if a7 {
															v251 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v118 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u8(v251, v217, and_r(v209, splat(0xff)));
															v254 = add_r(v45, splat(152u32 as u32));
															v258 = add64(a6, cat_w(add_r(v254, splat(4u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 1])));
															v260 = lt64(splat64(4294967295u64 as u64), v208);
															v261 = bic_r(v217, v260);
															sta_u32(v258, v217, bsl_r(v261, (lo::<1, 2>(v208)), splat(4294967295u32 as u32)));
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v269 = bsl_w(v217, orr_r(v119, splat64(1u64.wrapping_shl(v151 as u32) as u64)), v119);
													v270 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v128);
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v269, v207, v208, v209, v210, v214, v222, v246, v270);
													break 'b38;
												} else {
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v119, v207, v208, v209, v210, v214, v126, v127, v128);
													break 'b38;
												}
											} else {
												(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
												break 'b38;
											}
										} else {
											(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
											break 'b38;
										}
									}
									v181 = bic_r(v147, v171);
									v182 = any(&v181);
									if v182 {
										v272 = v118.wrapping_add(1u32);
										(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v181, v272, v172, v171, v173, v174, v175, v176, v177, v178, v179, v180);
										continue 'l16;
									} else {
										(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v171, v180, v173, v174, v172, v177, v178, v179, v175, v176);
										break 'b26;
									}
								} else {
									(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
									break 'b26;
								}
							} else {
								(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
								break 'b26;
							}
						}
						'b41: {
							v141 = bic_r(v111, v131);
							v142 = any(&v141);
							if v142 {
								v275 = v132;
								v276 = and_r(v141, v275);
								v277 = bic_r(v141, v276);
								v278 = bic_r(v277, v131);
								v279 = any(&v278);
								if v279 {
									v304 = fla((fp as u64).wrapping_add(15104), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
									v306 = fla((fp as u64).wrapping_add(15112), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
									v308 = bsl_w(v278, splat64(0u64 as u64), v91);
									v309 = fla((fp as u64).wrapping_add(15120), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
									v311 = bsl_w(v278, splat64(0u64 as u64), v133);
									v312 = fla((fp as u64).wrapping_add(15128), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
									v314 = bsl_w(v278, splat64(0u64 as u64), v92);
									v315 = fla((fp as u64).wrapping_add(15136), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
									v317 = bsl_w(v278, splat64(0u64 as u64), v134);
									v318 = fla((fp as u64).wrapping_add(15144), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
									v320 = bsl_r(v278, splat(0u32 as u32), v93);
									v321 = fla((fp as u64).wrapping_add(15148), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
									(v325, v326, v327) = (v278, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l47: loop {
										'b59: {
											v328 = any(&v325);
											if v328 {
												v332 = lda_u32(v46, v325);
												v333 = clt_r(splat(v326 as u32), v332);
												v336 = and_r(v333, ceq_r(v327, R([vdupq_n_u32(0); 1])));
												v337 = and_r(v325, v336);
												v338 = any(&v337);
												if v338 {
													'b71: {
														v341 = (v326 as u64);
														v344 = eq64(and_r(shr64(v135, (v341 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v345 = v344;
														v346 = and_r(v337, v345);
														v347 = any(&v346);
														if v347 {
															v350 = ieff462177e0ccd78(cx, fp.wrapping_add(22016), v346, a0, a1, splat(v326 as u32));
															v351 = bsl_r(v346, v350, v344);
															v354 = v351;
															break 'b71;
														} else {
															v354 = v344;
															break 'b71;
														}
													}
													'b83: {
														v355 = v354;
														v356 = and_r(v337, v355);
														v357 = any(&v356);
														if v357 {
															v359 = i4e328d201d5f4fa9(cx, fp.wrapping_add(22016), v356, a0, a1, splat(v326 as u32), v135);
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
													v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v327);
													v367 = bic_r(v337, v131);
													v368 = any(&v367);
													if v368 {
														v370 = v326.wrapping_add(1u32);
														(v325, v326, v327) = (v367, v370, v366);
														continue 'l47;
													} else {
														v330 = v366;
														break 'b59;
													}
												} else {
													v330 = v327;
													break 'b59;
												}
											} else {
												v330 = v327;
												break 'b59;
											}
										}
										'b73: {
											if v279 {
												(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v278, 0u32, v131, v94, v95, v96, v97, v98, v99, v100, v136, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v308, v311, v314, v317, v320);
												'l72: loop {
													'b84: {
														v392 = ceq_r(a3, splat(2u32 as u32));
														v393 = and_r(v373, v392);
														v394 = bic_r(v373, v392);
														v395 = any(&v393);
														if v395 {
															v419 = lda_u64(add64(a1, splat64(16u64 as u64)), v393);
															v424 = lda_u8(add64(v419, cat_w(add_r(add_r(v45, splat(24u32 as u32)), splat(v374 as u32)), R([vdupq_n_u32(0); 1]))), v393);
															v425 = v424;
															v428 = v425;
															break 'b84;
														} else {
															v428 = splat(v35 as u32);
															break 'b84;
														}
													}
													'b93: {
														v429 = bsl_r(v394, splat(v374 as u32), v428);
														v430 = lda_u32(v46, v373);
														v431 = cge_r(v429, v430);
														v436 = orr_r(v431, ne64(and_r(shrv64(v135, and_r(lo::<1, 2>(cat_w(v429, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v437 = v436;
														v438 = bic_r(v373, v437);
														v439 = any(&v438);
														if v439 {
															v441 = ieff462177e0ccd78(cx, fp.wrapping_add(22016), v438, a0, a1, v429);
															v443 = bsl_r(v438, ceq_r(v441, R([vdupq_n_u32(0); 1])), v436);
															v446 = v443;
															break 'b93;
														} else {
															v446 = v436;
															break 'b93;
														}
													}
													'b101: {
														v447 = v446;
														v448 = and_r(v373, v447);
														v449 = bic_r(v373, v448);
														v450 = bic_r(v449, v375);
														v451 = any(&v450);
														if v451 {
															'b103: {
																v453 = v330;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = i4e328d201d5f4fa9(cx, fp.wrapping_add(22016), v454, a0, a1, v429, v135);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 1])), v330);
																	v482 = v479;
																	break 'b103;
																} else {
																	v482 = v330;
																	break 'b103;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v375);
															v488 = any(&v487);
															if v488 {
																v490 = fla((fp as u64).wrapping_add(17664), 48);
																i0f9589824722ccd4(cx, fp.wrapping_add(36864), v487, a0, a1, v429, v135, v490);
																v493 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v495 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v497 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v499 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v503 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v505 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v506 = bsl_w(v487, v493, v376);
																v507 = bsl_w(v487, v495, v377);
																v508 = bsl_w(v487, v497, v378);
																v509 = bsl_w(v487, v499, v379);
																v510 = bsl_w(v487, v501, v380);
																v511 = bsl_r(v487, v503, v381);
																v512 = bsl_r(v487, v505, v382);
																v514 = ceq_r(v512, splat(0u32 as u32));
																v515 = and_r(v487, v514);
																v516 = bsl_r(v515, splat(if false { u32::MAX } else { 0 }), v383);
																v517 = orr_r(v375, v515);
																v518 = bic_r(v487, v485);
																v519 = bic_r(v518, v517);
																v520 = any(&v519);
																if v520 {
																	'b118: {
																		v523 = fla((fp as u64).wrapping_add(20736), 4);
																		v524 = i0e28cc999b01852b(cx, fp.wrapping_add(22016), v519, a0, a1, v429, v135, v523);
																		v525 = cne_r(v524, splat(0u32 as u32));
																		v526 = and_r(v525, splat(1));
																		v528 = ceq_r(v384, splat(4294967295u32 as u32));
																		v529 = bic_r(v519, v528);
																		v530 = any(&v529);
																		if v530 {
																			'b121: {
																				v534 = cne_r(a3, splat(1u32 as u32));
																				v535 = bic_r(v529, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b126: {
																						v546 = and_r(v525, ceq_r(v385, R([vdupq_n_u32(0); 1])));
																						v547 = v546;
																						v548 = bic_r(v535, v547);
																						v549 = any(&v548);
																						if v549 {
																							'b127: {
																								v556 = ceq_r(v526, and_r(v385, splat(1)));
																								v557 = v556;
																								v558 = and_r(v548, v557);
																								v559 = any(&v558);
																								if v559 {
																									v566 = fla((fp as u64).wrapping_add(22016), 48);
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v558, 48);
																									v568 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v569 = ia85e6cf51a4b2785(cx, fp.wrapping_add(24064), v558, v568, splat64(65536u64 as u64));
																									v570 = fla((fp as u64).wrapping_add(22024), 48);
																									v571 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v572 = add64(v569, v571);
																									v574 = lt64(v572, v569);
																									v575 = bic_r(v558, v574);
																									v576 = bsl_w(v575, v572, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v558, 48);
																									v578 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v579 = ia85e6cf51a4b2785(cx, fp.wrapping_add(24064), v558, v578, splat64(65536u64 as u64));
																									v580 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v581 = add64(v579, v580);
																									v583 = lt64(v581, v579);
																									v584 = bic_r(v558, v583);
																									v587 = bsl_r(v558, lt64(v576, bsl_w(v584, v581, splat64(18446744073709551615u64 as u64))), v556);
																									v590 = v587;
																									break 'b127;
																								} else {
																									v590 = v556;
																									break 'b127;
																								}
																							}
																							v591 = bsl_r(v548, v590, v546);
																							v562 = v591;
																							break 'b126;
																						} else {
																							v562 = v546;
																							break 'b126;
																						}
																					}
																					v564 = bsl_r(v535, and_r(v562, splat(1)), splat((0i64 as i32) as u32));
																					v552 = v564;
																					break 'b121;
																				} else {
																					v552 = splat((0i64 as i32) as u32);
																					break 'b121;
																				}
																			}
																			v553 = bsl_r(v529, v552, splat((1i64 as i32) as u32));
																			v539 = v553;
																			break 'b118;
																		} else {
																			v539 = splat((1i64 as i32) as u32);
																			break 'b118;
																		}
																	}
																	v541 = cne_r(v539, R([vdupq_n_u32(0); 1]));
																	v542 = and_r(v519, v541);
																	v543 = any(&v542);
																	if v543 {
																		v593 = bsl_r(v542, v429, v384);
																		stj_u64(v542, v506, |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v542, v507, |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v596 = bsl_w(v542, v507, v386);
																		stj_u64(v542, v508, |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v598 = bsl_w(v542, v508, v387);
																		stj_u64(v542, v509, |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v600 = bsl_w(v542, v509, v388);
																		stj_u64(v542, v510, |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v602 = bsl_w(v542, v510, v389);
																		stj_u32(v542, v511, |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v604 = bsl_r(v542, v511, v390);
																		stj_u32(v542, v512, |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v606 = bsl_r(v542, v525, v385);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v593, v606, v596, v598, v600, v602, v604);
																		break 'b101;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																		break 'b101;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																	break 'b101;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
																break 'b101;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
															break 'b101;
														}
													}
													v474 = bic_r(v373, v458);
													v475 = any(&v474);
													if v475 {
														v609 = v374.wrapping_add(1u32);
														if v475 {
															if ((v609 < 64u32)) {
																(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v474, v609, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l72;
															} else {
																(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b73;
															}
														} else {
															(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b73;
														}
													} else {
														(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b73;
													}
												}
											} else {
												(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v131, splat(4294967295u32 as u32), v136, splat(if false { u32::MAX } else { 0 }), v308, v320, v314, v311, v317, v94, v95, v96, v97, v98, v99, v100);
												break 'b73;
											}
										}
										v413 = bic_r(v278, v397);
										v414 = any(&v413);
										if v414 {
											v618 = ceq_r(v398, splat(4294967295u32 as u32));
											v619 = and_r(v413, v618);
											v620 = bsl_r(v619, splat(if false { u32::MAX } else { 0 }), v399);
											v621 = orr_r(v397, v619);
											v622 = bic_r(v413, v276);
											v623 = bic_r(v622, v621);
											v624 = any(&v623);
											if v624 {
												'b94: {
													v628 = ceq_r(v400, R([vdupq_n_u32(0); 1]));
													v629 = and_r(v623, v628);
													v631 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
													v632 = ic1376c555f57ce09(cx, fp.wrapping_add(22016), v623, v304, v137, v138);
													v633 = bsl_w(v623, v632, v137);
													v634 = ge64(splat64(4294967295u64 as u64), v138);
													v637 = and_r(v634, ge64(splat64(4294967295u64 as u64), v401));
													v638 = and_r(v623, v637);
													v640 = shr64(mul64(v138, v401), (16u64 as u32) % 64);
													v641 = bic_r(v623, v276);
													v642 = bic_r(v641, v638);
													v643 = any(&v642);
													if v643 {
														v647 = ge64(v138, v401);
														v648 = bic_r(v642, v647);
														v649 = bsl_w(v648, v401, v138);
														v650 = bsl_w(v648, v138, v401);
														v652 = ia85e6cf51a4b2785(cx, fp.wrapping_add(23552), v642, shr64(v649, (16u64 as u32) % 64), v650);
														v653 = bsl_w(v642, v652, v640);
														v656 = v653;
														break 'b94;
													} else {
														v656 = v640;
														break 'b94;
													}
												}
												'b102: {
													v657 = bsl_w(v623, v656, v138);
													if a7 {
														v662 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), v398), R([vdupq_n_u32(0); 1])));
														sta_u8(v662, v623, and_r(v402, splat(0xff)));
														v665 = add_r(v45, splat(152u32 as u32));
														v669 = add64(a6, cat_w(add_r(v665, mul_r(splat(4u32 as u32), v398)), R([vdupq_n_u32(0); 1])));
														v671 = lt64(splat64(4294967295u64 as u64), v403);
														v672 = bic_r(v623, v671);
														sta_u32(v669, v623, bsl_r(v672, (lo::<1, 2>(v403)), splat(4294967295u32 as u32)));
														v679 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v102), R([vdupq_n_u32(0); 1])));
														sta_u8(v679, v623, and_r(v398, splat(0xff)));
														break 'b102;
													} else {
														break 'b102;
													}
												}
												v685 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v398, R([vdupq_n_u32(0); 1]))), splat(63)));
												v687 = bsl_w(v623, orr_r(v103, v685), v103);
												v689 = bsl_w(v623, orr_r(v135, v685), v135);
												v691 = bsl_r(v623, add_r(v102, splat(1u32 as u32)), v102);
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v689, v404, v405, v620, v633, v657, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v631, v691, v687);
												break 'b41;
											} else {
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v135, v404, v405, v620, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
												break 'b41;
											}
										} else {
											(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v397, v135, v404, v405, v399, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
											break 'b41;
										}
									}
								} else {
									(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
									break 'b41;
								}
							} else {
								(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
								break 'b41;
							}
						}
						v302 = bic_r(v111, v282);
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v302, v283, v282, v284, v285, v139, v140, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301);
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
			v106 = bic_r(v7, v83);
			v107 = any(&v106);
			if v107 {
				'b29: {
					if a7 {
						'b35: {
							if v107 {
								(v704, v705) = (0u32, v102);
								'l34: loop {
									'b48: {
										v706 = (v704 as u64);
										v710 = eq64(and_r(shr64(v103, (v706 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v711 = and_r(v106, v710);
										v712 = any(&v711);
										if v712 {
											v725 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v705), R([vdupq_n_u32(0); 1])));
											sta_u8(v725, v711, splat(((v704 as u8)) as u32));
											v729 = bsl_r(v711, add_r(v705, splat(1u32 as u32)), v705);
											v732 = v729;
											break 'b48;
										} else {
											v732 = v705;
											break 'b48;
										}
									}
									if v107 {
										v734 = v704.wrapping_add(1u32);
										if v107 {
											if ((v734 < 64u32)) {
												(v704, v705) = (v734, v732);
												continue 'l34;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								}
							} else {
								break 'b35;
							}
						}
						v716 = add64(a6, cat_w(add_r(v45, splat(1704u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u64_o(v716, v106, shr64(v90, (16u64 as u32) % 64));
						break 'b29;
					} else {
						break 'b29;
					}
				}
				{ let v: R<2> = v89; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v106, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v106, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v106, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = v102; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v106, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v702 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v88);
				v695 = v702;
				break 'b23;
			} else {
				v695 = v88;
				break 'b23;
			}
		}
		return v695;
	}
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03d050f25f351ef7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v13: R<1>;
	v1 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v13 = lda_u32_o(add64(splat64(v7 as u64), add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v1);
	return cat_w(v13, R([vdupq_n_u32(0); 1]));
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03d55cb37b4b29b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v21: u64;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v54: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v195: R<1>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v200: R<1>;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u64;
	let mut v238: R<2>;
	let mut v284: R<1>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v21 = 0u64;
		v23 = 0u32;
		v32 = (l64(a0)[first(&v6) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a2)[first(&v6) & 7] as u64);
		v43 = eq64(a2, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = 4u32.wrapping_mul(a3);
				v54 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v60 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v61 = R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]);
				v62 = mul_r(v61, splat(4u32 as u32));
				v63 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v6, a0, v60, v62, 4u32);
				v64 = lo::<1, 2>(v63);
				v66 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v6, a0, v60, add_r(v62, splat(4u32 as u32)), 4u32);
				v67 = lo::<1, 2>(v66);
				v72 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v74 = cne_r(v72, splat(0u32 as u32));
				v75 = and_r(v6, v74);
				v76 = any(&v75);
				if v76 {
					v83 = add64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
					v86 = lt64(cat_w(v72, R([vdupq_n_u32(0); 1])), v83);
					v87 = and_r(v75, v86);
					v88 = bic_r(v75, v87);
					v89 = any(&v88);
					if v89 {
						v100 = sub_r(sub_r(v72, v54), splat(8u32 as u32));
						v102 = clt_r(v67, v100);
						v103 = bic_r(v88, v102);
						v105 = bsl_r(v88, bsl_r(v103, v100, v67), v67);
						v107 = clt_r(v64, v105);
						v108 = bic_r(v88, v107);
						v110 = bsl_r(v88, bsl_r(v108, v105, v64), v64);
						(v92, v93, v94, v95) = (v87, 0u64, v110, v105);
						break 'b8;
					} else {
						(v92, v93, v94, v95) = (v87, 0u64, v64, v67);
						break 'b8;
					}
				} else {
					(v92, v93, v94, v95) = (v12, v21, v64, v67);
					break 'b8;
				}
			}
			v96 = bic_r(v6, v92);
			v97 = any(&v96);
			if v97 {
				'b13: {
					v117 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v96);
					v120 = shr64(add64(cat_w(v117, R([vdupq_n_u32(0); 1])), splat64(255u64 as u64)), (8u64 as u32) % 64);
					v122 = mul64(cat_w(v61, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v124 = lt64(v122, v120);
					v125 = and_r(v96, v124);
					v126 = bic_r(v96, v124);
					v127 = any(&v125);
					if v127 {
						v130 = sub64(v120, v122);
						v132 = lt64(splat64(4u64 as u64), v130);
						v133 = bic_r(v125, v132);
						v135 = lo::<1, 2>(bsl_w(v133, v130, splat64(4u64 as u64)));
						v138 = v135;
						break 'b13;
					} else {
						v138 = splat(v23 as u32);
						break 'b13;
					}
				}
				v139 = bsl_r(v126, splat(0u32 as u32), v138);
				v141 = ceq_r(v139, splat(0u32 as u32));
				v142 = and_r(v96, v141);
				v143 = bsl_w(v142, splat64(0u64 as u64), splat64(v93 as u64));
				v144 = orr_r(v92, v142);
				v145 = bic_r(v96, v144);
				v146 = any(&v145);
				if v146 {
					'b18: {
						v148 = cat_w(v94, R([vdupq_n_u32(0); 1]));
						v149 = cat_w(v95, R([vdupq_n_u32(0); 1]));
						v151 = and_r(R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
						v153 = ceq_r(v151, splat(0u32 as u32));
						v154 = bic_r(v145, v153);
						v155 = any(&v154);
						if v155 {
							v161 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v151, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
							v163 = lt64(v161, v149);
							v164 = bic_r(v154, v163);
							v167 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v154, a0, v54, (lo::<1, 2>(bsl_w(v164, v149, v161))), 2u32);
							v169 = bsl_r(v154, (lo::<1, 2>(v167)), splat(0u32 as u32));
							v172 = v169;
							break 'b18;
						} else {
							v172 = splat(0u32 as u32);
							break 'b18;
						}
					}
					v175 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v151, R([vdupq_n_u32(0); 1]))));
					v177 = lt64(v175, v149);
					v178 = bic_r(v145, v177);
					v181 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<1, 2>(bsl_w(v178, v149, v175))), 2u32);
					v182 = lo::<1, 2>(v181);
					v185 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v139, R([vdupq_n_u32(0); 1]))));
					v188 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
					(v190, v191, v192) = (v145, v172, v172);
					'l19: loop {
						'b24: {
							v193 = any(&v190);
							if v193 {
								v241 = clt_r(v191, v182);
								v242 = and_r(v190, v241);
								v243 = any(&v242);
								if v243 {
									v247 = add64(v185, cat_w(v191, R([vdupq_n_u32(0); 1])));
									v249 = lt64(v247, v149);
									v250 = bic_r(v242, v249);
									v253 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v242, a0, v54, (lo::<1, 2>(bsl_w(v250, v149, v247))), 8u32);
									v254 = orr_r(v253, splat64(9259542123273814144u64 as u64));
									v257 = sub64(v254, and_r(v188, splat64(((!9259542123273814144u64)) as u64)));
									v259 = and_r(mvn_r(v253), v188);
									v261 = mvn_r(eor_r(v253, v188));
									v265 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v259, and_r(v261, mvn_r(v257))));
									v266 = sub_r(v182, v191);
									v268 = cge_r(v266, splat(8u32 as u32));
									v269 = bic_r(v242, v268);
									v275 = bsl_w(v269, and_r(v265, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v266), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v265);
									v276 = { let w0 = l64(v275); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v279 = bsl_r(v242, add_r(v192, (lo::<1, 2>(v276))), v192);
									v280 = bic_r(v242, v144);
									v281 = any(&v280);
									if v281 {
										v284 = add_r(v191, splat(8u32 as u32));
										(v190, v191, v192) = (v280, v284, v279);
										continue 'l19;
									} else {
										v195 = v279;
										break 'b24;
									}
								} else {
									v195 = v192;
									break 'b24;
								}
							} else {
								v195 = v192;
								break 'b24;
							}
						}
						v200 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v145);
						v202 = (v48.wrapping_add(16u32) & 31u32);
						v204 = and_r(R([{ let r = 0usize; vshlq_u32(v200.0[r], vdupq_n_s32(-(((v202 as u32) % 32) as i32))) }]), splat(15u32 as u32));
						v208 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v139, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
						v210 = lt64(v208, v149);
						v211 = bic_r(v145, v210);
						v214 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<1, 2>(bsl_w(v211, v149, v208))), 2u32);
						v217 = add64(v185, cat_w((lo::<1, 2>(v214)), R([vdupq_n_u32(0); 1])));
						v218 = cat_w(v195, R([vdupq_n_u32(0); 1]));
						v221 = add64(v217, mul64(v218, cat_w(v204, R([vdupq_n_u32(0); 1]))));
						v223 = lt64(v221, v149);
						v224 = bic_r(v145, v223);
						v227 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<1, 2>(bsl_w(v224, v149, v221))), 8u32);
						v229 = cge_r(v204, splat(8u32 as u32));
						v230 = bic_r(v145, v229);
						v231 = (!0u64);
						v238 = bsl_w(v145, and_r(v227, bsl_w(v230, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v204, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v231 as u64))), v143);
						v80 = v238;
						break 'b5;
					}
				} else {
					v80 = v143;
					break 'b5;
				}
			} else {
				v80 = splat64(v93 as u64);
				break 'b5;
			}
		} else {
			v78 = i515135b3f3714e7c(cx, fp.wrapping_add(0), v6, v32, v36, v41, a3, a4);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03ee536b39f7a95c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	v0 = k;
	v27 = ceq_r(a2, splat(0u32 as u32));
	v28 = bic_r(v0, v27);
	v29 = bsl_r(v28, splat(4u32 as u32), splat(3u32 as u32));
	v30 = lda_u64(a0, v0);
	v32 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v33 = add_r(v32, a1);
	v35 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v37 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v47 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v35, mul_r(add_r(mul_r(add_r(mul_r(v33, v37), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v48 = add_r(v47, a2);
	v50 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v52 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v54 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v58 = add_r(v50, mul_r(add_r(mul_r(v52, v54), splat(0u32 as u32)), splat(64u32 as u32)));
	v59 = fla((fp as u64).wrapping_add(5120), 32);
	v60 = add64(splat64(a3 as u64), v59);
	stj_u32(v0, v29, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04041f17cadaadc6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v16: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: bool;
	let mut v124: u64;
	let mut v125: bool;
	let mut v128: bool;
	let mut v74: u32;
	let mut v77: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v87: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u64;
	v16 = k;
	v38 = i3da52405010071fc(cx, fp.wrapping_add(11264), v16, a0, a1);
	v39 = i103b8b3bce299b15(cx, fp.wrapping_add(11264), v16, a0);
	v41 = (((v38.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v41 == 810440018u32)) {
		'b7: {
			v45 = (((v38.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v46 = (v45 == 809911634u32);
			if v46 {
				v67 = (((v38.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v68 = (v67 > 0u32);
				v71 = v68;
				break 'b7;
			} else {
				v71 = v46;
				break 'b7;
			}
		}
		'b13: {
			if v71 {
				v74 = (((v38.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v77 = v74;
				break 'b13;
			} else {
				v77 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v78 = i88cd8ceaaf79e066(cx, fp.wrapping_add(11264), v16, a0, v77);
			v80 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v82 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v80 < v82)) {
				v87 = v80;
				break 'b19;
			} else {
				v87 = v82;
				break 'b19;
			}
		}
		v88 = v78.wrapping_add(v87);
		v89 = v38.wrapping_add(344u64);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		v92 = (((v38.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v93 = v89.wrapping_add(48u64);
		v94 = (fp as u64).wrapping_add(8704);
		v95 = a2.wrapping_add(v94);
		(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v93);
		(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v95.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v95.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v78);
		(((v95.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v88);
		(((v95.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v95.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v90);
		(((v95.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v92);
		(((v95.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v95.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v39);
		return ;
	} else {
		'b8: {
			v49 = (((v38.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v51 = v38.wrapping_add(((v49 as u64)));
			v53 = (((v38.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v55 = v38.wrapping_add(((v53 as u64)));
			v57 = (((v38.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v59 = v38.wrapping_add(((v57 as u64)));
			v61 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = (((v38.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v64 = (v63 != 0u32);
			if v64 {
				v124 = (((v38.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v125 = (v124 != 0u64);
				v128 = v125;
				break 'b8;
			} else {
				v128 = v64;
				break 'b8;
			}
		}
		'b14: {
			if v128 {
				v131 = (((v38.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v133 = v38.wrapping_add(((v131 as u64)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v137 = i899aa7b497dbbd07(cx, fp.wrapping_add(11264), v16, v38);
			v139 = (((v51.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v139 & 64u32)) != 0u32)) {
				v144 = (((v51.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v147 = v144;
				break 'b20;
			} else {
				v147 = 4294967295u32;
				break 'b20;
			}
		}
		v148 = v38.wrapping_add(432u64);
		v149 = (((v148 as u64)) as *const u32).read_unaligned();
		v151 = (((v38.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v152 = v148.wrapping_add(48u64);
		v153 = (fp as u64).wrapping_add(8704);
		v154 = a2.wrapping_add(v153);
		(((v154.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v51);
		(((v154.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v55);
		(((v154.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v59);
		(((v154.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v152);
		(((v154.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v136);
		(((v154.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v63);
		(((v154.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v61);
		(((v154.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v137);
		(((v154.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v154.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v154.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v151);
		(((v154.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v154.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v39);
		return ;
	}
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0447c146b5ae6d6f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v152: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v162: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v123: u64;
	let mut v164: i64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v112: bool;
	let mut v125: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v145: i64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v377: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = v36;
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					'b18: {
						v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						if ((v85.wrapping_sub(0u32) > 1u32)) {
							(v91, v92) = (0u32, v85);
							'l17: loop {
								'b34: {
									v95 = v91.wrapping_add(v92.wrapping_sub(v91).wrapping_shr(1u32 as u32));
									v96 = i4a00d078609a875b(cx, fp.wrapping_add(4096), v17, a0, v95);
									if ((v96 <= a1)) {
										(v110, v111) = (v92, v95);
										break 'b34;
									} else {
										(v110, v111) = (v95, v91);
										break 'b34;
									}
								}
								v112 = any(&v17);
								if v112 {
									if ((v110.wrapping_sub(v111) > 1u32)) {
										(v91, v92) = (v111, v110);
										continue 'l17;
									} else {
										v99 = v111;
										break 'b18;
									}
								} else {
									v99 = v111;
									break 'b18;
								}
							}
						} else {
							v99 = 0u32;
							break 'b18;
						}
					}
					'b35: {
						v100 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
						v101 = (v99 as u64);
						v102 = (v32 as u64);
						v103 = v101.wrapping_mul(v102);
						if ((v32 == 0u32)) {
							v123 = 0u64;
							break 'b35;
						} else {
							if ((v32 >= 64u32)) {
								v147 = (!0u64);
								v123 = v147;
								break 'b35;
							} else {
								v150 = 1u64.wrapping_shl(v102 as u32).wrapping_sub(1u64);
								v123 = v150;
								break 'b35;
							}
						}
					}
					v125 = (v103.wrapping_shr(6u64 as u32) as u32);
					v127 = (((v103 & 63u64)) as u32);
					v128 = 8u32.wrapping_mul(v125);
					v131 = (((v100.wrapping_add(((v128 as u64))) as u64)) as *const u64).read_unaligned();
					v135 = (((v100.wrapping_add(((v128.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v137 = v131.wrapping_shr(((v127 as u64)) as u32);
					v138 = v135.wrapping_shl(1u64 as u32);
					v145 = v36.wrapping_add(((((((v137 | v138.wrapping_shl(((63u32.wrapping_sub(v127) as u64)) as u32))) & v123)) as i64)));
					v42 = v145;
					break 'b3;
				} else {
					if ((v30 == 3u32)) {
						'b27: {
							v152 = (v32 == 0u32);
							if v152 {
								v162 = 0u64;
								break 'b27;
							} else {
								'b38: {
									v157 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
									v158 = (a1 as u64);
									v159 = (v32 as u64);
									v160 = v158.wrapping_mul(v159);
									if v152 {
										v187 = 0u64;
										break 'b38;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b38;
										} else {
											v212 = 1u64.wrapping_shl(v159 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b38;
										}
									}
								}
								v189 = (v160.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v160 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v157.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v157.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v162 = v207;
								break 'b27;
							}
						}
						v164 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v165 = (a1 as u64);
						v168 = v165.wrapping_mul(((((v164 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v164.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v162 as i64)));
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b41: {
								v214 = i366e7bb7bec26e91(cx, fp.wrapping_add(4096), v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b41;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b41;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b41;
									}
								}
							}
							'b55: {
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b55;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b55;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b55;
									}
								}
							}
							'b63: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b63;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b63;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b63;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = v338;
							break 'b3;
						} else {
							'b44: {
								v231 = i7250e5a171c370d9(cx, fp.wrapping_add(4096), v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b44;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b44;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b44;
									}
								}
							}
							'b58: {
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = i366e7bb7bec26e91(cx, fp.wrapping_add(4096), v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b58;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b58;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b58;
									}
								}
							}
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i045b1c6ce03408cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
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
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (((a1 as u64)) as *const u64).read_unaligned();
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
			v24 = v11;
			break 'b8;
		} else {
			v24 = v10;
			break 'b8;
		}
	}
	'b11: {
		if v17 {
			v28 = v9;
			break 'b11;
		} else {
			v28 = v7;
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

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i049f69f88a8cec57(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i24eda18834eb13b7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i711af2402e9b1475(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04c34db089ef8fd6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04db4a5df0e6a308(cx: Cx) {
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
	if630248256ccc9a3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_price_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i051b3ef90a10b674(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: u64) {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v21: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v336: u64;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v337: u64;
	let mut v122: R<2>;
	let mut v338: u64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v339: u64;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: R<1>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v340: u64;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v253: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v300: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	'b3: {
		v4 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v21 = 0u64;
		v28 = fla((fp as u64).wrapping_add(11520), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(11528), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(11536), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
		v34 = fla((fp as u64).wrapping_add(11544), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
		v36 = fla((fp as u64).wrapping_add(11552), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11552)).wrapping_add(j as u64 * 48)) as *mut u8);
		v38 = fla((fp as u64).wrapping_add(11560), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(11564), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
		v42 = i4f285b5e2ed3700e(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v43 = fla((fp as u64).wrapping_add(13312), 4);
		v44 = i0e28cc999b01852b(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v43);
		v45 = fla((fp as u64).wrapping_add(14080), 4);
		v336 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v47 = i189862586d90ed5d(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v336);
		v48 = add64(a1, splat64(16u64 as u64));
		v49 = lda_u64(v48, v4);
		v50 = add64(a1, splat64(56u64 as u64));
		v51 = lda_u32(v50, v4);
		v52 = add_r(v51, splat(1448u32 as u32));
		v53 = mul_r(splat(4u32 as u32), a2);
		v57 = lda_u32_o(add64(v49, cat_w(add_r(v52, v53), R([vdupq_n_u32(0); 1]))), v4);
		v58 = ceq_r(v57, v44);
		v59 = lda_u64(v48, v4);
		v60 = lda_u32(v50, v4);
		v65 = lda_u32_o(add64(v59, cat_w(add_r(add_r(v60, splat(1448u32 as u32)), v53), R([vdupq_n_u32(0); 1]))), v4);
		v67 = cne_r(v47, splat(4294967295u32 as u32));
		v68 = bic_r(v4, v67);
		v71 = ceq_r(v65, orr_r(v44, bsl_r(v68, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v72 = lda_u64(v48, v4);
		v73 = lda_u32(v50, v4);
		v74 = add_r(v73, splat(936u32 as u32));
		v79 = lda_u64_o(add64(v72, cat_w(add_r(v74, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v4);
		v80 = ieff462177e0ccd78(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v81 = ceq_r(v80, R([vdupq_n_u32(0); 1]));
		v82 = v81;
		v83 = and_r(v4, v82);
		v84 = any(&v83);
		if v84 {
			v86 = lda_u64(a1, v83);
			v87 = if3840fd6935083a8(cx, fp.wrapping_add(19456), v83, a0, a1, a2);
			v88 = iacdae931604f8811(cx, fp.wrapping_add(19456), v83, v86, v87);
			v89 = bsl_r(v83, v88, v81);
			v92 = v89;
			break 'b3;
		} else {
			v92 = v81;
			break 'b3;
		}
	}
	'b6: {
		v93 = v92;
		v94 = and_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			stj_u32(v94, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
			v98 = v58;
			v99 = and_r(v94, v98);
			v100 = bic_r(v94, v98);
			v102 = lt64(v79, splat64(65536u64 as u64));
			v103 = bic_r(v99, v102);
			stj_u64(v94, bsl_w(v100, splat64(65536u64 as u64), bsl_w(v103, splat64(65536u64 as u64), v79)), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v94, orr_r(bsl_r(v100, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
			v110 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
			stj_u64(v94, v110, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
			v112 = fla((fp as u64).wrapping_add(17920), 48);
			cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v94, 48);
			v117 = v94;
			break 'b6;
		} else {
			v117 = v16;
			break 'b6;
		}
	}
	v118 = bic_r(v4, v117);
	v119 = any(&v118);
	if v119 {
		'b11: {
			v121 = fla((fp as u64).wrapping_add(15360), 4);
			v337 = (fp as u64).wrapping_add(15360);
			v122 = fla((fp as u64).wrapping_add(15616), 4);
			v338 = (fp as u64).wrapping_add(15616);
			v123 = i220a849bbb286dfd(cx, fp.wrapping_add(19456), v118, a0, a1, a2, v337, v338);
			v124 = ceq_r(v123, splat(4294967295u32 as u32));
			v125 = v124;
			v126 = and_r(v118, v125);
			v127 = any(&v126);
			if v127 {
				v130 = lda_u64(a1, v126);
				v131 = i12fcca99fa3ed016(cx, fp.wrapping_add(19456), v126, a0, a1, a2);
				v132 = i4f285b5e2ed3700e(cx, fp.wrapping_add(19456), v126, a0, a1, a2);
				v133 = i367b1137230b68c8(cx, fp.wrapping_add(19456), v126, v130, v131, v132);
				v135 = bsl_r(v126, cne_r(v133, splat(4294967295u32 as u32)), v124);
				v138 = v135;
				break 'b11;
			} else {
				v138 = v124;
				break 'b11;
			}
		}
		v139 = v138;
		v140 = and_r(v118, v139);
		v141 = fla((fp as u64).wrapping_add(17920), 48);
		v142 = add64(splat64(a4 as u64), v141);
		cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v140, 48);
		v144 = orr_r(v117, v140);
		v145 = bic_r(v118, v144);
		v146 = any(&v145);
		if v146 {
			'b16: {
				v148 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v150 = cne_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v145, v150);
				v152 = bic_r(v145, v150);
				v153 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v154 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v155 = bsl_r(v152, v154, v153);
				v156 = fla((fp as u64).wrapping_add(13568), 4);
				v339 = (fp as u64).wrapping_add(13568);
				v157 = i5751fe95cb6ed622(cx, fp.wrapping_add(19456), v145, v42, v44, v339);
				stj_u32(v145, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
				v159 = i790850b12d86e07b(cx, fp.wrapping_add(19456), v145, a0, v155, splat64(0u64 as u64), splat(0u32 as u32));
				stj_u64(v145, v159, |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
				v161 = and_r(v145, v67);
				v162 = bic_r(v145, v67);
				v163 = any(&v161);
				if v163 {
					v166 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v167 = cat_w(v166, R([vdupq_n_u32(0); 1]));
					v168 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v172 = orr_r(v157, shlv64(v167, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v168), R([vdupq_n_u32(0); 1]))), splat(63))));
					v173 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v174 = add_r(v173, splat(1u32 as u32));
					v176 = i27d7adf8b37408c2(cx, fp.wrapping_add(19456), v161, a0, v155, v172, v174, add64(v28, splat64(32u64 as u64)));
					v179 = v176;
					break 'b16;
				} else {
					v179 = splat64(v21 as u64);
					break 'b16;
				}
			}
			'b19: {
				v180 = any(&v162);
				if v180 {
					v182 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v184 = i27d7adf8b37408c2(cx, fp.wrapping_add(19456), v162, a0, v155, v157, v182, add64(v28, splat64(32u64 as u64)));
					v185 = bsl_w(v162, v184, v179);
					v188 = v185;
					break 'b19;
				} else {
					v188 = v179;
					break 'b19;
				}
			}
			'b24: {
				stj_u64(v145, v188, |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
				v190 = ieff462177e0ccd78(cx, fp.wrapping_add(19456), v145, a0, a1, a2);
				v192 = ceq_r(v190, R([vdupq_n_u32(0); 1]));
				v193 = and_r(v145, v192);
				v194 = any(&v193);
				if v194 {
					'b25: {
						stj_u64(v193, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v193, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						v198 = v58;
						v199 = and_r(v193, v198);
						v200 = any(&v199);
						if v200 {
							v208 = lt64(v79, splat64(65536u64 as u64));
							v209 = bic_r(v199, v208);
							stj_u64(v199, bsl_w(v209, splat64(65536u64 as u64), v79), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v199, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v215 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
					stj_u32(v193, orr_r(v215, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v218 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					stj_u64(v193, v218, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v193, 48);
					v221 = orr_r(v144, v193);
					v203 = v221;
					break 'b24;
				} else {
					v203 = v144;
					break 'b24;
				}
			}
			v204 = bic_r(v145, v203);
			v205 = any(&v204);
			if v205 {
				'b32: {
					v223 = ld_u64(((fp as u64).wrapping_add(11544)) as *const u8, iota(0), 48);
					v224 = fla((fp as u64).wrapping_add(16384), 4);
					v340 = (fp as u64).wrapping_add(16384);
					v225 = i66744b85479b5583(cx, fp.wrapping_add(19456), v204, a0, a1, a2, v155, v44, v223, v340);
					v226 = v71;
					v227 = bic_r(v204, v226);
					stj_u64(v204, bsl_w(v227, v225, v79), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
					v230 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					stj_u32(v204, bsl_r(v227, v230, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v233 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(8 * r)) }]);
					v235 = cne_r(v233, splat(0u32 as u32));
					v236 = and_r(v204, v235);
					v237 = any(&v236);
					if v237 {
						'b33: {
							v240 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
							v242 = lt64(splat64(65536u64 as u64), v240);
							v243 = and_r(v236, v242);
							v244 = any(&v243);
							if v244 {
								stj_u64(v243, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v253 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
						stj_u32(v236, orr_r(v253, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v247 = and_r(v204, v67);
					v248 = any(&v247);
					if v248 {
						v259 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
						v260 = fla((fp as u64).wrapping_add(17152), 4);
						v261 = i0e28cc999b01852b(cx, fp.wrapping_add(19456), v247, a0, a1, v47, v259, v260);
						v262 = lda_u64(v48, v247);
						v263 = lda_u32(v50, v247);
						v264 = add_r(v263, splat(1448u32 as u32));
						v269 = lda_u32_o(add64(v262, cat_w(add_r(v264, mul_r(splat(4u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v247);
						v271 = ceq_r(v269, v261);
						v272 = and_r(v247, v271);
						v273 = any(&v272);
						if v273 {
							v288 = lda_u64(v48, v272);
							v289 = lda_u32(v50, v272);
							v290 = add_r(v289, splat(936u32 as u32));
							v295 = lda_u64_o(add64(v288, cat_w(add_r(v290, mul_r(splat(8u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v272);
							v297 = lt64(v295, splat64(65536u64 as u64));
							v298 = bic_r(v272, v297);
							v300 = bsl_w(v272, bsl_w(v298, splat64(65536u64 as u64), v295), splat64(65536u64 as u64));
							v276 = v300;
							break 'b38;
						} else {
							v276 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v276 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v277 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					v278 = ge64(splat64(4294967295u64 as u64), v277);
					v281 = and_r(v278, ge64(splat64(4294967295u64 as u64), v276));
					v282 = and_r(v204, v281);
					v284 = shr64(mul64(v277, v276), (16u64 as u32) % 64);
					v285 = bic_r(v204, v282);
					v286 = any(&v285);
					if v286 {
						v304 = ge64(v277, v276);
						v305 = bic_r(v285, v304);
						v306 = bsl_w(v305, v276, v277);
						v307 = bsl_w(v305, v277, v276);
						v309 = ia85e6cf51a4b2785(cx, fp.wrapping_add(20992), v285, shr64(v306, (16u64 as u32) % 64), v307);
						v310 = bsl_w(v285, v309, v284);
						v313 = v310;
						break 'b41;
					} else {
						v313 = v284;
						break 'b41;
					}
				}
				'b44: {
					stj_u64(v204, v313, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					v315 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(8 * r)) }]);
					v317 = cne_r(v315, splat(0u32 as u32));
					v318 = bic_r(v204, v317);
					v319 = any(&v318);
					if v319 {
						v321 = ie5c4db75fe971b2d(cx, fp.wrapping_add(19456), v318, a0, a1, a2, a3, v225);
						v322 = bsl_w(v318, v321, splat64(18446744073709551615u64 as u64));
						v325 = v322;
						break 'b44;
					} else {
						v325 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v327 = ne64(v325, splat64(18446744073709551615u64 as u64));
					v328 = and_r(v204, v327);
					v329 = any(&v328);
					if v329 {
						stj_u64(v328, v325, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v204, 48);
				return ;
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

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0522bd54a58bbe00(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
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
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u64;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(82432);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(65536), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(65536), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(65536), v6, v60);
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
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(85504);
					ied5c6e6c618b82ff(cx, fp.wrapping_add(65536), v103, v53, v68, v71, false, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = i3da52405010071fc(cx, fp.wrapping_add(65536), v103, v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(68608);
					i4cdf4086ec01e68d(cx, fp.wrapping_add(65536), v103, v115, v112, v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = i3da52405010071fc(cx, fp.wrapping_add(65536), v103, v53, v123);
					v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = i3da52405010071fc(cx, fp.wrapping_add(65536), v103, v53, v126);
					v128 = fla((fp as u64).wrapping_add(65536), 64);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v103, 64);
					v130 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
					v133 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (fp as u64).wrapping_add(38144);
					v135 = (fp as u64).wrapping_add(79360);
					ib3774b2d662f427b(cx, fp.wrapping_add(65536), v103, splat64(v127 as u64), v106, v132, v134.wrapping_sub(v135));
					v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v142 = fla((fp as u64).wrapping_add(65536), 216);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(19968), &v103, 216);
					v144 = fla((fp as u64).wrapping_add(65720), 216);
					v145 = ld_u64(((fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
					v147 = lda_u32_o(add64(v145, splat64(0u64 as u64)), v103);
					v150 = clt_r(v94, add_r(v147, splat(8u32 as u32)));
					v151 = and_r(v103, v150);
					v152 = any(&v151);
					if v152 {
						v155 = fla((fp as u64).wrapping_add(44800), 288);
						v156 = (fp as u64).wrapping_add(44800);
						v157 = (fp as u64).wrapping_add(90624);
						if8135791a3a4f068(cx, fp.wrapping_add(65536), v151, v106, splat64(v124 as u64), v156.wrapping_sub(v157));
						i1960afc58d6632c4(cx, fp.wrapping_add(65536), v151, splat64(v124 as u64), v133, v155, v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v163 = fla((fp as u64).wrapping_add(54016), 20);
				v164 = (fp as u64).wrapping_add(54016);
				v165 = (fp as u64).wrapping_add(75264);
				if99bbad6d82e66d7(cx, fp.wrapping_add(65536), v103, v106, v164.wrapping_sub(v165));
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
				v169 = fla((fp as u64).wrapping_add(54784), 20);
				v170 = (fp as u64).wrapping_add(54784);
				if99bbad6d82e66d7(cx, fp.wrapping_add(65536), v103, v106, v170.wrapping_sub(v165));
				v174 = ld_u32(((fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v175 = add_r(v168, v174);
				cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v103, 64);
				v177 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v179 = lda_u32_o(add64(v177, splat64(4u64 as u64)), v103);
				v182 = clt_r(v94, mul_r(v175, v179));
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = fla((fp as u64).wrapping_add(55552), 288);
					v187 = (fp as u64).wrapping_add(55552);
					v188 = (fp as u64).wrapping_add(90624);
					i7ad71fba7295f190(cx, fp.wrapping_add(65536), v183, v106, splat64(v124 as u64), v187.wrapping_sub(v188));
					v192 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v183);
					v194 = cne_r(v192, splat(0u32 as u32));
					v195 = bic_r(v183, v194);
					i81f2e591f89ca84c(cx, fp.wrapping_add(65536), v183, splat64(v124 as u64), v133, v186, bsl_r(v195, v139, v141), v94);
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

