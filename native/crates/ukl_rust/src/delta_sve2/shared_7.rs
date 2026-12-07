//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `po_search`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12b1b48131a6f46d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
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
							v67 = id9e5b48ea5cdc10c(cx, fp.wrapping_add(18944), v63, a0, a1, splat(v38 as u32));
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
						v126 = fla((fp as u64).wrapping_add(10496), 4);
						v656 = (fp as u64).wrapping_add(10496);
						{ let v: R<4> = a2; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v128 = fla((fp as u64).wrapping_add(10752), 4);
						v657 = (fp as u64).wrapping_add(10752);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v130 = fla((fp as u64).wrapping_add(11008), 4);
						v658 = (fp as u64).wrapping_add(11008);
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v132 = iffb0d963de03f236(cx, fp.wrapping_add(18944), v113, a0, a1, v656, v657, v658);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v160 = if516fa8b93fd6139(cx, fp.wrapping_add(18944), v138, a3, a4, v45, v159);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(a3, cat_w(v162, R([vdupq_n_u32(0); 2])));
							v165 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							sta_u64_o(v164, v138, v165);
							v169 = add64(a3, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v170 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							sta_u64_o(v169, v138, v170);
							v174 = add64(a3, cat_w(add_r(v162, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
							v175 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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
																			v266 = if4fb788d62a57205(cx, fp.wrapping_add(18944), v262, a0, a1, v252, v224);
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
																						v323 = if4fb788d62a57205(cx, fp.wrapping_add(18944), v315, a0, a1, v298, v224);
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
																					v336 = fla((fp as u64).wrapping_add(13824), 4);
																					v337 = iadd950f4a1f580bb(cx, fp.wrapping_add(18944), v333, a0, a1, v298, v224, v336);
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
																							v396 = if4fb788d62a57205(cx, fp.wrapping_add(18944), v385, a0, a1, v368, v224);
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
																								v414 = fla((fp as u64).wrapping_add(13824), 4);
																								v415 = iadd950f4a1f580bb(cx, fp.wrapping_add(18944), v410, a0, a1, v368, v224, v414);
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
																							v428 = fla((fp as u64).wrapping_add(14080), 48);
																							iea84f2ceebfca52b(cx, fp.wrapping_add(31744), v425, a0, a1, v368, v224, v428);
																							v431 = ld_u64(((fp as u64).wrapping_add(14080).wrapping_add(8u64)) as *const u8, iota(0), 48);
																							v433 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(44u64)) as *const u8, iota(0), 48);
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
																									v446 = fla((fp as u64).wrapping_add(17152), 4);
																									v660 = (fp as u64).wrapping_add(17152);
																									v447 = idfad16ebb613ddc1(cx, fp.wrapping_add(18944), v442, v428, v208, v220);
																									{ let v: R<4> = v447; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																									v449 = fla((fp as u64).wrapping_add(17408), 4);
																									v661 = (fp as u64).wrapping_add(17408);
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
																										v468 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(20480), v458, shr64(v465, (16u64 as u32) % 64), v466);
																										v469 = bsl_w(v458, v468, v456);
																										v472 = v469;
																										break 'b129;
																									} else {
																										v472 = v456;
																										break 'b129;
																									}
																								}
																								{ let v: R<4> = v472; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v474 = fla((fp as u64).wrapping_add(17664), 4);
																								v659 = (fp as u64).wrapping_add(17664);
																								{ let v: R<4> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v372), splat(63)))); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v478 = iffb0d963de03f236(cx, fp.wrapping_add(18944), v442, a0, a1, v659, v660, v661);
																								v480 = ceq_r(v478, R([vdupq_n_u32(0); 2]));
																								v481 = and_r(v442, v480);
																								v482 = bsl_r(v481, splat(if false { u32::MAX } else { 0 }), v439);
																								v483 = orr_r(v440, v481);
																								v484 = bic_r(v457, v483);
																								v485 = any(&v484);
																								if v485 {
																									v487 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v488 = if516fa8b93fd6139(cx, fp.wrapping_add(18944), v484, a3, a4, v45, v487);
																									v490 = add_r(a4, mul_r(splat(24u32 as u32), v488));
																									v491 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v493 = add64(a3, cat_w(v490, R([vdupq_n_u32(0); 2])));
																									v494 = lda_u64(v493, v484);
																									v496 = lt64(v491, v494);
																									v497 = and_r(v484, v496);
																									v498 = any(&v497);
																									if v498 {
																										v501 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v493, v497, v501);
																										v505 = add64(a3, cat_w(add_r(v490, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v506 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v505, v497, v506);
																										v510 = add64(a3, cat_w(add_r(v490, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v511 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12f2d1e5734122fa(cx: Cx) {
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
	i051118a460070260(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_ixplaces_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i130ac0f1c134a744(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v61: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(54272);
		i8700638f15d95730(cx, fp.wrapping_add(34304), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(37376);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(34304), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v2, a0, v23);
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v33 = (fp as u64).wrapping_add(25600);
		v34 = (fp as u64).wrapping_add(48128);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(34304), v2, v27, v10, v32, v33.wrapping_sub(v34));
		core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v38 = (((v28 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v61 = 0u32;
			break 'b3;
		} else {
			v44 = (fp as u64).wrapping_add(32256);
			v45 = (fp as u64).wrapping_add(44032);
			ibfb62eabf996964c(cx, fp.wrapping_add(34304), v2, v10, v44.wrapping_sub(v45));
			v48 = (((v44 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(33024);
			ibfb62eabf996964c(cx, fp.wrapping_add(34304), v2, v10, v49.wrapping_sub(v45));
			v53 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v54 = v48.wrapping_add(v53);
			core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v56 = (((v28 as u64)) as *const u64).read_unaligned();
			v58 = (((v56.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v59 = v54.wrapping_mul(v58);
			v61 = v59;
			break 'b3;
		}
	}
	return v61;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i137aa4ee84cb34cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = if4d177b29973b08b(cx, fp.wrapping_add(15872), v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `fx_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i138aa4c30255d865(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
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

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13919063264b4a44(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i8700638f15d95730(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13a02aa057404d53(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v24 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v24 as u64) as *mut u8, 176);
	v26 = v24.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v26 as u64) as *mut u8, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), [(v24.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), [(v26 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13b77bae45dcdda5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i7effba9ace8a84b9(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i7effba9ace8a84b9(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `enc_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14156d5688ff0321(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v73: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v235: R<2>;
	let mut v236: u32;
	let mut v81: R<2>;
	let mut v92: bool;
	let mut v237: bool;
	let mut v87: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v109: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v245: R<2>;
	let mut v256: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v251: u32;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v273: R<2>;
	let mut v274: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v264: R<2>;
	let mut v275: bool;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v270: u32;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v300: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v289: R<2>;
	let mut v309: R<2>;
	let mut v310: u32;
	let mut v153: bool;
	let mut v306: u32;
	let mut v311: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v339: R<2>;
	let mut v340: u32;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v321: R<4>;
	let mut v323: u64;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v341: bool;
	let mut v178: u32;
	let mut v336: u32;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: u32;
	let mut v361: R<2>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v343: R<2>;
	let mut v351: R<2>;
	let mut v371: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32_o(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32_o(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ia288e0eaed13e103(cx, fp.wrapping_add(11264), v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i30e5a7d3a877311f(cx, fp.wrapping_add(11264), v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words2(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words2(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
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
						v94 = add_r(v58, splat(0u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v94, 1, v66, v31);
						v98 = add_r(v58, splat(4u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v98, 1, v66, splat(a2 as u32));
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ia288e0eaed13e103(cx, fp.wrapping_add(11264), v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words2(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words2(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words2(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													ie0a866c069613db2(cx, fp.wrapping_add(11264), v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								ief9716c44b23a2d5(cx, fp.wrapping_add(11264), v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((fp as u64).wrapping_add(8448), 20);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					v200 = (fp as u64).wrapping_add(8448);
					v201 = (fp as u64).wrapping_add(20992);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(11264), v52, a0, v200.wrapping_sub(v201));
					break 'b15;
				} else {
					v205 = (fp as u64).wrapping_add(8448);
					v206 = (fp as u64).wrapping_add(20992);
					i617a369256cc3906(cx, fp.wrapping_add(11264), v52, v191, v205.wrapping_sub(v206));
					break 'b15;
				}
			}
			v211 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 20);
			v213 = cgt_r(v211, splat(1u32 as u32));
			v214 = bic_r(v52, v213);
			v215 = bsl_r(v214, splat(1u32 as u32), v211);
			v216 = ia288e0eaed13e103(cx, fp.wrapping_add(11264), v52, a3, 1u32, 112u32, 8u32);
			v217 = mul_r(splat(136u32 as u32), v35);
			v218 = i30e5a7d3a877311f(cx, fp.wrapping_add(11264), v52, a3, 1u32, v217, 8u32);
			v219 = mul_r(splat(200u32 as u32), v215);
			v220 = i30e5a7d3a877311f(cx, fp.wrapping_add(11264), v52, a3, 1u32, v219, 8u32);
			v221 = ceq_r(v216, splat(4294967295u32 as u32));
			v223 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v226 = orr_r(v223, ceq_r(v220, splat(4294967295u32 as u32)));
			v227 = and_r(v52, v226);
			v228 = bsl_r(v227, splat(4294967295u32 as u32), v51);
			v229 = orr_r(v50, v227);
			v230 = bic_r(v52, v229);
			v231 = any(&v230);
			if v231 {
				(v235, v236) = (v230, 0u32);
				'l23: loop {
					'b35: {
						v237 = any(&v235);
						if v237 {
							v240 = splat(if ((v236 < 112u32)) { u32::MAX } else { 0 });
							v241 = and_r(v235, v240);
							v242 = any(&v241);
							if v242 {
								v245 = add_r(v216, splat(v236 as u32));
								{ let i = words2(v245); stj_u32(v241, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v242 {
									v251 = v236.wrapping_add(4u32);
									(v235, v236) = (v241, v251);
									continue 'l23;
								} else {
									(v254, v255) = (v230, 0u32);
									break 'b35;
								}
							} else {
								(v254, v255) = (v230, 0u32);
								break 'b35;
							}
						} else {
							(v254, v255) = (v230, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v256 = any(&v254);
							if v256 {
								v259 = clt_r(splat(v255 as u32), v217);
								v260 = and_r(v254, v259);
								v261 = any(&v260);
								if v261 {
									v264 = add_r(v218, splat(v255 as u32));
									{ let i = words2(v264); stj_u32(v260, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v261 {
										v270 = v255.wrapping_add(4u32);
										(v254, v255) = (v260, v270);
										continue 'l35;
									} else {
										(v273, v274) = (v230, 0u32);
										break 'b47;
									}
								} else {
									(v273, v274) = (v230, 0u32);
									break 'b47;
								}
							} else {
								(v273, v274) = (v230, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v275 = any(&v273);
								if v275 {
									v295 = clt_r(splat(v274 as u32), v219);
									v296 = and_r(v273, v295);
									v297 = any(&v296);
									if v297 {
										v300 = add_r(v220, splat(v274 as u32));
										{ let i = words2(v300); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v297 {
											v306 = v274.wrapping_add(4u32);
											(v273, v274) = (v296, v306);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v278 = clt_r(v31, splat(8u32 as u32));
							v279 = bic_r(v230, v278);
							v280 = bsl_r(v279, splat(8u32 as u32), v31);
							v281 = add_r(v216, splat(0u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v281, 1, v230, v31);
							v285 = add_r(v216, splat(4u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v285, 1, v230, splat(a2 as u32));
							v289 = add_r(v216, splat(8u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v289, 1, v230, v280);
							(v309, v310) = (v230, 0u32);
							'l66: loop {
								'b78: {
									v311 = any(&v309);
									if v311 {
										v314 = clt_r(splat(v310 as u32), v280);
										v315 = and_r(v309, v314);
										v316 = any(&v315);
										if v316 {
											v321 = add64(add64(splat64(a1 as u64), cat_w(v216, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v323 = (2u32.wrapping_mul(v310) as u64);
											v324 = add64(v321, splat64(v323 as u64));
											v325 = lda_u64(v28, v315);
											v329 = lda_u8(add64(v325, splat64(((48u32.wrapping_add(v310) as u64)) as u64)), v315);
											{ let i = words2(v216); stj_u16(v315, v329, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v323 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v332 = bic_r(v315, v229);
											v333 = any(&v332);
											if v333 {
												v336 = v310.wrapping_add(1u32);
												(v309, v310) = (v332, v336);
												continue 'l66;
											} else {
												(v339, v340) = (v230, 0u32);
												break 'b78;
											}
										} else {
											(v339, v340) = (v230, 0u32);
											break 'b78;
										}
									} else {
										(v339, v340) = (v230, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v341 = any(&v339);
										if v341 {
											v354 = clt_r(splat(v340 as u32), v211);
											v355 = and_r(v339, v354);
											v356 = any(&v355);
											if v356 {
												v359 = v340.wrapping_mul(200u32);
												v361 = add_r(add_r(v220, splat(v359 as u32)), splat(0u32 as u32));
												v363 = add64(splat64(a1 as u64), cat_w(v361, R([vdupq_n_u32(0); 2])));
												v364 = lda_u64(v28, v355);
												v365 = i9ad522aaee75f25e(cx, fp.wrapping_add(11264), v355, v364, splat(v340 as u32));
												{ let i = words2(v361); stj_u32(v355, v365, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v367 = bic_r(v355, v229);
												v368 = any(&v367);
												if v368 {
													v371 = v340.wrapping_add(1u32);
													(v339, v340) = (v367, v371);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v343 = add_r(v216, splat(12u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v343, 1, v230, v211);
									ief9716c44b23a2d5(cx, fp.wrapping_add(11264), v230, a1, add_r(v216, splat(32u32 as u32)), v218, v31, 8u32);
									ief9716c44b23a2d5(cx, fp.wrapping_add(11264), v230, a1, add_r(v216, splat(40u32 as u32)), v220, v211, 8u32);
									v351 = bsl_r(v230, v216, v228);
									v198 = v351;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v228;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1486210fcfd32400(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i6095ad22454fe153(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i9c5f41e028bc8e44(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = idf4bcfb4962d0926(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14a34e53843ae97d(cx: Cx) {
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
	ib906143d965196f9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14bc65973b82b3c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v33 = iaa5081ff43ef57fb(cx, fp.wrapping_add(2048), v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i0dbd514d420220c9(cx, fp.wrapping_add(0), v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14c373e1d25cfc15(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v52: R<4>;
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
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v55);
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(58880);
				i6109f43b296b50a5(cx, fp.wrapping_add(38912), v98, v48, v63, v66, false, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(41984);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(38912), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v98, v48, v115);
				v117 = fla((fp as u64).wrapping_add(33792), 64);
				idb2a6a724b0b621b(cx, fp.wrapping_add(38912), v98, v101, v117, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15053b5b355539a4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v95, v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = i5a879667d8d69e86(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = ic9e80d9ec151418f(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v112, v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i152436f5af564a11(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i404760924692d30a(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i156e3c0338f069ab(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v156: u32;
	let mut v163: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v196: u32;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v192: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v327: u64;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<2>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v316: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(41984);
	i9c8e94a77e689ade(cx, fp.wrapping_add(25088), v13, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v13) & 7] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = ia215259217eebe44(cx, fp.wrapping_add(25088), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v126 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v125);
					v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v128);
					v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = (((v126.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v134 = 4u32.wrapping_add(v133);
					v135 = (((v81 as u64)) as *const u32).read_unaligned();
					(v138, v139, v140, v141, v142) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v143 = any(&v138);
							if v143 {
								v150 = splat(if ((v139 < v131)) { u32::MAX } else { 0 });
								v151 = and_r(v138, v150);
								v152 = any(&v151);
								if v152 {
									'b24: {
										v156 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v163 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v139).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v166 = splat(if ((v163.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v167 = and_r(v151, v166);
										v168 = bic_r(v151, v167);
										v169 = bic_r(v168, v119);
										v170 = any(&v169);
										if v170 {
											v173 = i919c6eb12be9d486(cx, fp.wrapping_add(25088), v169, v126, v129, v139, v135);
											if v173 {
												v184 = bsl_r(v169, add_r(v140, splat(((v163 & 268435455u32)) as u32)), v140);
												(v176, v177, v178) = (v184, v141, v142);
												break 'b24;
											} else {
												v188 = bsl_r(v169, add_r(v141, splat(((v163 & 268435455u32)) as u32)), v141);
												v190 = bsl_r(v169, add_r(v142, splat(1u32 as u32)), v142);
												(v176, v177, v178) = (v140, v188, v190);
												break 'b24;
											}
										} else {
											(v176, v177, v178) = (v140, v141, v142);
											break 'b24;
										}
									}
									v179 = bic_r(v151, v119);
									v180 = any(&v179);
									if v180 {
										v192 = v139.wrapping_add(1u32);
										(v138, v139, v140, v141, v142) = (v179, v192, v176, v177, v178);
										continue 'l12;
									} else {
										(v145, v146, v147) = (v177, v176, v178);
										break 'b17;
									}
								} else {
									(v145, v146, v147) = (v141, v140, v142);
									break 'b17;
								}
							} else {
								(v145, v146, v147) = (v141, v140, v142);
								break 'b17;
							}
						}
						if v121 {
							'b29: {
								v196 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v196 != 0u32)) {
									v207 = 0u32;
									break 'b29;
								} else {
									v202 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v203 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v202);
									v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v207 = v205;
									break 'b29;
								}
							}
							v208 = v78.wrapping_add(28u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v209);
							v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v213 = 4u32.wrapping_mul(v134);
							v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
							v219 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v120, v89, 4u32, v218);
							if ((!v219)) {
								return ;
							} else {
								if v121 {
									v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v146))), R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
									v229 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v120, v89, 7u32, v228);
									if ((!v229)) {
										return ;
									} else {
										if v121 {
											v236 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v237 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v236);
											ifa0920ca69be8d8c(cx, fp.wrapping_add(25088), v120, v126, v129, v237, v131, v135, 2u32);
											v240 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v241 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v240);
											v242 = (((v208 as u64)) as *const u32).read_unaligned();
											v243 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v242);
											v245 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v246 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v245);
											(v249, v250, v251, v252) = (v120, 0u32, splat(v212 as u32), splat(v207 as u32));
											'l38: loop {
												'b43: {
													v253 = any(&v249);
													if v253 {
														v259 = splat(if ((v250 < v131)) { u32::MAX } else { 0 });
														v260 = and_r(v249, v259);
														v261 = any(&v260);
														if v261 {
															'b50: {
																v264 = v129.wrapping_add(324u64);
																v265 = (((v264 as u64)) as *const u32).read_unaligned();
																v272 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v276 = and_r(v260, v275);
																v277 = bic_r(v260, v276);
																v278 = bic_r(v277, v119);
																v279 = any(&v278);
																if v279 {
																	v282 = i919c6eb12be9d486(cx, fp.wrapping_add(25088), v278, v126, v129, v250, v135);
																	if v282 {
																		v290 = (((v264 as u64)) as *const u32).read_unaligned();
																		v296 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v296 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v251))[last(&v278)] as u32));
																		v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																		(v285, v286) = (v301, v252);
																		break 'b50;
																	} else {
																		v303 = (((v264 as u64)) as *const u32).read_unaligned();
																		v309 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v309 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v252))[last(&v278)] as u32));
																		v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																		(v285, v286) = (v251, v314);
																		break 'b50;
																	}
																} else {
																	(v285, v286) = (v251, v252);
																	break 'b50;
																}
															}
															v287 = bic_r(v260, v119);
															v288 = any(&v287);
															if v288 {
																v316 = v250.wrapping_add(1u32);
																(v249, v250, v251, v252) = (v287, v316, v285, v286);
																continue 'l38;
															} else {
																(v255, v256) = (v286, v285);
																break 'b43;
															}
														} else {
															(v255, v256) = (v252, v251);
															break 'b43;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b43;
													}
												}
												if v121 {
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v120)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v120)] as u32));
													(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													v327 = v246.wrapping_add(336u64);
													v328 = cat_w(v147, R([vdupq_n_u32(0); 2]));
													v329 = (((v327 as u64)) as *const u64).read_unaligned();
													(((v327 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v329 as u64), v328))[last(&v120)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
		}
	}
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15a2b60fb5b96d1d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v5: R<2>;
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

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15af50fa3127a620(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32_o(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = ic0353306f49f35dc(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15cd18e2f38668d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

