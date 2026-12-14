//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_search`, called.
pub(super) unsafe extern "C" fn i78fd2601a9dd6e5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v19: bool;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v124: bool;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v105: u32;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v126: R<4>;
	let mut v656: u64;
	let mut v128: R<4>;
	let mut v657: u64;
	let mut v130: R<4>;
	let mut v658: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v156: u32;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v205: R<2>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v528: R<2>;
	let mut v533: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v237: bool;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v239: R<2>;
	let mut v525: R<2>;
	let mut v548: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v555: R<4>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v550: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v283: bool;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v285: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v577: bool;
	let mut v277: u32;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v584: R<4>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v579: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v611: R<4>;
	let mut v612: R<2>;
	let mut v613: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v355: bool;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v344: u32;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v622: u64;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v630: R<2>;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v635: R<2>;
	let mut v639: R<4>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v389: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v648: u32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v522: u32;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v428: R<4>;
	let mut v431: R<4>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v446: R<4>;
	let mut v660: u64;
	let mut v447: R<4>;
	let mut v449: R<4>;
	let mut v661: u64;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v472: R<4>;
	let mut v474: R<4>;
	let mut v659: u64;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v501: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v516: R<4>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	v31 = 0u64;
	v32 = 0u32;
	(v37, v38, v39, v40, v41) = (v6, 0u32, v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v42 = any(&v37);
			if v42 {
				v51 = lda_u32(add64(a1, splat64(52u64 as u64)), v37);
				v53 = clt_r(splat(v38 as u32), v51);
				v54 = and_r(v37, v53);
				v55 = any(&v54);
				if v55 {
					'b11: {
						v58 = (v38 as u64);
						v61 = ne64(and_r(shr64(a2, (v58 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
						v62 = v61;
						v63 = bic_r(v54, v62);
						v64 = any(&v63);
						if v64 {
							v67 = { let c0: R<2> = splat(v38 as u32); i3d784a9d3f163ac6(cx, fp.wrapping_add(20992), v63[0], v63[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
							v69 = bsl_r(v63, ceq_r(v67, R([vdupq_n_u32(0); 2])), v61);
							v72 = v69;
							break 'b11;
						} else {
							v72 = v61;
							break 'b11;
						}
					}
					'b20: {
						v73 = v72;
						v74 = and_r(v54, v73);
						v75 = bic_r(v54, v74);
						v76 = bic_r(v75, v39);
						v77 = any(&v76);
						if v77 {
							v80 = ceq_r(v40, splat(12u32 as u32));
							v81 = and_r(v76, v80);
							v82 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v41);
							v83 = orr_r(v39, v81);
							v84 = bic_r(v76, v74);
							v85 = bic_r(v84, v83);
							v86 = any(&v85);
							if v86 {
								v98 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v40), R([vdupq_n_u32(0); 2])));
								sta_u8(v98, v85, splat(((v38 as u8)) as u32));
								v102 = bsl_r(v85, add_r(v40, splat(1u32 as u32)), v40);
								(v89, v90, v91) = (v83, v102, v82);
								break 'b20;
							} else {
								(v89, v90, v91) = (v83, v40, v82);
								break 'b20;
							}
						} else {
							(v89, v90, v91) = (v39, v40, v41);
							break 'b20;
						}
					}
					v92 = bic_r(v54, v89);
					v93 = any(&v92);
					if v93 {
						v105 = v38.wrapping_add(1u32);
						(v37, v38, v39, v40, v41) = (v92, v105, v89, v90, v91);
						continue 'l1;
					} else {
						(v44, v45, v46) = (v89, v90, v91);
						break 'b6;
					}
				} else {
					(v44, v45, v46) = (v39, v40, v41);
					break 'b6;
				}
			} else {
				(v44, v45, v46) = (v39, v40, v41);
				break 'b6;
			}
		}
		'b14: {
			v47 = bic_r(v6, v44);
			v48 = any(&v47);
			if v48 {
				v109 = clt_r(v45, splat(2u32 as u32));
				v110 = and_r(v47, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v46);
				v112 = orr_r(v44, v110);
				v113 = bic_r(v47, v112);
				v114 = any(&v113);
				if v114 {
					v119 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v45.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
					(v122, v123) = (v113, 0u32);
					'l17: loop {
						'b27: {
							v124 = any(&v122);
							if v124 {
								v142 = clt_r(splat(v123 as u32), v119);
								v143 = and_r(v122, v142);
								v144 = any(&v143);
								if v144 {
									sta_u64(add64(a3, cat_w(add_r(a4, splat(24u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 2]))), v143, splat64(18446744073709551615u64 as u64));
									v152 = bic_r(v143, v112);
									v153 = any(&v152);
									if v153 {
										v156 = v123.wrapping_add(1u32);
										(v122, v123) = (v152, v156);
										continue 'l17;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v126 = fla((fp as u64).wrapping_add(12544), 4);
						v656 = (fp as u64).wrapping_add(12544);
						{ let v: R<4> = a2; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v128 = fla((fp as u64).wrapping_add(12800), 4);
						v657 = (fp as u64).wrapping_add(12800);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v130 = fla((fp as u64).wrapping_add(13056), 4);
						v658 = (fp as u64).wrapping_add(13056);
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v132 = i9a36289333ddd64f(cx, fp.wrapping_add(20992), v113[0], v113[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v656, v657, v658);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v160 = i06ceb710747c0e77(cx, fp.wrapping_add(20992), v138[0], v138[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v45[0], v45[1], v159[0], v159[1], v159[2], v159[3]);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(a3, cat_w(v162, R([vdupq_n_u32(0); 2])));
							v165 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							sta_u64_o(v164, v138, v165);
							v169 = add64(a3, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v170 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							sta_u64_o(v169, v138, v170);
							v174 = add64(a3, cat_w(add_r(v162, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
							v175 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							sta_u64_o(v174, v138, v175);
							v177 = add_r(a4, splat(98304u32 as u32));
							sta_u32_o(add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 2]))), v138, splat(4294967295u32 as u32));
							(v185, v186, v187, v188, v189, v190) = (v138, v160, v137, splat64(v31 as u64), splat(v32 as u32), v136);
							'l32: loop {
								'b37: {
									v191 = any(&v185);
									if v191 {
										v199 = clt_r(v186, v119);
										v200 = and_r(v185, v199);
										v201 = any(&v200);
										if v201 {
											'b43: {
												v205 = add_r(a4, mul_r(splat(24u32 as u32), v186));
												v208 = lda_u64(add64(a3, cat_w(v205, R([vdupq_n_u32(0); 2]))), v200);
												v210 = eq64(v208, splat64(18446744073709551615u64 as u64));
												v211 = and_r(v200, v210);
												v212 = bic_r(v200, v211);
												v213 = bic_r(v212, v187);
												v214 = any(&v213);
												if v214 {
													v220 = lda_u64(add64(a3, cat_w(add_r(v205, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v213);
													v224 = lda_u64(add64(a3, cat_w(add_r(v205, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v213);
													(v234, v235, v236) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v237 = any(&v234);
															if v237 {
																v242 = clt_r(splat(v235 as u32), v45);
																v243 = and_r(v234, v242);
																v244 = any(&v243);
																if v244 {
																	'b62: {
																		v251 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v235 as u32)), R([vdupq_n_u32(0); 2]))), v243);
																		v252 = v251;
																		v255 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32(-(((v235 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																		v260 = and_r(v255, eq64(and_r(shrv64(v224, and_r(lo::<2, 4>(cat_w(v251, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v261 = v260;
																		v262 = and_r(v243, v261);
																		v263 = any(&v262);
																		if v263 {
																			v266 = ie28a158fb11eab10(cx, fp.wrapping_add(20992), v262[0], v262[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v252[0], v252[1], v224[0], v224[1], v224[2], v224[3]);
																			v267 = bsl_r(v262, v266, v260);
																			v270 = v267;
																			break 'b62;
																		} else {
																			v270 = v260;
																			break 'b62;
																		}
																	}
																	v271 = v270;
																	v272 = and_r(v243, v271);
																	v273 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v236);
																	v274 = bic_r(v243, v187);
																	v275 = any(&v274);
																	if v275 {
																		v277 = v235.wrapping_add(1u32);
																		(v234, v235, v236) = (v274, v277, v273);
																		continue 'l42;
																	} else {
																		v239 = v273;
																		break 'b53;
																	}
																} else {
																	v239 = v236;
																	break 'b53;
																}
															} else {
																v239 = v236;
																break 'b53;
															}
														}
														(v280, v281, v282) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v283 = any(&v280);
																if v283 {
																	v288 = clt_r(splat(v281 as u32), v45);
																	v289 = and_r(v280, v288);
																	v290 = any(&v289);
																	if v290 {
																		'b84: {
																			v297 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v281 as u32)), R([vdupq_n_u32(0); 2]))), v289);
																			v298 = v297;
																			v301 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32(-(((v281 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																			v307 = orr_r(v301, ne64(and_r(shrv64(v224, and_r(lo::<2, 4>(cat_w(v297, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v308 = and_r(v289, v307);
																			v309 = bic_r(v289, v308);
																			v310 = bic_r(v309, v187);
																			v311 = any(&v310);
																			if v311 {
																				'b90: {
																					v314 = v239;
																					v315 = and_r(v310, v314);
																					v316 = any(&v315);
																					if v316 {
																						v323 = ie28a158fb11eab10(cx, fp.wrapping_add(20992), v315[0], v315[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v298[0], v298[1], v224[0], v224[1], v224[2], v224[3]);
																						v325 = bsl_r(v315, ceq_r(v323, R([vdupq_n_u32(0); 2])), v239);
																						v328 = v325;
																						break 'b90;
																					} else {
																						v328 = v239;
																						break 'b90;
																					}
																				}
																				v329 = v328;
																				v330 = and_r(v310, v329);
																				v331 = orr_r(v308, v330);
																				v332 = bic_r(v310, v331);
																				v333 = bic_r(v332, v187);
																				v334 = any(&v333);
																				if v334 {
																					v336 = fla((fp as u64).wrapping_add(15872), 4);
																					v337 = i5750f2fda983e0a6(cx, fp.wrapping_add(20992), v333[0], v333[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v298[0], v298[1], v224[0], v224[1], v224[2], v224[3], v336[0], v336[1], v336[2], v336[3]);
																					v339 = cne_r(v337, splat(0u32 as u32));
																					v340 = and_r(v333, v339);
																					v341 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v282);
																					v319 = v341;
																					break 'b84;
																				} else {
																					v319 = v282;
																					break 'b84;
																				}
																			} else {
																				v319 = v282;
																				break 'b84;
																			}
																		}
																		v320 = bic_r(v289, v187);
																		v321 = any(&v320);
																		if v321 {
																			v344 = v281.wrapping_add(1u32);
																			(v280, v281, v282) = (v320, v344, v319);
																			continue 'l58;
																		} else {
																			v285 = v319;
																			break 'b72;
																		}
																	} else {
																		v285 = v282;
																		break 'b72;
																	}
																} else {
																	v285 = v282;
																	break 'b72;
																}
															}
															if v214 {
																(v349, v350, v351, v352, v353, v354) = (v213, 0u32, v187, v188, v189, v190);
																'l85: loop {
																	v355 = any(&v349);
																	if v355 {
																		v358 = clt_r(splat(v350 as u32), v45);
																		v359 = and_r(v349, v358);
																		v360 = any(&v359);
																		if v360 {
																			'b108: {
																				v367 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v350 as u32)), R([vdupq_n_u32(0); 2]))), v359);
																				v368 = v367;
																				v371 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v186.0[r], vdupq_n_s32(-(((v350 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																				v372 = cat_w(v367, R([vdupq_n_u32(0); 2]));
																				v377 = orr_r(v371, ne64(and_r(shrv64(v224, and_r(lo::<2, 4>(v372), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v378 = and_r(v359, v377);
																				v379 = bic_r(v359, v378);
																				v380 = bic_r(v379, v351);
																				v381 = any(&v380);
																				if v381 {
																					'b111: {
																						v384 = v239;
																						v385 = and_r(v380, v384);
																						v386 = any(&v385);
																						if v386 {
																							v396 = ie28a158fb11eab10(cx, fp.wrapping_add(20992), v385[0], v385[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v368[0], v368[1], v224[0], v224[1], v224[2], v224[3]);
																							v398 = bsl_r(v385, ceq_r(v396, R([vdupq_n_u32(0); 2])), v239);
																							v401 = v398;
																							break 'b111;
																						} else {
																							v401 = v239;
																							break 'b111;
																						}
																					}
																					v402 = v401;
																					v403 = and_r(v380, v402);
																					v404 = orr_r(v378, v403);
																					v405 = bic_r(v380, v404);
																					v406 = bic_r(v405, v351);
																					v407 = any(&v406);
																					if v407 {
																						'b122: {
																							v409 = v285;
																							v410 = and_r(v406, v409);
																							v411 = any(&v410);
																							if v411 {
																								v414 = fla((fp as u64).wrapping_add(15872), 4);
																								v415 = i5750f2fda983e0a6(cx, fp.wrapping_add(20992), v410[0], v410[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v368[0], v368[1], v224[0], v224[1], v224[2], v224[3], v414[0], v414[1], v414[2], v414[3]);
																								v417 = bsl_r(v410, ceq_r(v415, splat(0u32 as u32)), v285);
																								v420 = v417;
																								break 'b122;
																							} else {
																								v420 = v285;
																								break 'b122;
																							}
																						}
																						v421 = v420;
																						v422 = and_r(v406, v421);
																						v423 = orr_r(v404, v422);
																						v424 = bic_r(v406, v423);
																						v425 = bic_r(v424, v351);
																						v426 = any(&v425);
																						if v426 {
																							v428 = fla((fp as u64).wrapping_add(16128), 48);
																							ic5883e199a9607a6(cx, fp.wrapping_add(35840), v425[0], v425[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v368[0], v368[1], v224[0], v224[1], v224[2], v224[3], v428[0], v428[1], v428[2], v428[3]);
																							v431 = ld_u64(((fp as u64).wrapping_add(16128).wrapping_add(8u64)) as *const u8, iota(0), 48);
																							v433 = ld_u32(((fp as u64).wrapping_add(16128).wrapping_add(44u64)) as *const u8, iota(0), 48);
																							v434 = bsl_w(v425, v431, v352);
																							v435 = bsl_r(v425, v433, v353);
																							v437 = ceq_r(v435, splat(0u32 as u32));
																							v438 = and_r(v425, v437);
																							v439 = bsl_r(v438, splat(if false { u32::MAX } else { 0 }), v354);
																							v440 = orr_r(v351, v438);
																							v441 = bic_r(v425, v423);
																							v442 = bic_r(v441, v440);
																							v443 = any(&v442);
																							if v443 {
																								'b129: {
																									v446 = fla((fp as u64).wrapping_add(19200), 4);
																									v660 = (fp as u64).wrapping_add(19200);
																									v447 = ib75bd64a34c586c6(cx, fp.wrapping_add(20992), v442[0], v442[1], v428[0], v428[1], v428[2], v428[3], v208[0], v208[1], v208[2], v208[3], v220[0], v220[1], v220[2], v220[3]);
																									{ let v: R<4> = v447; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																									v449 = fla((fp as u64).wrapping_add(19456), 4);
																									v661 = (fp as u64).wrapping_add(19456);
																									v450 = ge64(splat64(4294967295u64 as u64), v220);
																									v453 = and_r(v450, ge64(splat64(4294967295u64 as u64), v434));
																									v454 = and_r(v442, v453);
																									v456 = shr64(mul64(v220, v434), (16u64 as u32) % 64);
																									v457 = bic_r(v442, v423);
																									v458 = bic_r(v457, v454);
																									v459 = any(&v458);
																									if v459 {
																										v463 = ge64(v220, v434);
																										v464 = bic_r(v458, v463);
																										v465 = bsl_w(v464, v434, v220);
																										v466 = bsl_w(v464, v220, v434);
																										v468 = { let c0: R<4> = shr64(v465, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(22528), v458[0], v458[1], c0[0], c0[1], c0[2], c0[3], v466[0], v466[1], v466[2], v466[3]) };
																										v469 = bsl_w(v458, v468, v456);
																										v472 = v469;
																										break 'b129;
																									} else {
																										v472 = v456;
																										break 'b129;
																									}
																								}
																								{ let v: R<4> = v472; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v474 = fla((fp as u64).wrapping_add(19712), 4);
																								v659 = (fp as u64).wrapping_add(19712);
																								{ let v: R<4> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v372), splat(63)))); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v478 = i9a36289333ddd64f(cx, fp.wrapping_add(20992), v442[0], v442[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v659, v660, v661);
																								v480 = ceq_r(v478, R([vdupq_n_u32(0); 2]));
																								v481 = and_r(v442, v480);
																								v482 = bsl_r(v481, splat(if false { u32::MAX } else { 0 }), v439);
																								v483 = orr_r(v440, v481);
																								v484 = bic_r(v457, v483);
																								v485 = any(&v484);
																								if v485 {
																									v487 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v488 = i06ceb710747c0e77(cx, fp.wrapping_add(20992), v484[0], v484[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v45[0], v45[1], v487[0], v487[1], v487[2], v487[3]);
																									v490 = add_r(a4, mul_r(splat(24u32 as u32), v488));
																									v491 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v493 = add64(a3, cat_w(v490, R([vdupq_n_u32(0); 2])));
																									v494 = lda_u64(v493, v484);
																									v496 = lt64(v491, v494);
																									v497 = and_r(v484, v496);
																									v498 = any(&v497);
																									if v498 {
																										v501 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v493, v497, v501);
																										v505 = add64(a3, cat_w(add_r(v490, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v506 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v505, v497, v506);
																										v510 = add64(a3, cat_w(add_r(v490, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v511 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v510, v497, v511);
																										v516 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v488)), R([vdupq_n_u32(0); 2])));
																										sta_u32(v516, v497, orr_r(v186, splat(v350.wrapping_shl(16u32 as u32) as u32)));
																										(v389, v390, v391, v392) = (v483, v434, v435, v482);
																										break 'b108;
																									} else {
																										(v389, v390, v391, v392) = (v483, v434, v435, v482);
																										break 'b108;
																									}
																								} else {
																									(v389, v390, v391, v392) = (v483, v434, v435, v482);
																									break 'b108;
																								}
																							} else {
																								(v389, v390, v391, v392) = (v440, v434, v435, v439);
																								break 'b108;
																							}
																						} else {
																							(v389, v390, v391, v392) = (v351, v352, v353, v354);
																							break 'b108;
																						}
																					} else {
																						(v389, v390, v391, v392) = (v351, v352, v353, v354);
																						break 'b108;
																					}
																				} else {
																					(v389, v390, v391, v392) = (v351, v352, v353, v354);
																					break 'b108;
																				}
																			}
																			v393 = bic_r(v359, v389);
																			v394 = any(&v393);
																			if v394 {
																				v522 = v350.wrapping_add(1u32);
																				(v349, v350, v351, v352, v353, v354) = (v393, v522, v389, v390, v391, v392);
																				continue 'l85;
																			} else {
																				(v227, v228, v229, v230) = (v389, v390, v391, v392);
																				break 'b43;
																			}
																		} else {
																			(v227, v228, v229, v230) = (v351, v352, v353, v354);
																			break 'b43;
																		}
																	} else {
																		(v227, v228, v229, v230) = (v351, v352, v353, v354);
																		break 'b43;
																	}
																}
															} else {
																(v227, v228, v229, v230) = (v187, v188, v189, v190);
																break 'b43;
															}
														}
													}
												} else {
													(v227, v228, v229, v230) = (v187, v188, v189, v190);
													break 'b43;
												}
											}
											v231 = bic_r(v200, v227);
											v232 = any(&v231);
											if v232 {
												v525 = add_r(v186, splat(1u32 as u32));
												(v185, v186, v187, v188, v189, v190) = (v231, v525, v227, v228, v229, v230);
												continue 'l32;
											} else {
												(v193, v194) = (v227, v230);
												break 'b37;
											}
										} else {
											(v193, v194) = (v187, v190);
											break 'b37;
										}
									} else {
										(v193, v194) = (v187, v190);
										break 'b37;
									}
								}
								v195 = bic_r(v138, v193);
								v196 = any(&v195);
								if v196 {
									v528 = sub_r(v119, splat(1u32 as u32));
									v533 = lda_u64_o(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v528)), R([vdupq_n_u32(0); 2]))), v195);
									v535 = eq64(v533, splat64(18446744073709551615u64 as u64));
									v536 = and_r(v195, v535);
									v537 = bsl_r(v536, splat(if false { u32::MAX } else { 0 }), v194);
									v538 = orr_r(v193, v536);
									v539 = bic_r(v195, v538);
									v540 = any(&v539);
									if v540 {
										(v545, v546, v547) = (v539, v528, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v548 = any(&v545);
												if v548 {
													v555 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v546)), R([vdupq_n_u32(0); 2])));
													v556 = lda_u32(v555, v545);
													v558 = cne_r(v556, splat(4294967295u32 as u32));
													v559 = and_r(v545, v558);
													v560 = any(&v559);
													if v560 {
														v564 = bsl_r(v559, add_r(v547, splat(1u32 as u32)), v547);
														v565 = bic_r(v559, v538);
														v566 = any(&v565);
														if v566 {
															v569 = lda_u32(v555, v565);
															v570 = and_r(v569, splat(65535u32 as u32));
															(v545, v546, v547) = (v565, v570, v564);
															continue 'l50;
														} else {
															v550 = v564;
															break 'b61;
														}
													} else {
														v550 = v547;
														break 'b61;
													}
												} else {
													v550 = v547;
													break 'b61;
												}
											}
											(v573, v574, v575, v576) = (v539, v528, v550, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v577 = any(&v573);
													if v577 {
														v584 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v574)), R([vdupq_n_u32(0); 2])));
														v585 = lda_u32(v584, v573);
														v587 = cne_r(v585, splat(4294967295u32 as u32));
														v588 = and_r(v573, v587);
														v589 = any(&v588);
														if v589 {
															v592 = add_r(a4, splat(114688u32 as u32));
															v593 = lda_u32(v584, v588);
															v598 = lda_u8(add64(a3, cat_w(add_r(v592, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v593.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), R([vdupq_n_u32(0); 2]))), v588);
															v600 = bsl_r(v588, sub_r(v575, splat(1u32 as u32)), v575);
															v602 = lda_u32(add64(a1, splat64(56u64 as u64)), v588);
															sta_u8(add64(a5, cat_w(add_r(add_r(v602, splat(24u32 as u32)), v600), R([vdupq_n_u32(0); 2]))), v588, v598);
															v611 = bsl_w(v588, orr_r(v576, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v598, R([vdupq_n_u32(0); 2]))), splat(63)))), v576);
															v612 = bic_r(v588, v538);
															v613 = any(&v612);
															if v613 {
																v616 = lda_u32(v584, v612);
																v617 = and_r(v616, splat(65535u32 as u32));
																(v573, v574, v575, v576) = (v612, v617, v600, v611);
																continue 'l67;
															} else {
																v579 = v611;
																break 'b81;
															}
														} else {
															v579 = v576;
															break 'b81;
														}
													} else {
														v579 = v576;
														break 'b81;
													}
												}
												'b96: {
													if v540 {
														(v620, v621) = (0u32, v550);
														'l95: loop {
															'b105: {
																v622 = (v620 as u64);
																v626 = eq64(and_r(shr64(v579, (v622 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v627 = and_r(v539, v626);
																v628 = any(&v627);
																if v628 {
																	v635 = lda_u32(add64(a1, splat64(56u64 as u64)), v627);
																	v639 = add64(a5, cat_w(add_r(add_r(v635, splat(24u32 as u32)), v621), R([vdupq_n_u32(0); 2])));
																	sta_u8(v639, v627, splat(((v620 as u8)) as u32));
																	v643 = bsl_r(v627, add_r(v621, splat(1u32 as u32)), v621);
																	v646 = v643;
																	break 'b105;
																} else {
																	v646 = v621;
																	break 'b105;
																}
															}
															if v540 {
																v648 = v620.wrapping_add(1u32);
																if v540 {
																	if ((v648 < 64u32)) {
																		(v620, v621) = (v648, v646);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v630 = bsl_r(v539, splat(if true { u32::MAX } else { 0 }), v537);
												v117 = v630;
												break 'b14;
											}
										}
									} else {
										v117 = v537;
										break 'b14;
									}
								} else {
									v117 = v194;
									break 'b14;
								}
							}
						} else {
							v117 = v136;
							break 'b14;
						}
					}
				} else {
					v117 = v111;
					break 'b14;
				}
			} else {
				v117 = v46;
				break 'b14;
			}
		}
		return v117;
	}
}

/// `ch_item_cold_chain`, called.
pub(super) unsafe extern "C" fn i78fe3d707053b358(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v30: u32;
	let mut v49: u32;
	let mut v32: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v93: bool;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v124: u32;
	let mut v139: u32;
	let mut v142: u32;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v20 = 2560u32.wrapping_add(24u32.wrapping_mul(a2));
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		if ((a3 == 0u32)) {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v49 = v30;
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(1536);
			v36 = (((a0.wrapping_add(((v20.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(v36);
			v39 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
			v43 = (((a0.wrapping_add(((v20.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = v39.wrapping_add(184u32.wrapping_mul(v43));
			v46 = (((v32 as u64)) as *const u32).read_unaligned();
			if ((v46 == 0u32)) {
				v49 = 4294967295u32;
				break 'b3;
			} else {
				'b9: {
					v55 = (((a0.wrapping_add(((v20.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v56 = (((v32 as u64)) as *const u32).read_unaligned();
					v57 = ief9b8be2c3e0c308(cx, fp.wrapping_add(4608), v1[0], v1[1], a0, v45, v56);
					v58 = v55.wrapping_sub(v57);
					v59 = (((v32 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v59)) {
						(v62, v63, v64, v65, v66) = (0u32, 1u32, v58, v10, v18);
						'l8: loop {
							'b14: {
								v68 = v45.wrapping_add(184u32.wrapping_mul(v62));
								v72 = (((a0.wrapping_add(((v68.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
								v76 = (((a0.wrapping_add(((v68.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v72 > 0u32)) {
									if ((a3 == v63)) {
										v100 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23.wrapping_add(v64))) as u64))) as u64)) as *const u32).read_unaligned();
										v101 = orr_r(v65, v1);
										(v89, v90, v91, v92) = (v10, v63, v100, v101);
										break 'b14;
									} else {
										v103 = v63.wrapping_add(1u32);
										(v89, v90, v91, v92) = (v1, v103, v66, v65);
										break 'b14;
									}
								} else {
									(v89, v90, v91, v92) = (v1, v63, v66, v65);
									break 'b14;
								}
							}
							'b19: {
								v93 = any(&v89);
								if v93 {
									'b22: {
										if ((v76 > 0u32)) {
											if ((a3 == v90)) {
												v132 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23.wrapping_add(v64).wrapping_add(v72))) as u64))) as u64)) as *const u32).read_unaligned();
												v133 = if any(&v89) { v132 } else { v91 };
												v134 = orr_r(v92, v89);
												(v118, v119, v120, v121) = (v10, v134, v90, v133);
												break 'b22;
											} else {
												v137 = if any(&v89) { v90.wrapping_add(1u32) } else { v90 };
												(v118, v119, v120, v121) = (v89, v92, v137, v91);
												break 'b22;
											}
										} else {
											(v118, v119, v120, v121) = (v89, v92, v90, v91);
											break 'b22;
										}
									}
									v124 = if any(&v118) { v64.wrapping_add(v72.wrapping_add(v76)) } else { v64 };
									(v108, v109, v110, v111) = (v119, v120, v124, v121);
									break 'b19;
								} else {
									(v108, v109, v110, v111) = (v92, v90, v64, v91);
									break 'b19;
								}
							}
							v112 = bic_r(v1, v108);
							v113 = any(&v112);
							if v113 {
								v139 = v62.wrapping_add(1u32);
								if v113 {
									v142 = (((v32 as u64)) as *const u32).read_unaligned();
									if ((v139 < v142)) {
										(v62, v63, v64, v65, v66) = (v139, v109, v110, v108, v111);
										continue 'l8;
									} else {
										(v79, v80) = (v108, v111);
										break 'b9;
									}
								} else {
									(v79, v80) = (v108, v111);
									break 'b9;
								}
							} else {
								(v79, v80) = (v108, v111);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (v10, v18);
						break 'b9;
					}
				}
				v81 = bic_r(v1, v79);
				v82 = if any(&v81) { 4294967295u32 } else { v80 };
				v49 = v82;
				break 'b3;
			}
		}
	}
	return v49;
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe extern "C" fn i7910b57ca3589115(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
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
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe extern "C" fn i793c2d4b8fe4174f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v9: R<2>;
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
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u64;
	let mut v166: u32;
	let mut v170: u64;
	let mut v172: u64;
	let mut v178: u64;
	let mut v180: u32;
	let mut v184: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v9[0], v9[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v9) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v9[0], v9[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v9[0], v9[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = v82.wrapping_add(360u64);
			v84 = (((v83 as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v9, v104);
			v106 = bic_r(v9, v105);
			v107 = any(&v106);
			if v107 {
				v110 = cne_r(v97, splat(0u32 as u32));
				v111 = and_r(v106, v110);
				v112 = orr_r(v105, v111);
				v113 = bic_r(v106, v112);
				v114 = any(&v113);
				if v114 {
					'b14: {
						v117 = (fp as u64).wrapping_add(19968);
						v118 = (fp as u64).wrapping_add(58880);
						i5e64a34832f4e649(cx, fp.wrapping_add(38912), v113[0], v113[1], v56, v71, v74, true, v117.wrapping_sub(v118));
						v122 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v124 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v125 = v71.wrapping_add(4u64);
						v126 = (((v125 as u64)) as *const u32).read_unaligned();
						v127 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v113[0], v113[1], v56, v126);
						v128 = (fp as u64).wrapping_add(33792);
						v129 = (fp as u64).wrapping_add(41984);
						i155a4e818b410361(cx, fp.wrapping_add(38912), v113[0], v113[1], v127, v124, v128.wrapping_sub(v129));
						v133 = (((v128.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v134 = (((v125 as u64)) as *const u32).read_unaligned();
						v135 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v113[0], v113[1], v56, v134);
						v137 = (((v122.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v137 != 0u32)) {
							v141 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
							v143 = (((v141 as u64)) as *const u64).read_unaligned();
							{ let mut b = bits(&v113); if b != 0 { let a = [(v143.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v148 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v128 as u64) as *const u8, (v148 as u64) as *mut u8, 64);
						v150 = (((v148 as u64)) as *const u64).read_unaligned();
						v152 = (((v150.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v152 != 0u32)))) {
							i4c1cb38bea537ef3(cx, fp.wrapping_add(38912), v113[0], v113[1], v117, v135);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v160 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v161 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v113[0], v113[1], v56, v160);
						if4c5fef0a06b178b(cx, fp.wrapping_add(38912), v113[0], v113[1], v117, v128, v135, v161);
						core::ptr::copy((v128 as u64) as *const u8, (v148 as u64) as *mut u8, 64);
						v164 = (((v148 as u64)) as *const u64).read_unaligned();
						v166 = (((v164.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v166 != 0u32)))) {
							v170 = v82.wrapping_add(372u64);
							v172 = (((v135.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v170 as u64)) as *mut u32).write_unaligned(((v172 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v128 as u64) as *const u8, (v148 as u64) as *mut u8, 64);
					v178 = (((v148 as u64)) as *const u64).read_unaligned();
					v180 = (((v178.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v180 != 0u32)) {
						v184 = (((v133.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v83 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v184)));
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
	}
}

/// `cache_is_key`, called.
pub(super) unsafe extern "C" fn i795130e9bf784594(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `clif_tape_number`, called.
pub(super) unsafe extern "C" fn i79529806351f034e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5b4a10b163ba720a(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i3c94c3e0f3a96894(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_remove`, called.
pub(super) unsafe extern "C" fn i795484ed5f74268b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v46: R<2>;
	let mut v47: i64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v72: u64;
	let mut v77: u64;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v215: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v134: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v163: bool;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v166: i64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v205: u32;
	let mut v180: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u8;
	let mut v177: u64;
	let mut v178: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = ia0078430b1838a38(cx, fp.wrapping_add(4096), v9[0], v9[1], 0u64, 0u32, a1[0], a1[1], a1[2], a1[3]);
		v37 = lo::<2, 4>(shr64(v35, (56u64 as u32) % 64));
		v39 = orr_r(shl64(v35, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v41, v42, v43) = (v9, v39, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v44 = any(&v41);
				if v44 {
					v59 = eq64(and_r(v42, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v41, v59);
					v61 = any(&v60);
					if v61 {
						v65 = bsl_w(v60, shl64(v42, (1u64 as u32) % 64), v42);
						v67 = bsl_r(v60, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43) = (v60, v65, v67);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v46 = add_r(v43, splat(1u32 as u32));
			v47 = (v30 as i64);
			i468f5dd7e5b0ab72(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, v35[0], v35[1], v35[2], v35[3], v47.wrapping_neg());
			v50 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v50.wrapping_sub(v30));
			v53 = a0.wrapping_add(8u64);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			if ((v54 == 2u64)) {
				i86b596c8a12848dc(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, a1[0], a1[1], a1[2], a1[3], v30);
				return ;
			} else {
				v72 = (((v53 as u64)) as *const u64).read_unaligned();
				if ((v72 == 1u64)) {
					iec75c880819123d1(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, a1[0], a1[1], a1[2], a1[3], v30);
					return ;
				} else {
					v77 = (((v53 as u64)) as *const u64).read_unaligned();
					if ((v77 == 0u64)) {
						v80 = ie0cb7da97742e84e(cx, fp.wrapping_add(3072), v9[0], v9[1], a0, a1[0], a1[1], a1[2], a1[3], v47);
						v82 = ne64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v9, v82);
						v84 = bic_r(v9, v83);
						v85 = any(&v84);
						if v85 {
							'b25: {
								if v85 {
									v125 = 0u32;
									'l24: loop {
										v126 = a0.wrapping_add(80u64);
										(((v126.wrapping_add(((v125 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v85 {
											v134 = v125.wrapping_add(1u32);
											if v85 {
												if ((v134 < 256u32)) {
													v125 = v134;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v85 {
								v152 = a0.wrapping_add(16u64);
								v153 = (((v152 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v153)) {
									(v142, v143) = (v84, 0u32);
									'l36: loop {
										'b39: {
											v144 = a0.wrapping_add(1360u64);
											v147 = v144.wrapping_add((((v143 as u64)).wrapping_mul(16u64)));
											v149 = (((base_on(&v142, (v147.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v149 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v163 = any(&v142);
												if v163 {
													'b50: {
														v166 = (((v147.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v168 = if8af43e2f46016c2(cx, fp.wrapping_add(4096), v142[0], v142[1], 0u64, 0u32, ((v166 as u64)));
														v170 = (v168.wrapping_shr(56u64 as u32) as u32);
														v172 = (v168.wrapping_shl(8u64 as u32) | 128u64);
														if v163 {
															if ((((v172 & 9223372036854775808u64)) == 0u64)) {
																(v175, v176) = (v172, 0u32);
																'l53: loop {
																	v177 = v175.wrapping_shl(1u64 as u32);
																	v178 = v176.wrapping_add(1u32);
																	if v163 {
																		if ((((v177 & 9223372036854775808u64)) == 0u64)) {
																			(v175, v176) = (v177, v178);
																			continue 'l53;
																		} else {
																			v180 = v178;
																			break 'b50;
																		}
																	} else {
																		v180 = v178;
																		break 'b50;
																	}
																}
															} else {
																v180 = 0u32;
																break 'b50;
															}
														} else {
															v180 = 0u32;
															break 'b50;
														}
													}
													v181 = v180.wrapping_add(1u32);
													v182 = a0.wrapping_add(80u64);
													v184 = v182.wrapping_add(((v170 as u64)));
													v185 = (((v184 as u64)) as *const u8).read_unaligned();
													if ((v181 > ((v185 as u32)))) {
														(((v184 as u64)) as *mut u8).write_unaligned(((v181 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v159 = bic_r(v142, v83);
										v160 = any(&v159);
										if v160 {
											v205 = v143.wrapping_add(1u32);
											if v160 {
												v208 = (v205 as u64);
												v209 = (((v152 as u64)) as *const u64).read_unaligned();
												if ((v208 < v209)) {
													(v142, v143) = (v159, v205);
													continue 'l36;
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
					} else {
						v87 = mul_r(v37, splat(32u32 as u32));
						v89 = clt_r(v46, splat(32u32 as u32));
						v90 = bic_r(v9, v89);
						v91 = bsl_r(v90, splat(32u32 as u32), v46);
						v93 = sub_r(add_r(v87, v91), splat(1u32 as u32));
						v94 = a0.wrapping_add(51536u64);
						v97 = add64(splat64(v94 as u64), mul64(cat_w(v93, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v98 = ld_u32((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v9, v93), 4);
						v99 = (v30 as u32);
						v101 = cgt_r(v98, splat(v99 as u32));
						v102 = and_r(v9, v101);
						v103 = bic_r(v9, v101);
						v104 = ld_u32(base_on(&v102, 0u64.wrapping_add((v94 as u64))), ix_on(v102, v93), 4);
						{ let i = words2(v93); stj_u32(v9, bsl_r(v103, splat(0u32 as u32), sub_r(v104, splat(v99 as u32))), |j| ((0u64.wrapping_add((v94 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v108 = ld_u32((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v9, v93), 4);
						v109 = ceq_r(v108, splat(0u32 as u32));
						v110 = v109;
						v111 = and_r(v9, v110);
						v112 = a0.wrapping_add(80u64);
						v114 = add64(splat64(v112 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
						v115 = ld_u8(base_on(&v111, 0u64.wrapping_add((v112 as u64))), ix_on(v111, v37), 1);
						v119 = and_r(v109, cge_r(v91, v115));
						v120 = and_r(v9, v119);
						v121 = any(&v120);
						if v121 {
							v215 = i0a3bf9d667bf2917(cx, fp.wrapping_add(3072), v120[0], v120[1], a0, v37[0], v37[1]);
							{ let i = words2(v37); stj_u8(v120, v215, |j| ((0u64.wrapping_add((v112 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `rel_end`, called.
pub(super) unsafe extern "C" fn i7979ce97031ebdec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = idba2a47d9283e500(cx, fp.wrapping_add(0), v2[0], v2[1], v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `merge_pscan_items_n`, called.
pub(super) unsafe extern "C" fn i79aa208a12f96133(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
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
	let mut v34: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i5e64a34832f4e649(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v2[0], v2[1], v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v34 = 0u32;
			break 'b3;
		} else {
			v34 = 1u32;
			break 'b3;
		}
	}
	return v34;
}

/// `wv_hole`, called.
pub(super) unsafe extern "C" fn i79ba0717e1325144(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 2])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words2(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
						continue 'l3;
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
}

/// `wv_xsame`, called.
pub(super) unsafe extern "C" fn i79c2335f5ac114be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10_0: uint32x4_t, a10_1: uint32x4_t, a11_0: uint32x4_t, a11_1: uint32x4_t, a12: u32, a13: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a10 = R([a10_0, a10_1]);
	let a11 = R([a11_0, a11_1]);
	let mut v3: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v55: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v62: R<2>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v81: u32;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v63: R<2>;
	let mut v94: u32;
	'b4: {
		v3 = k;
		v23 = fla((fp as u64).wrapping_add(10496), 24);
		v24 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a4 as u64); let c2: R<4> = splat64(a6 as u64); ibba151815624a266(cx, fp.wrapping_add(12800), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a11[0], a11[1], a12, a13, v23[0], v23[1], v23[2], v23[3]) };
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 2]));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v28 = fla((fp as u64).wrapping_add(10512), 24);
		v29 = ld_u32(((fp as u64).wrapping_add(10512)) as *const u8, iota(0), 24);
		v31 = orr_r(v25, cne_r(v29, a10));
		v32 = v31;
		v33 = bic_r(v3, v32);
		v34 = fla((fp as u64).wrapping_add(10500), 24);
		v35 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 24);
		v38 = orr_r(v31, cne_r(v35, a9));
		v39 = and_r(v3, v38);
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			v44 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v44 as u32), a11), splat(0u32 as u32))));
			v51 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v40, v48), 1);
			v52 = if74594e327578f6f(cx, fp.wrapping_add(12800), v40[0], v40[1], a1, v51[0], v51[1], a12);
			(v57, v58, v59) = (v40, 0u32, splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v60 = any(&v57);
					if v60 {
						v67 = and_r(clt_r(splat(v58 as u32), a9), v59);
						v68 = and_r(v57, v67);
						v69 = any(&v68);
						if v69 {
							v72 = (fp as u64).wrapping_add(22272);
							v73 = (fp as u64).wrapping_add(59904);
							v74 = v72.wrapping_sub(v73);
							icdb71bb85820b513(cx, fp.wrapping_add(32256), v68[0], v68[1], a0, a1, a2, a3, a4, a5, a6, v74);
							v76 = fla((fp as u64).wrapping_add(22272), 296);
							v77 = (l64(v76)[first(&v68) & 7] as u64);
							core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 296);
							v81 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)));
							v83 = { let c0: R<2> = add_r(a8, splat(v81 as u32)); ieba1eaf9c32e3ef1(cx, fp.wrapping_add(32256), v68[0], v68[1], v72, a7[0], a7[1], c0[0], c0[1]) };
							icdb71bb85820b513(cx, fp.wrapping_add(32256), v68[0], v68[1], a0, a1, a2, a3, a4, a5, a6, v74);
							core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 296);
							v87 = { let c0: R<2> = add_r(v52, splat(v81 as u32)); ieba1eaf9c32e3ef1(cx, fp.wrapping_add(32256), v68[0], v68[1], v72, a11[0], a11[1], c0[0], c0[1]) };
							v89 = bsl_r(v68, eq64(v83, v87), v59);
							v90 = bic_r(v68, v39);
							v91 = any(&v90);
							if v91 {
								v94 = v58.wrapping_add(1u32);
								(v57, v58, v59) = (v90, v94, v89);
								continue 'l3;
							} else {
								v62 = v89;
								break 'b9;
							}
						} else {
							v62 = v59;
							break 'b9;
						}
					} else {
						v62 = v59;
						break 'b9;
					}
				}
				v63 = bsl_r(v40, v62, splat(if false { u32::MAX } else { 0 }));
				v55 = v63;
				break 'b4;
			}
		} else {
			v55 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v55;
}

/// `cache_commit_commit_inner`, called.
pub(super) unsafe extern "C" fn i79ec25132418161c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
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
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37888);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20992), v8[0], v8[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v8) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v8[0], v8[1], a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v8[0], v8[1], v57);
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
			v99 = and_r(v8, v98);
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				v104 = cne_r(v91, splat(0u32 as u32));
				v105 = and_r(v100, v104);
				v106 = orr_r(v99, v105);
				v107 = bic_r(v100, v106);
				v108 = any(&v107);
				if v108 {
					v112 = (((v65.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v113 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v107[0], v107[1], v50, v112);
					v114 = v113.wrapping_add(328u64);
					v115 = (((v68 as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v115);
					(((v113.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

/// `wv_present`, called.
pub(super) unsafe extern "C" fn i79f5e5b98a8ce6a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v3: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: bool;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v72: bool;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v105: u64;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v113: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v167: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	'b3: {
		v3 = k;
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a2 as u64)) as *const u64).read_unaligned();
		v41 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v45), 1);
		v49 = sub_r(v48, splat(1u32 as u32));
		v50 = i9176daa2b2179cbc(cx, fp.wrapping_add(14848), v3[0], v3[1], a0, a1, a3[0], a3[1], a5[0], a5[1], a6[0], a6[1], v49[0], v49[1]);
		v51 = (v30 == 4u32);
		if v51 {
			v53 = (v32 == 1u32);
			v56 = v53;
			break 'b3;
		} else {
			v56 = v51;
			break 'b3;
		}
	}
	'b6: {
		if v56 {
			v59 = lt64s(splat64(((v34 as i64)) as u64), v50);
			v62 = v59;
			break 'b6;
		} else {
			v62 = splat(if v56 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v63 = v62;
		v64 = and_r(v3, v63);
		v65 = bic_r(v3, v64);
		v66 = any(&v65);
		if v66 {
			'b12: {
				if v51 {
					v72 = (v32 == 1u32);
					v75 = v72;
					break 'b12;
				} else {
					v75 = v51;
					break 'b12;
				}
			}
			'b15: {
				if v75 {
					v78 = eq64(v50, splat64(((v34 as i64)) as u64));
					v81 = v78;
					break 'b15;
				} else {
					v81 = splat(if v75 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v83, v84) = (v65, 0u32);
			'l16: loop {
				'b21: {
					v85 = any(&v83);
					if v85 {
						v98 = clt_r(splat(v84 as u32), v49);
						v99 = and_r(v83, v98);
						v100 = any(&v99);
						if v100 {
							v103 = fla((fp as u64).wrapping_add(9728), 128);
							v105 = ((v84 as u64)).wrapping_mul(8u64);
							v106 = add64(v103, splat64(v105 as u64));
							v107 = i61dc86e3e28ed613(cx, fp.wrapping_add(14848), v99[0], v99[1], a0, a1, a3[0], a3[1], a5[0], a5[1], a6[0], a6[1], v84);
							stj_u64(v99, v107, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v105 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v109 = bic_r(v99, v64);
							v110 = any(&v109);
							if v110 {
								v113 = v84.wrapping_add(1u32);
								(v83, v84) = (v109, v113);
								continue 'l16;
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
				v87 = fla((fp as u64).wrapping_add(9728), 128);
				v88 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a2 as u64); i458c6c089a9f92f0(cx, fp.wrapping_add(14848), v65[0], v65[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a4[0], a4[1], v87[0], v87[1], v87[2], v87[3], v49[0], v49[1]) };
				v90 = ceq_r(v88, splat(0u32 as u32));
				v91 = and_r(v65, v90);
				v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v93 = orr_r(v64, v91);
				v94 = bic_r(v65, v93);
				v95 = any(&v94);
				if v95 {
					v118 = cne_r(and_r(v88, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v119 = and_r(v94, v118);
					v121 = bsl_r(v119, ceq_r(v81, R([vdupq_n_u32(0); 2])), v92);
					v122 = orr_r(v93, v119);
					v123 = bic_r(v94, v122);
					v124 = any(&v123);
					if v124 {
						'b30: {
							v128 = sub_r(and_r(v88, splat(268435455u32 as u32)), splat(1u32 as u32));
							v129 = a7;
							v130 = and_r(v123, v129);
							v131 = any(&v130);
							if v131 {
								v135 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v138 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v130, v135), 1);
								v140 = bsl_r(v130, cge_r(v128, v138), a7);
								v143 = v140;
								break 'b30;
							} else {
								v143 = a7;
								break 'b30;
							}
						}
						'b33: {
							v144 = v143;
							v145 = and_r(v123, v144);
							v146 = any(&v145);
							if v146 {
								v150 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v153 = ldg_u32_o((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v145, v150), 1);
								v155 = bsl_r(v145, clt_r(v128, v153), v143);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v143;
								break 'b33;
							}
						}
						'b38: {
							v159 = v158;
							v160 = and_r(v123, v159);
							v161 = any(&v160);
							if v161 {
								'b39: {
									v163 = (v30 == 2u32);
									if v163 {
										v170 = bsl_r(v160, splat(if ((v32 == 1u32)) { u32::MAX } else { 0 }), splat(if v163 { u32::MAX } else { 0 }));
										v173 = v170;
										break 'b39;
									} else {
										v173 = splat(if v163 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v175 = and_r(v173, splat(if ((v38 != 0u32)) { u32::MAX } else { 0 }));
									v176 = v175;
									v177 = bic_r(v160, v176);
									v178 = any(&v177);
									if v178 {
										v180 = add_r(splat(v41 as u32), a4);
										v184 = ldg_u32_o((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v177, v180), 4);
										v185 = if29bf7ac1a461212(cx, fp.wrapping_add(23040), v177[0], v177[1], a0, v184[0], v184[1]);
										v187 = lda_u64_o(add64(v185, splat64(600u64 as u64)), v177);
										v193 = lda_u32_o(add64(v185, add64(v187, mul64(splat64(4u64 as u64), cat_w(v128, R([vdupq_n_u32(0); 2]))))), v177);
										v195 = bsl_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v193.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v175);
										v198 = v195;
										break 'b42;
									} else {
										v198 = v175;
										break 'b42;
									}
								}
								v199 = bsl_r(v160, v198, v158);
								v166 = v199;
								break 'b38;
							} else {
								v166 = v158;
								break 'b38;
							}
						}
						v167 = bsl_r(v123, v166, v121);
						v70 = v167;
						break 'b11;
					} else {
						v70 = v121;
						break 'b11;
					}
				} else {
					v70 = v92;
					break 'b11;
				}
			}
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v70;
}

/// `runs_get`, called.
pub(super) unsafe extern "C" fn i7a48aae16f2fc846(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v27: R<4>;
	let mut v37: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v18 as u32)) != 0u32)) {
			v27 = lda_u64_o(add64(splat64(a0 as u64), add64(splat64(v14 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v0);
			v37 = v27;
			break 'b3;
		} else {
			v34 = lda_u32_o(add64(splat64(a0 as u64), add64(splat64(v14 as u64), mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v0);
			v35 = sx64(v34);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn i7a5619d6731fdf73(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<2, 4>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<2, 4>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = { let c0: R<2> = add_r(v75, splat(40u32 as u32)); i9f5028923452c466(cx, fp.wrapping_add(8704), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v123[0], v123[1], a3[0], a3[1]) };
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = { let c0: R<2> = splat(a1.wrapping_add(40u32) as u32); i9f5028923452c466(cx, fp.wrapping_add(8704), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v133[0], v133[1], a3[0], a3[1]) };
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = i295c02ac955b880b(cx, fp.wrapping_add(0), v3[0], v3[1], v17, a1, a2[0], a2[1], a3[0], a3[1], a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wave_head_clear_items`'s chunk of every lane.
pub(super) unsafe fn i7a9444e2a9234072(cx: Cx) {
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
	ia22ca794e51f3fed(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

