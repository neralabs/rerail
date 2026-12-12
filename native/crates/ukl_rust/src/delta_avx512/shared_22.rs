//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i478d5b5b884def67(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64, a5: u64, a6: R<2>, a7: bool, a8: u64) -> R<1> {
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
												v163 = i13d93e2780f5f4d3(cx, fp.wrapping_add(22016), v158, a0, a1, splat(v118 as u32), v119, v162);
												v164 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)) as *const u32).add(16 * r)) }]);
												v165 = ceq_r(v164, splat(0u32 as u32));
												v166 = v165;
												v167 = bic_r(v158, v166);
												v168 = any(&v167);
												if v168 {
													v184 = i222603e297b9d787(cx, fp.wrapping_add(22016), v167, a0, a1, splat(v118 as u32), v119);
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
												i3e32606b5e917db6(cx, fp.wrapping_add(36864), v194, a0, a1, splat(v118 as u32), v119, v197);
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
														v221 = ied8da06b492be1b9(cx, fp.wrapping_add(22016), v217, v197, v126, v127);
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
															v241 = ibf4c80cc9448a805(cx, fp.wrapping_add(23552), v231, shr64(v238, (16u64 as u32) % 64), v239);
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
															v350 = i1d982350b62235c8(cx, fp.wrapping_add(22016), v346, a0, a1, splat(v326 as u32));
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
															v359 = i222603e297b9d787(cx, fp.wrapping_add(22016), v356, a0, a1, splat(v326 as u32), v135);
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
															v441 = i1d982350b62235c8(cx, fp.wrapping_add(22016), v438, a0, a1, v429);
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
																	v477 = i222603e297b9d787(cx, fp.wrapping_add(22016), v454, a0, a1, v429, v135);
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
																i3e32606b5e917db6(cx, fp.wrapping_add(36864), v487, a0, a1, v429, v135, v490);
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
																		v524 = i13d93e2780f5f4d3(cx, fp.wrapping_add(22016), v519, a0, a1, v429, v135, v523);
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
																									v569 = ibf4c80cc9448a805(cx, fp.wrapping_add(24064), v558, v568, splat64(65536u64 as u64));
																									v570 = fla((fp as u64).wrapping_add(22024), 48);
																									v571 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v572 = add64(v569, v571);
																									v574 = lt64(v572, v569);
																									v575 = bic_r(v558, v574);
																									v576 = bsl_w(v575, v572, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v558, 48);
																									v578 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v579 = ibf4c80cc9448a805(cx, fp.wrapping_add(24064), v558, v578, splat64(65536u64 as u64));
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
													v632 = ied8da06b492be1b9(cx, fp.wrapping_add(22016), v623, v304, v137, v138);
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
														v652 = ibf4c80cc9448a805(cx, fp.wrapping_add(23552), v642, shr64(v649, (16u64 as u32) % 64), v650);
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
				{ let v: R<2> = v89; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v106, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v106, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v106, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				{ let v = v102; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v106, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47931020fe586035(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = i8a1390c7aa8de75f(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	i66d9b3ba0075fbd4(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i005962bb8fe9c4a7(cx, fp.wrapping_add(9728), v0, v6, splat(a2 as u32), a3);
	return v11;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47a77257a2ada5b9(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i112170d2b89c6e27(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47dfd46a6356521d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	v1 = k;
	v7 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47f8ed65b463d23b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = add64(a0, splat64(40u64 as u64));
	v10 = lda_u64(v7, v0);
	v11 = i0608748f40f70695(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = lda_u64(v7, v0);
	v13 = lda_u64(v7, v0);
	v14 = i0608748f40f70695(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i489b4c6a9b2223d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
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
				v27 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(17408), v1, a0, v26, a4, splat(2u32 as u32));
				v28 = lda_u32(v25, v1);
				v29 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(17408), v1, a0, v28, a4, splat(3u32 as u32));
				v30 = lda_u32(v25, v1);
				v31 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(9728), v1, a0, v30, a4, splat(4u32 as u32));
				v33 = lda_u32_o(add64(a1, splat64(428u64 as u64)), v1);
				v35 = eq64(v31, cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = v35;
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = add_r(a5, splat(1u32 as u32));
					v45 = i301f13b037baefd6(cx, fp.wrapping_add(9728), v37, a0, a2, a3, v27, v29);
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
			v56 = if89cd8aadd5a369b(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29, bsl_w(v52, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v53 as u64)));
			v42 = v56;
			break 'b5;
		} else {
			v40 = i9fc5b2301bbdb099(cx, fp.wrapping_add(0), v1, v14, v18, a2, a3, a4, a5);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4913c966b684f9b4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 15] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i87057725da760e23(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i4525387679c4c74f(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4919e86e7df3a88c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v23: bool;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v25: i64;
	let mut v26: i64;
	let mut v27: bool;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(232u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		if ((v11 == (0i64 as i64))) {
			v23 = false;
			break 'b3;
		} else {
			v15 = ia359ed7f55729912(cx, fp.wrapping_add(2560), v2, a0, a1);
			if ((((v15 & 65535u32)) != 18u32)) {
				v23 = false;
				break 'b3;
			} else {
				v20 = i19af48300adaa4ac(cx, fp.wrapping_add(1536), v2, a0, a1, 2u32);
				v21 = (v20 != 4294967295u32);
				if v21 {
					v25 = i31d8352b59d1f2be(cx, fp.wrapping_add(1536), v2, a0, v20);
					v26 = (((v10 as u64)) as *const i64).read_unaligned();
					v27 = (v25 == v26);
					v23 = v27;
					break 'b3;
				} else {
					v23 = v21;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i492e0e0ee8642a40(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v98, v48, v102);
				ieda091863b38b6e0(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4935ea45c8e8bdb8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i8d9da521af2d34d2(cx, fp.wrapping_add(2048), v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494d6f761e93c99b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>, a6: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v10 = (fp as u64).wrapping_add(6912);
	v11 = (fp as u64).wrapping_add(62464);
	i1350765690b361da(cx, fp.wrapping_add(44032), v1, a0, a1, v10.wrapping_sub(v11));
	v14 = fla((fp as u64).wrapping_add(7216), 384);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7216)).wrapping_add(j as u64 * 384)) as *mut u8);
	v16 = fla((fp as u64).wrapping_add(7192), 384);
	v17 = (a2 as u64);
	stj_u64(v1, splat64(((v17 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 384)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(7176), 384);
	stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 384)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(7184), 384);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 384)) as *mut u8);
	v26 = fla((fp as u64).wrapping_add(6912), 384);
	v27 = fla((fp as u64).wrapping_add(31744), 384);
	cpyb((fp as u64).wrapping_add(31744).wrapping_add((a6 as u64)), (fp as u64).wrapping_add(6912), &v1, 384);
	return ;
}

/// `chg_parts`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i495c915cd8ff1fe1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v56: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: bool;
	let mut v119: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v128: bool;
	let mut v92: u32;
	let mut v100: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: bool;
	let mut v81: bool;
	let mut v111: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v132: bool;
	let mut v167: u64;
	let mut v168: u32;
	let mut v202: u32;
	let mut v210: u32;
	let mut v188: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v229: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v234: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v625: u32;
	let mut v247: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: u32;
	let mut v260: R<1>;
	let mut v265: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<2>;
	let mut v633: u64;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v634: u64;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v635: u64;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<1>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v401: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v417: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v433: R<1>;
	let mut v440: R<1>;
	let mut v447: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v458: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v544: R<2>;
	let mut v545: R<1>;
	let mut v553: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v621: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v491: R<1>;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v592: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	'b4: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v22 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v22);
		if v28 {
			v30 = 0u32;
			'l3: loop {
				v31 = 2u32.wrapping_mul(v25);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(3u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v56 = any(&v0);
				if v56 {
					v61 = v30.wrapping_add(1u32);
					if v56 {
						if ((v61 < v22)) {
							v30 = v61;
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
	'b12: {
		if v28 {
			v69 = 0u32;
			'l11: loop {
				'b19: {
					v71 = 2560u32.wrapping_add(24u32.wrapping_mul(v69));
					v75 = (((v23.wrapping_add(((v71.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v75 == 0u32);
					if v76 {
						v86 = (((v23.wrapping_add(((v71.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v87 = (v86 > 0u32);
						v90 = v87;
						break 'b19;
					} else {
						v90 = v76;
						break 'b19;
					}
				}
				'b28: {
					if v90 {
						v92 = 2u32.wrapping_mul(v25);
						v100 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v69))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v100))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v81 = any(&v0);
				if v81 {
					v111 = v69.wrapping_add(1u32);
					if v81 {
						if ((v111 < v22)) {
							v69 = v111;
							continue 'l11;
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
	}
	'b21: {
		if v28 {
			v119 = 0u32;
			'l20: loop {
				'b29: {
					v121 = 2560u32.wrapping_add(24u32.wrapping_mul(v119));
					v125 = (((v23.wrapping_add(((v121.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v125 == 0u32);
					if v126 {
						v137 = (((v23.wrapping_add(((v121.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 > 0u32);
						v141 = v138;
						break 'b29;
					} else {
						v141 = v126;
						break 'b29;
					}
				}
				'b40: {
					if ((!v141)) {
						break 'b40;
					} else {
						'b48: {
							v145 = 2u32.wrapping_mul(v25);
							v153 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v119))) as u64))) as u64)) as *const u32).read_unaligned();
							v157 = (((v23.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v157 & 2u32)) != 0u32)) {
								v167 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
								v168 = (((v167 as u64)) as *const u32).read_unaligned();
								(((v167 as u64)) as *mut u32).write_unaligned(((v168 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v157 & 1u32)) != 0u32)) {
							v182 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							(((v182 as u64)) as *mut u32).write_unaligned(((v183 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v132 = any(&v0);
				if v132 {
					v188 = v119.wrapping_add(1u32);
					if v132 {
						if ((v188 < v22)) {
							v119 = v188;
							continue 'l20;
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				} else {
					break 'b21;
				}
			}
		} else {
			break 'b21;
		}
	}
	v128 = any(&v0);
	if v128 {
		if v128 {
			if v28 {
				(v198, v199, v200, v201) = (0u32, splat(0u32 as u32), splat(0u32 as u32), splat(v18 as u32));
				'l43: loop {
					'b55: {
						v202 = 2u32.wrapping_mul(v25);
						v210 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v210 != v198)) {
							(v217, v218, v219) = (v199, v200, v201);
							break 'b55;
						} else {
							v229 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v229 == 0u32)) {
								(v217, v218, v219) = (v199, v200, v201);
								break 'b55;
							} else {
								v234 = v202.wrapping_add(v22.wrapping_mul(3u32));
								v239 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v234.wrapping_add(v198))) as u64)));
								v240 = (((v239 as u64)) as *const u32).read_unaligned();
								if ((v240 != 4294967295u32)) {
									(v217, v218, v219) = (v199, v200, v201);
									break 'b55;
								} else {
									if v128 {
										(((v239 as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v0)] as u32));
										v247 = v202.wrapping_add(v22.wrapping_mul(4u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v247.wrapping_add(v198))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v0)] as u32));
										v254 = add_r(v199, splat(1u32 as u32));
										v255 = add_r(v200, splat(1u32 as u32));
										v257 = v202.wrapping_add(v22.wrapping_mul(7u32));
										v260 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v200)));
										{ let i = words1(v260); stj_u32(v0, splat(v198 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v265 = v202.wrapping_add(v22.wrapping_mul(6u32));
										v270 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v265.wrapping_add(v198))) as u64)));
										v271 = (((v270 as u64)) as *const u32).read_unaligned();
										(((v270 as u64)) as *mut u32).write_unaligned(((v271 | 1u32)));
										v275 = v202.wrapping_add(v22.wrapping_mul(8u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										(v302, v303, v304, v305, v306) = (v0, splat(1u32 as u32), v254, v255, v201);
										'l70: loop {
											v307 = any(&v302);
											if v307 {
												v310 = cgt_r(v303, splat(0u32 as u32));
												v311 = and_r(v302, v310);
												v312 = any(&v311);
												if v312 {
													'b79: {
														v316 = mul_r(splat(4u32 as u32), sub_r(v303, splat(1u32 as u32)));
														v319 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v316)));
														v322 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v319), 1);
														v323 = fla((fp as u64).wrapping_add(2304), 4);
														v633 = (fp as u64).wrapping_add(2304);
														v327 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(1u32 as u32)))));
														v329 = add64(splat64(v23 as u64), cat_w(v327, R([vdupq_n_u32(0); 1])));
														v330 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v327), 1);
														{ let v = v330; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v311, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v332 = fla((fp as u64).wrapping_add(2560), 4);
														v634 = (fp as u64).wrapping_add(2560);
														v336 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(2u32 as u32)))));
														v338 = add64(splat64(v23 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
														v339 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v336), 1);
														{ let v = v339; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v311, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v341 = fla((fp as u64).wrapping_add(2816), 4);
														v635 = (fp as u64).wrapping_add(2816);
														v345 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(3u32 as u32)))));
														v347 = add64(splat64(v23 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
														v348 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v345), 1);
														{ let v = v348; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v311, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v350 = i35816dd7d61d3134(cx, fp.wrapping_add(4608), v311, splat64(a0 as u64), v633, v634, v635);
														v351 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														{ let i = words1(v327); stj_u32(v311, v351, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v353 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														{ let i = words1(v336); stj_u32(v311, v353, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v355 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														{ let i = words1(v345); stj_u32(v311, v355, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v358 = cne_r(v350, splat(4294967295u32 as u32));
														v359 = and_r(v311, v358);
														v360 = any(&v359);
														if v360 {
															'b80: {
																v364 = ceq_r(v350, v322);
																v365 = and_r(v359, v364);
																v366 = any(&v365);
																if v366 {
																	v378 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																	v380 = add64(splat64(v23 as u64), cat_w(v378, R([vdupq_n_u32(0); 1])));
																	v381 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v365, v378), 1);
																	{ let i = words1(v378); stj_u32(v365, orr_r(v381, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															'b87: {
																v388 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v350)));
																v390 = add64(splat64(v23 as u64), cat_w(v388, R([vdupq_n_u32(0); 1])));
																v391 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v359, v388), 1);
																v393 = ceq_r(v391, splat(4294967295u32 as u32));
																v394 = and_r(v359, v393);
																v395 = bic_r(v359, v393);
																v396 = any(&v394);
																if v396 {
																	{ let i = words1(v388); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v401 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v350)));
																	{ let i = words1(v401); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v406 = bsl_r(v394, add_r(v304, splat(1u32 as u32)), v304);
																	v408 = bsl_r(v394, add_r(v305, splat(1u32 as u32)), v305);
																	v411 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v305)));
																	{ let i = words1(v411); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v417 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v419 = add64(splat64(v23 as u64), cat_w(v417, R([vdupq_n_u32(0); 1])));
																	v420 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v394, v417), 1);
																	{ let i = words1(v417); stj_u32(v394, orr_r(v420, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v423 = mul_r(splat(4u32 as u32), v303);
																	v426 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v423)));
																	{ let i = words1(v426); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v433 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(1u32 as u32)))));
																	{ let i = words1(v433); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v440 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(2u32 as u32)))));
																	{ let i = words1(v440); stj_u32(v394, splat(0u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v447 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(3u32 as u32)))));
																	{ let i = words1(v447); stj_u32(v394, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v452 = bsl_r(v394, add_r(v303, splat(1u32 as u32)), v303);
																	(v455, v456, v457) = (v408, v452, v406);
																	break 'b87;
																} else {
																	(v455, v456, v457) = (v305, v303, v304);
																	break 'b87;
																}
															}
															v458 = any(&v395);
															if v458 {
																'b103: {
																	v462 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v465 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v395, v462), 1);
																	v467 = cne_r(and_r(v465, splat(1u32 as u32)), splat(0u32 as u32));
																	v468 = v467;
																	v469 = and_r(v395, v468);
																	v470 = any(&v469);
																	if v470 {
																		v473 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v388), 1);
																		v476 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																		v479 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v476), 1);
																		v481 = bsl_r(v469, clt_r(v473, v479), v467);
																		v484 = v481;
																		break 'b103;
																	} else {
																		v484 = v467;
																		break 'b103;
																	}
																}
																v485 = v484;
																v486 = and_r(v395, v485);
																v487 = any(&v486);
																if v487 {
																	v491 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																	v493 = add64(splat64(v23 as u64), cat_w(v491, R([vdupq_n_u32(0); 1])));
																	v494 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v486, v388), 1);
																	{ let i = words1(v491); stj_u32(v486, v494, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																} else {
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																}
															} else {
																(v369, v370, v371, v372) = (v359, v455, v456, v457);
																break 'b79;
															}
														} else {
															(v369, v370, v371, v372) = (v3, v305, v303, v304);
															break 'b79;
														}
													}
													v373 = bic_r(v311, v369);
													v374 = any(&v373);
													if v374 {
														'b89: {
															v500 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
															v502 = add64(splat64(v23 as u64), cat_w(v500, R([vdupq_n_u32(0); 1])));
															v503 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v500), 1);
															v506 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v322)));
															v509 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v506), 1);
															v511 = ceq_r(v503, v509);
															v512 = and_r(v373, v511);
															v513 = any(&v512);
															if v513 {
																(v527, v528, v529, v530) = (v512, v370, v306, splat(0u32 as u32));
																'l88: loop {
																	'b100: {
																		v531 = sub_r(v528, splat(1u32 as u32));
																		v532 = bsl_r(v527, v531, v528);
																		v535 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v531)));
																		v538 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v535), 1);
																		v539 = bsl_r(v527, v538, v529);
																		v542 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v539)));
																		v544 = add64(splat64(v23 as u64), cat_w(v542, R([vdupq_n_u32(0); 1])));
																		v545 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v542), 1);
																		{ let i = words1(v542); stj_u32(v527, and_r(v545, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v553 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v202.wrapping_add(v22.wrapping_mul(5u32)) as u32), v539)));
																		{ let i = words1(v553); stj_u32(v527, v322, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v558 = bsl_r(v527, add_r(v530, splat(1u32 as u32)), v530);
																		v559 = any(&v527);
																		if v559 {
																			v567 = cne_r(v539, v322);
																			v568 = and_r(v527, v567);
																			v569 = any(&v568);
																			if v569 {
																				(v527, v528, v529, v530) = (v568, v532, v539, v558);
																				continue 'l88;
																			} else {
																				break 'b100;
																			}
																		} else {
																			break 'b100;
																		}
																	}
																	'b108: {
																		v561 = cgt_r(v558, splat(1u32 as u32));
																		v562 = v561;
																		v563 = bic_r(v512, v562);
																		v564 = any(&v563);
																		if v564 {
																			v576 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																			v579 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v563, v576), 1);
																			v582 = bsl_r(v563, cne_r(and_r(v579, splat(2u32 as u32)), splat(0u32 as u32)), v561);
																			v585 = v582;
																			break 'b108;
																		} else {
																			v585 = v561;
																			break 'b108;
																		}
																	}
																	v586 = v585;
																	v587 = and_r(v512, v586);
																	v588 = any(&v587);
																	if v588 {
																		v592 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																		v594 = add64(splat64(v23 as u64), cat_w(v592, R([vdupq_n_u32(0); 1])));
																		v595 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v587, v592), 1);
																		{ let i = words1(v592); stj_u32(v587, orr_r(v595, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	} else {
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	}
																}
															} else {
																(v518, v519) = (v370, v306);
																break 'b89;
															}
														}
														v521 = bsl_r(v373, sub_r(v371, splat(1u32 as u32)), v371);
														v523 = cgt_r(v521, splat(0u32 as u32));
														v524 = and_r(v373, v523);
														v525 = any(&v524);
														if v525 {
															v604 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), mul_r(splat(4u32 as u32), sub_r(v521, splat(1u32 as u32))))));
															v607 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v604), 1);
															v608 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v500), 1);
															v611 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v607)));
															v613 = add64(splat64(v23 as u64), cat_w(v611, R([vdupq_n_u32(0); 1])));
															v614 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v611), 1);
															v616 = clt_r(v608, v614);
															v617 = and_r(v524, v616);
															v618 = any(&v617);
															if v618 {
																v621 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v617, v500), 1);
																{ let i = words1(v611); stj_u32(v617, v621, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															} else {
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															}
														} else {
															(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
															continue 'l70;
														}
													} else {
														(v302, v303, v304, v305, v306) = (v311, v371, v372, v370, v306);
														continue 'l70;
													}
												} else {
													(v217, v218, v219) = (v304, v305, v306);
													break 'b55;
												}
											} else {
												(v217, v218, v219) = (v304, v305, v306);
												break 'b55;
											}
										}
									} else {
										(v217, v218, v219) = (v199, v200, v201);
										break 'b55;
									}
								}
							}
						}
					}
					if v128 {
						v625 = v198.wrapping_add(1u32);
						if v128 {
							if ((v625 < v22)) {
								(v198, v199, v200, v201) = (v625, v217, v218, v219);
								continue 'l43;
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
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i496eb23b1c14ddc7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]);
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v75 = i967bbf95e6d103a5(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v77 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v79 = cge_r(v77, splat(64u32 as u32));
			v80 = bic_r(v63, v79);
			v81 = v70;
			v83 = shlv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
			v88 = bsl_w(v63, bsl_w(v80, orr_r(v83, v75), v70), v62);
			v91 = v88;
			break 'b6;
		} else {
			v91 = v62;
			break 'b6;
		}
	}
	return v91;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49aa5550a421944c(cx: Cx) {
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
	ibb081607ea73f4b7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49bc3e6e37ab0873(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v9: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: i64;
	let mut v32: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v78: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0i64;
		v17 = (l64(a0)[first(&v2) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = add64(a0, splat64(176u64 as u64));
				v24 = lda_u64(v23, v2);
				v26 = eq64(v24, splat64(0u64 as u64));
				v27 = and_r(v2, v26);
				v28 = any(&v27);
				if v28 {
					if ((a1 == 0u32)) {
						v43 = lda_u64(add64(a0, splat64(264u64 as u64)), v27);
						(v37, v38) = (v27, v43);
						break 'b8;
					} else {
						v46 = lda_u64(add64(a0, splat64(272u64 as u64)), v27);
						(v37, v38) = (v27, v46);
						break 'b8;
					}
				} else {
					(v37, v38) = (v5, splat64(v9 as u64));
					break 'b8;
				}
			}
			v39 = bic_r(v2, v37);
			v40 = any(&v39);
			if v40 {
				'b13: {
					v48 = add64(a0, splat64(300u64 as u64));
					v49 = lda_u32(v48, v39);
					v51 = cne_r(v49, splat(4294967295u32 as u32));
					v52 = and_r(v39, v51);
					v53 = any(&v52);
					if v53 {
						v56 = lda_u64(v23, v52);
						v57 = lda_u32(v48, v52);
						v62 = lda_u64_o(add64(v56, cat_w(add_r(v57, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v52);
						v63 = bsl_w(v52, v62, v38);
						v64 = orr_r(v37, v52);
						(v67, v68) = (v64, v63);
						break 'b13;
					} else {
						(v67, v68) = (v37, v38);
						break 'b13;
					}
				}
				v69 = bic_r(v39, v67);
				v70 = any(&v69);
				if v70 {
					v72 = lda_u64(v23, v69);
					v74 = lda_u32(add64(a0, splat64(296u64 as u64)), v69);
					v76 = lda_u64(add64(a0, splat64(288u64 as u64)), v69);
					v78 = (4u32.wrapping_mul(a1) as u64);
					v82 = ia3d6463adae6f619(cx, fp.wrapping_add(1024), v69, v72, v74, and_r((lo::<1, 2>(shr64(v76, (v78 as u32) % 64))), splat(15u32 as u32)));
					v83 = bsl_w(v69, v82, v68);
					v32 = v83;
					break 'b5;
				} else {
					v32 = v68;
					break 'b5;
				}
			} else {
				v32 = v38;
				break 'b5;
			}
		} else {
			v30 = ibccc90ca85e88690(cx, fp.wrapping_add(0), v2, v17, a1);
			v32 = splat64(v30 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a163c4fa8848743(cx: Cx) {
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
	i0bcb5bfa5ffb9778(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `anti_rows_anti_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2f4ab3f89ac08c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v118: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(39424);
	i9698089b3dd3cd53(cx, fp.wrapping_add(22528), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = iaa5f307f01ec3341(cx, fp.wrapping_add(22528), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = id1ba8af78dbc54b1(cx, fp.wrapping_add(22528), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v69 as u64) as *const u8, (v121 as u64) as *mut u8, 32);
			v124 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i69bb0c54529c180e(cx, fp.wrapping_add(22528), v6, v51, v124);
			v126 = (fp as u64).wrapping_add(21000);
			v127 = (((v126 as u64)) as *const u64).read_unaligned();
			v129 = v125.wrapping_add(((v127 as u64)));
			v131 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i69bb0c54529c180e(cx, fp.wrapping_add(22528), v6, v51, v131);
			i8d758ae6928daa9b(cx, fp.wrapping_add(22528), v6, v51, v121, v129, v132, a30, a31, a27, a28);
			return ;
		}
	}
}

