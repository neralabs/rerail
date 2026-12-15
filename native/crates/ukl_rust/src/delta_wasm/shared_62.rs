//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_search`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib08d73bac32f38b7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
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
							v67 = ifb1bb7b2351f4d7a(cx, fp.wrapping_add(20992), v63, a0, a1, splat(v38 as u32));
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
						v132 = if20a74173a2525b4(cx, fp.wrapping_add(20992), v113, a0, a1, v656, v657, v658);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v160 = i448f94437cee4c97(cx, fp.wrapping_add(20992), v138, a3, a4, v45, v159);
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
																			v266 = i7ed8ac80279927b2(cx, fp.wrapping_add(20992), v262, a0, a1, v252, v224);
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
																						v323 = i7ed8ac80279927b2(cx, fp.wrapping_add(20992), v315, a0, a1, v298, v224);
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
																					v337 = ic5464bd4619416a3(cx, fp.wrapping_add(20992), v333, a0, a1, v298, v224, v336);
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
																							v396 = i7ed8ac80279927b2(cx, fp.wrapping_add(20992), v385, a0, a1, v368, v224);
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
																								v415 = ic5464bd4619416a3(cx, fp.wrapping_add(20992), v410, a0, a1, v368, v224, v414);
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
																							i2a84ce1f18df4e12(cx, fp.wrapping_add(35840), v425, a0, a1, v368, v224, v428);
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
																									v447 = i3e12d41fd0e284d5(cx, fp.wrapping_add(20992), v442, v428, v208, v220);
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
																										v468 = icbb9f74aa9893f90(cx, fp.wrapping_add(22528), v458, shr64(v465, (16u64 as u32) % 64), v466);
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
																								v478 = if20a74173a2525b4(cx, fp.wrapping_add(20992), v442, a0, a1, v659, v660, v661);
																								v480 = ceq_r(v478, R([vdupq_n_u32(0); 2]));
																								v481 = and_r(v442, v480);
																								v482 = bsl_r(v481, splat(if false { u32::MAX } else { 0 }), v439);
																								v483 = orr_r(v440, v481);
																								v484 = bic_r(v457, v483);
																								v485 = any(&v484);
																								if v485 {
																									v487 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v488 = i448f94437cee4c97(cx, fp.wrapping_add(20992), v484, a3, a4, v45, v487);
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

/// `wv_xany`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0b2f78ac459fb93(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v21 = add_r(a2, splat(4u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v21), 1);
		v25 = ib9c49b678a185de4(cx, fp.wrapping_add(36352), v3, v16, v24);
		v27 = ceq_r(v25, splat(4294967295u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v33 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v33 as u32), a1), splat(2u32 as u32))));
			v40 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v29, v37), 1);
			v42 = i499d16a1fa64d498(cx, fp.wrapping_add(36352), v29, a0, a1, v25, a3, v40);
			v44 = ceq_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v29, v44);
			v46 = orr_r(v28, v45);
			v47 = bic_r(v29, v46);
			v48 = any(&v47);
			if v48 {
				v53 = fla((fp as u64).wrapping_add(10752), 384);
				v54 = fla((fp as u64).wrapping_add(23040), 384);
				v55 = (fp as u64).wrapping_add(23040);
				v56 = (fp as u64).wrapping_add(72704);
				i2a9d60733cd8a800(cx, fp.wrapping_add(36352), v47, a0, a1, a2, v25, v42, v55.wrapping_sub(v56));
				cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(23040), &v47, 384);
				v60 = ib12153af08d061e4(cx, fp.wrapping_add(36352), v47, v53);
				(v63, v64, v65, v66) = (v47, v60, splat(if false { u32::MAX } else { 0 }), v46);
				'l6: loop {
					'b11: {
						v67 = any(&v63);
						if v67 {
							v75 = cne_r(v64, splat(4294967295u32 as u32));
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								v80 = ic77ede918cccaea0(cx, fp.wrapping_add(47616), v76, a0, a1, a2, v25, v42, v64, splat(4294967295u32 as u32));
								v81 = v80;
								v82 = and_r(v76, v81);
								v83 = bsl_r(v82, splat(if true { u32::MAX } else { 0 }), v65);
								v84 = orr_r(v66, v82);
								v85 = bic_r(v76, v84);
								v86 = any(&v85);
								if v86 {
									v89 = ib12153af08d061e4(cx, fp.wrapping_add(36352), v85, v53);
									(v63, v64, v65, v66) = (v85, v89, v83, v84);
									continue 'l6;
								} else {
									(v69, v70) = (v84, v83);
									break 'b11;
								}
							} else {
								(v69, v70) = (v66, v65);
								break 'b11;
							}
						} else {
							(v69, v70) = (v66, v65);
							break 'b11;
						}
					}
					v71 = bic_r(v47, v69);
					v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v70);
					v51 = v72;
					break 'b5;
				}
			} else {
				v51 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v51;
}

/// `wn_claim`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0b8aef7544e1f94(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v23: bool;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v55: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v101: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v146: u32;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v119: u64;
	let mut v154: u64;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v127: u32;
	let mut v132: u32;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	'b3: {
		v1 = k;
		v149 = fla((fp as u64).wrapping_add(0), 4);
		v150 = (fp as u64).wrapping_add(0);
		v151 = a3.wrapping_sub(v150);
		v152 = add64(v149, splat64(v151 as u64));
		v7 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v23 = (a1 == 0u32);
		if v23 {
			v27 = 4u32;
			break 'b3;
		} else {
			v27 = 16u32;
			break 'b3;
		}
	}
	'b6: {
		v31 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v27) as u64)) as u64)), v1);
		v32 = sub_r(v31, splat(1u32 as u32));
		if v23 {
			v36 = 28u32;
			break 'b6;
		} else {
			v36 = 32u32;
			break 'b6;
		}
	}
	v40 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v36) as u64)) as u64)), v1);
	v41 = add_r(splat(384u32 as u32), v40);
	v42 = i4552741885392ea9(cx, fp.wrapping_add(4096), v1, a0, a1);
	v43 = i5e96a6dad890bc9d(cx, fp.wrapping_add(4096), v1, a2, a3, a4);
	v44 = and_r(v43, v32);
	(v46, v47, v48, v49, v50) = (v1, 0u32, v44, v7, splat(v15 as u32));
	'l7: loop {
		'b12: {
			v51 = any(&v46);
			if v51 {
				v59 = cle_r(splat(v47 as u32), v32);
				v60 = and_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					'b15: {
						v65 = add_r(v41, mul_r(v48, v42));
						v67 = add64(a0, cat_w(v65, R([vdupq_n_u32(0); 2])));
						v68 = { let mut b = bits(&v60); let mut o = [0; 8]; if b != 0 { let a = l64(v67);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v69 = ceq_r(v68, splat(0u32 as u32));
						v70 = v69;
						v71 = and_r(v60, v70);
						v72 = any(&v71);
						if v72 {
							v75 = { let mut b = bits(&v71); let mut o = [0; 8]; if b != 0 { let a = l64(v67); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							v77 = bsl_r(v71, ceq_r(v75, splat(0u32 as u32)), v69);
							v80 = v77;
							break 'b15;
						} else {
							v80 = v69;
							break 'b15;
						}
					}
					'b19: {
						v81 = v80;
						v82 = and_r(v60, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(add64(a0, cat_w(add_r(v65, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v82, a2);
							(v99, v100) = (v82, 0u32);
							'l18: loop {
								'b26: {
									v101 = any(&v99);
									if v101 {
										v108 = clt_r(splat(v100 as u32), a4);
										v109 = and_r(v99, v108);
										v110 = any(&v109);
										if v110 {
											v113 = add_r(v65, splat(8u32 as u32));
											v117 = add64(a0, cat_w(add_r(v113, splat(8u32.wrapping_mul(v100) as u32)), R([vdupq_n_u32(0); 2])));
											v119 = ((v100 as u64)).wrapping_mul(8u64);
											v154 = v119.wrapping_shl(5u64 as u32);
											v121 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v151 as u64)).wrapping_add((v154 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v151 as u64)).wrapping_add((v154 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											sta_u64(v117, v109, v121);
											v123 = bic_r(v109, v49);
											v124 = any(&v123);
											if v124 {
												v127 = v100.wrapping_add(1u32);
												(v99, v100) = (v123, v127);
												continue 'l18;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
								'b31: {
									v103 = bic_r(v82, v49);
									{ let mut b = bits(&v103); if b != 0 { let a = l64(v67); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
									v105 = add64(a0, splat64(384u64 as u64));
									if v23 {
										v132 = 8u32;
										break 'b31;
									} else {
										v132 = 20u32;
										break 'b31;
									}
								}
								'b34: {
									{ let mut b = bits(&v103); if b != 0 { let a = l64(add64(v105, splat64(((v132 as u64)) as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									if v23 {
										v139 = 12u32;
										break 'b34;
									} else {
										v139 = 24u32;
										break 'b34;
									}
								}
								{ let mut b = bits(&v103); if b != 0 { let a = l64(add64(v105, splat64(((v139 as u64)) as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
								v143 = bsl_r(v103, v65, v50);
								v144 = orr_r(v49, v103);
								(v91, v92) = (v144, v143);
								break 'b19;
							}
						} else {
							(v91, v92) = (v49, v50);
							break 'b19;
						}
					}
					v93 = bic_r(v60, v91);
					v96 = bsl_r(v93, and_r(add_r(v48, splat(1u32 as u32)), v32), v48);
					v97 = any(&v93);
					if v97 {
						v146 = v47.wrapping_add(1u32);
						(v46, v47, v48, v49, v50) = (v93, v146, v96, v91, v92);
						continue 'l7;
					} else {
						(v53, v54) = (v91, v92);
						break 'b12;
					}
				} else {
					(v53, v54) = (v49, v50);
					break 'b12;
				}
			} else {
				(v53, v54) = (v49, v50);
				break 'b12;
			}
		}
		v55 = bic_r(v1, v53);
		return bsl_r(v55, splat(4294967295u32 as u32), v54);
	}
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0cdc86cb028c362(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib0df541d15e354ac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i05a0a2b81072f040(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i19f34fa7df511e7d(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i7e06558401bb4de0(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = v42.wrapping_mul(v40).wrapping_mul(6u32);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib12153af08d061e4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v21: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v185: bool;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v117: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v223: bool;
	let mut v423: R<4>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v157: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v253: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v234: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v266: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v172: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v308: R<2>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v277: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v394: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v409: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v21 as u32));
			'l3: loop {
				(v47, v48, v49, v50) = (v43, v4, v44, v45);
				'l5: loop {
					'b10: {
						v51 = any(&v47);
						if v51 {
							v57 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v58 = ceq_r(v57, splat(3u32 as u32));
							v59 = v58;
							v60 = and_r(v47, v59);
							v61 = add64(a0, splat64(328u64 as u64));
							v62 = lda_u32(v61, v60);
							v65 = and_r(v58, cne_r(v62, splat(0u32 as u32)));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								'b15: {
									v70 = add64(a0, splat64(332u64 as u64));
									v71 = lda_u32(v70, v66);
									v73 = ceq_r(v71, splat(0u32 as u32));
									v74 = and_r(v66, v73);
									v75 = any(&v74);
									if v75 {
										sta_u32(v61, v74, splat(0u32 as u32));
										v79 = orr_r(v48, v74);
										v82 = v79;
										break 'b15;
									} else {
										v82 = v48;
										break 'b15;
									}
								}
								'b26: {
									v83 = bic_r(v66, v82);
									v84 = bic_r(v83, v49);
									v85 = any(&v84);
									if v85 {
										'b30: {
											v87 = lda_u32(v70, v84);
											sta_u32(v70, v84, sub_r(v87, splat(1u32 as u32)));
											v90 = lda_u32(v61, v84);
											v91 = sub_r(v90, splat(1u32 as u32));
											v92 = add64(a0, splat64(184u64 as u64));
											v94 = lda_u32(add64(v92, splat64(44u64 as u64)), v84);
											v95 = add_r(v94, v91);
											v96 = lda_u64(v92, v84);
											v98 = lda_u64(add64(a0, splat64(352u64 as u64)), v84);
											v104 = lda_u32(add64(v96, add64(v98, mul64(splat64(4u64 as u64), cat_w(v91, R([vdupq_n_u32(0); 2]))))), v84);
											sta_u32(v61, v84, v104);
											v107 = lda_u32(add64(a0, splat64(304u64 as u64)), v84);
											v108 = i2a16a128ad0708d9(cx, fp.wrapping_add(1536), v84, a0, v92, v95, v107);
											v109 = cne_r(v108, splat((0i64 as i32) as u32));
											v110 = v109;
											v111 = bic_r(v84, v110);
											v112 = any(&v111);
											if v112 {
												v119 = i9d92a15158c91d03(cx, fp.wrapping_add(1536), v111, a0, v92, v95);
												v120 = bsl_r(v111, v119, v109);
												v123 = v120;
												break 'b30;
											} else {
												v123 = v109;
												break 'b30;
											}
										}
										v124 = v123;
										v125 = and_r(v84, v124);
										v126 = bic_r(v84, v82);
										v127 = bic_r(v126, v125);
										v128 = bic_r(v127, v49);
										v129 = any(&v128);
										if v129 {
											'b48: {
												v132 = lda_u32(add64(a0, splat64(308u64 as u64)), v128);
												v134 = lda_u32(add64(a0, splat64(312u64 as u64)), v128);
												v135 = i080db2c207c834d1(cx, fp.wrapping_add(1536), v128, a0, v132, v134, v92, v95);
												v136 = v135;
												v137 = and_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													'b53: {
														v142 = lda_u64(add64(v92, splat64(72u64 as u64)), v137);
														v144 = ne64(v142, splat64(0u64 as u64));
														v145 = and_r(v137, v144);
														v146 = any(&v145);
														if v146 {
															{ let mut b = bits(&v145); if b != 0 { let a = l64(add64(v142, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															break 'b53;
														} else {
															break 'b53;
														}
													}
													v160 = bsl_r(v137, v95, v50);
													v161 = orr_r(v49, v137);
													(v149, v150) = (v161, v160);
													break 'b48;
												} else {
													(v149, v150) = (v49, v50);
													break 'b48;
												}
											}
											v151 = bic_r(v128, v82);
											v152 = bic_r(v151, v125);
											v153 = bic_r(v152, v149);
											v154 = any(&v153);
											if v154 {
												v164 = lda_u64(add64(v92, splat64(72u64 as u64)), v153);
												v166 = ne64(v164, splat64(0u64 as u64));
												v167 = and_r(v153, v166);
												v168 = any(&v167);
												if v168 {
													{ let mut b = bits(&v167); if b != 0 { let a = l64(add64(v164, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													(v115, v116) = (v149, v150);
													break 'b26;
												} else {
													(v115, v116) = (v149, v150);
													break 'b26;
												}
											} else {
												(v115, v116) = (v149, v150);
												break 'b26;
											}
										} else {
											(v115, v116) = (v49, v50);
											break 'b26;
										}
									} else {
										(v115, v116) = (v49, v50);
										break 'b26;
									}
								}
								v117 = bic_r(v83, v115);
								(v47, v48, v49, v50) = (v117, v82, v115, v116);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v53 = bic_r(v43, v49);
						v54 = any(&v53);
						if v54 {
							(v182, v183, v184) = (v53, v49, v50);
							'l16: loop {
								'b29: {
									v185 = any(&v182);
									if v185 {
										v190 = add64(a0, splat64(320u64 as u64));
										v191 = lda_u32(v190, v182);
										v192 = cne_r(v191, splat(3u32 as u32));
										v193 = v192;
										v194 = and_r(v182, v193);
										v195 = add64(a0, splat64(328u64 as u64));
										v196 = lda_u32(v195, v194);
										v197 = add64(a0, splat64(332u64 as u64));
										v198 = lda_u32(v197, v194);
										v201 = and_r(v192, clt_r(v196, v198));
										v202 = and_r(v182, v201);
										v203 = any(&v202);
										if v203 {
											'b37: {
												v206 = lda_u32(v190, v202);
												v208 = ceq_r(v206, splat(1u32 as u32));
												v209 = and_r(v202, v208);
												v210 = bic_r(v202, v208);
												v211 = any(&v209);
												if v211 {
													v215 = lda_u64(add64(a0, splat64(184u64 as u64)), v209);
													v217 = lda_u32(add64(a0, splat64(324u64 as u64)), v209);
													v218 = lda_u32(v195, v209);
													v219 = i0b2de4ef114f6caa(cx, fp.wrapping_add(1536), v209, v215, 0u32, v217, v218);
													v222 = v219;
													break 'b37;
												} else {
													v222 = splat(v21 as u32);
													break 'b37;
												}
											}
											'b51: {
												v223 = any(&v210);
												if v223 {
													'b56: {
														v225 = lda_u32(v190, v210);
														v227 = ceq_r(v225, splat(4u32 as u32));
														v228 = and_r(v210, v227);
														v229 = bic_r(v210, v227);
														v230 = any(&v228);
														if v230 {
															v253 = lda_u32(v195, v228);
															v255 = lda_u64(add64(a0, splat64(184u64 as u64)), v228);
															v257 = lda_u32(add64(a0, splat64(340u64 as u64)), v228);
															v262 = lda_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v253)), R([vdupq_n_u32(0); 2]))), v228);
															v265 = v262;
															break 'b56;
														} else {
															v265 = splat(v21 as u32);
															break 'b56;
														}
													}
													'b70: {
														v266 = any(&v229);
														if v266 {
															'b72: {
																v268 = lda_u32(v190, v229);
																v270 = ceq_r(v268, splat(5u32 as u32));
																v271 = and_r(v229, v270);
																v272 = bic_r(v229, v270);
																v273 = any(&v271);
																if v273 {
																	v279 = add64(a0, splat64(184u64 as u64));
																	v281 = lda_u32(add64(v279, splat64(44u64 as u64)), v271);
																	v283 = lda_u64(add64(v279, splat64(32u64 as u64)), v271);
																	v285 = lda_u32(add64(a0, splat64(340u64 as u64)), v271);
																	v287 = add64(v283, cat_w(v285, R([vdupq_n_u32(0); 2])));
																	v288 = lda_u32(v195, v271);
																	v289 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(1536), v271, v287, v288);
																	v291 = add_r(v281, (lo::<2, 4>(v289)));
																	v294 = v291;
																	break 'b72;
																} else {
																	v294 = splat(v21 as u32);
																	break 'b72;
																}
															}
															v295 = lda_u32(v195, v272);
															v297 = bsl_r(v229, bsl_r(v272, v295, v294), v265);
															v276 = v297;
															break 'b70;
														} else {
															v276 = v265;
															break 'b70;
														}
													}
													v277 = bsl_r(v210, v276, v222);
													v233 = v277;
													break 'b51;
												} else {
													v233 = v222;
													break 'b51;
												}
											}
											'b67: {
												v234 = lda_u32(v195, v202);
												sta_u32(v195, v202, add_r(v234, splat(1u32 as u32)));
												v237 = add64(a0, splat64(184u64 as u64));
												v239 = lda_u32(add64(v237, splat64(44u64 as u64)), v202);
												v240 = clt_r(v233, v239);
												v241 = v240;
												v242 = bic_r(v202, v241);
												v244 = lda_u32(add64(v237, splat64(48u64 as u64)), v242);
												v247 = orr_r(v240, cge_r(v233, v244));
												v248 = and_r(v202, v247);
												v249 = bic_r(v202, v248);
												v250 = bic_r(v249, v183);
												v251 = any(&v250);
												if v251 {
													'b71: {
														v299 = lda_u32(v190, v250);
														v300 = ceq_r(v299, splat(0u32 as u32));
														v301 = v300;
														v302 = and_r(v250, v301);
														v303 = any(&v302);
														if v303 {
															v311 = lda_u32(add64(a0, splat64(336u64 as u64)), v302);
															v312 = i2a16a128ad0708d9(cx, fp.wrapping_add(1536), v302, a0, v237, v233, v311);
															v314 = bsl_r(v302, cne_r(v312, splat((0i64 as i32) as u32)), v300);
															v317 = v314;
															break 'b71;
														} else {
															v317 = v300;
															break 'b71;
														}
													}
													'b75: {
														v318 = v317;
														v319 = and_r(v250, v318);
														v320 = any(&v319);
														if v320 {
															v322 = lda_u32(v197, v319);
															sta_u32(v195, v319, v322);
															v324 = orr_r(v248, v319);
															v327 = v324;
															break 'b75;
														} else {
															v327 = v248;
															break 'b75;
														}
													}
													v328 = bic_r(v250, v327);
													v329 = bic_r(v328, v183);
													v330 = any(&v329);
													if v330 {
														'b80: {
															v333 = lda_u32(add64(a0, splat64(304u64 as u64)), v329);
															v334 = i2a16a128ad0708d9(cx, fp.wrapping_add(1536), v329, a0, v237, v233, v333);
															v335 = cne_r(v334, splat((0i64 as i32) as u32));
															v336 = v335;
															v337 = bic_r(v329, v336);
															v338 = any(&v337);
															if v338 {
																v341 = i9d92a15158c91d03(cx, fp.wrapping_add(1536), v337, a0, v237, v233);
																v342 = bsl_r(v337, v341, v335);
																v345 = v342;
																break 'b80;
															} else {
																v345 = v335;
																break 'b80;
															}
														}
														'b85: {
															v346 = v345;
															v347 = and_r(v329, v346);
															v348 = any(&v347);
															if v348 {
																'b86: {
																	v351 = lda_u64(add64(v237, splat64(72u64 as u64)), v347);
																	v353 = ne64(v351, splat64(0u64 as u64));
																	v354 = and_r(v347, v353);
																	v355 = any(&v354);
																	if v355 {
																		{ let mut b = bits(&v354); if b != 0 { let a = l64(add64(v351, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b86;
																	} else {
																		break 'b86;
																	}
																}
																v367 = orr_r(v327, v347);
																v358 = v367;
																break 'b85;
															} else {
																v358 = v327;
																break 'b85;
															}
														}
														v359 = bic_r(v329, v358);
														v360 = bic_r(v359, v183);
														v361 = any(&v360);
														if v361 {
															'b93: {
																v370 = lda_u32(add64(a0, splat64(308u64 as u64)), v360);
																v372 = lda_u32(add64(a0, splat64(312u64 as u64)), v360);
																v373 = i080db2c207c834d1(cx, fp.wrapping_add(1536), v360, a0, v370, v372, v237, v233);
																v374 = v373;
																v375 = and_r(v360, v374);
																v376 = any(&v375);
																if v376 {
																	'b94: {
																		v380 = lda_u64(add64(v237, splat64(72u64 as u64)), v375);
																		v382 = ne64(v380, splat64(0u64 as u64));
																		v383 = and_r(v375, v382);
																		v384 = any(&v383);
																		if v384 {
																			{ let mut b = bits(&v383); if b != 0 { let a = l64(add64(v380, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b94;
																		} else {
																			break 'b94;
																		}
																	}
																	v397 = bsl_r(v375, v233, v184);
																	v398 = orr_r(v183, v375);
																	(v387, v388) = (v398, v397);
																	break 'b93;
																} else {
																	(v387, v388) = (v183, v184);
																	break 'b93;
																}
															}
															v389 = bic_r(v360, v358);
															v390 = bic_r(v389, v387);
															v391 = any(&v390);
															if v391 {
																v401 = lda_u64(add64(v237, splat64(72u64 as u64)), v390);
																v403 = ne64(v401, splat64(0u64 as u64));
																v404 = and_r(v390, v403);
																v405 = any(&v404);
																if v405 {
																	{ let mut b = bits(&v404); if b != 0 { let a = l64(add64(v401, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v306, v307) = (v387, v388);
																	break 'b67;
																} else {
																	(v306, v307) = (v387, v388);
																	break 'b67;
																}
															} else {
																(v306, v307) = (v387, v388);
																break 'b67;
															}
														} else {
															(v306, v307) = (v183, v184);
															break 'b67;
														}
													} else {
														(v306, v307) = (v183, v184);
														break 'b67;
													}
												} else {
													(v306, v307) = (v183, v184);
													break 'b67;
												}
											}
											v308 = bic_r(v202, v306);
											(v182, v183, v184) = (v308, v306, v307);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v187 = bic_r(v53, v183);
								v188 = any(&v187);
								if v188 {
									v412 = add64(a0, splat64(316u64 as u64));
									v413 = lda_u32(v412, v187);
									v415 = ceq_r(v413, splat(4294967295u32 as u32));
									v416 = and_r(v187, v415);
									v417 = bsl_r(v416, splat(4294967295u32 as u32), v184);
									v418 = orr_r(v183, v416);
									v419 = bic_r(v187, v418);
									v420 = any(&v419);
									if v420 {
										'b52: {
											v423 = add64(a0, splat64(344u64 as u64));
											v424 = lda_u32(v423, v419);
											v426 = ceq_r(v424, splat(0u32 as u32));
											v427 = and_r(v419, v426);
											v428 = any(&v427);
											if v428 {
												sta_u32(v412, v427, splat(4294967295u32 as u32));
												v432 = bsl_r(v427, splat(4294967295u32 as u32), v417);
												v433 = orr_r(v418, v427);
												(v436, v437) = (v433, v432);
												break 'b52;
											} else {
												(v436, v437) = (v418, v417);
												break 'b52;
											}
										}
										v438 = bic_r(v419, v436);
										v439 = any(&v438);
										if v439 {
											v441 = lda_u32(v423, v438);
											sta_u32(v423, v438, sub_r(v441, splat(1u32 as u32)));
											v444 = lda_u32(v412, v438);
											i40327b68789677f2(cx, fp.wrapping_add(1536), v438, a0, v444);
											(v177, v178) = (v436, v437);
											break 'b17;
										} else {
											(v177, v178) = (v436, v437);
											break 'b17;
										}
									} else {
										(v177, v178) = (v418, v417);
										break 'b17;
									}
								} else {
									(v177, v178) = (v183, v184);
									break 'b17;
								}
							}
						} else {
							(v177, v178) = (v49, v50);
							break 'b17;
						}
					}
					v179 = bic_r(v43, v177);
					v180 = any(&v179);
					if v180 {
						(v43, v44, v45) = (v179, v177, v178);
						continue 'l3;
					} else {
						v41 = v178;
						break 'b4;
					}
				}
			}
		} else {
			v39 = i3b0181985f97f777(cx, fp.wrapping_add(0), v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `merge_ixplaces_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib1535f7e22fafc6e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(73216);
	ifda0216f638d56dc(cx, fp.wrapping_add(56320), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56320), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56320), v6, v60);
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
				v106 = fla((fp as u64).wrapping_add(19968), 216);
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(76288);
				i0e2e9fe770bd96dc(cx, fp.wrapping_add(56320), v103, v53, v68, v71, false, v107.wrapping_sub(v108));
				v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v113 = v68.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = if4efe24dd03617c6(cx, fp.wrapping_add(56320), v103, v53, v114);
				v116 = fla((fp as u64).wrapping_add(33792), 64);
				v117 = (fp as u64).wrapping_add(33792);
				v118 = (fp as u64).wrapping_add(59392);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(56320), v103, v115, v112, v117.wrapping_sub(v118));
				v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v123 = (((v113 as u64)) as *const u32).read_unaligned();
				v124 = if4efe24dd03617c6(cx, fp.wrapping_add(56320), v103, v53, v123);
				v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = if4efe24dd03617c6(cx, fp.wrapping_add(56320), v103, v53, v126);
				v128 = fla((fp as u64).wrapping_add(56320), 64);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v130 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
				v133 = fla((fp as u64).wrapping_add(38144), 104);
				v134 = (fp as u64).wrapping_add(38144);
				v135 = (fp as u64).wrapping_add(70144);
				id078272466add6b3(cx, fp.wrapping_add(56320), v103, splat64(v127 as u64), v106, v132, v134.wrapping_sub(v135));
				v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v142 = fla((fp as u64).wrapping_add(44800), 20);
				v143 = (fp as u64).wrapping_add(44800);
				v144 = (fp as u64).wrapping_add(66048);
				i37c2d5f43ea20e27(cx, fp.wrapping_add(56320), v103, v106, v143.wrapping_sub(v144));
				v147 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
				v148 = fla((fp as u64).wrapping_add(45568), 20);
				v149 = (fp as u64).wrapping_add(45568);
				i37c2d5f43ea20e27(cx, fp.wrapping_add(56320), v103, v106, v149.wrapping_sub(v144));
				v153 = ld_u32(((fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v154 = add_r(v147, v153);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v156 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v158 = lda_u32_o(add64(v156, splat64(4u64 as u64)), v103);
				v161 = clt_r(v94, mul_r(v154, v158));
				v162 = and_r(v103, v161);
				v163 = any(&v162);
				if v163 {
					v166 = fla((fp as u64).wrapping_add(46336), 288);
					v167 = (fp as u64).wrapping_add(46336);
					v168 = (fp as u64).wrapping_add(81408);
					ie3a98a2bd22c32d0(cx, fp.wrapping_add(56320), v162, v106, splat64(v124 as u64), v167.wrapping_sub(v168));
					v172 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v162);
					v174 = cne_r(v172, splat(0u32 as u32));
					v175 = bic_r(v162, v174);
					if4bf0ece816ab4f4(cx, fp.wrapping_add(56320), v162, splat64(v124 as u64), v133, v166, bsl_r(v175, v139, v141), v94);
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

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib16da46500e5ea9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v131: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v132: R<2>;
	let mut v188: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v190: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v225: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v219: R<2>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v25 = 0u32;
		v36 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v37 = (fp as u64).wrapping_add(10240);
		v38 = (fp as u64).wrapping_add(71168);
		i622fa9e6e32ee41e(cx, fp.wrapping_add(43520), v4, a0, a1, a2, a3, a4, a6, a7, v37.wrapping_sub(v38));
		v41 = fla((fp as u64).wrapping_add(10240), 296);
		v42 = (l64(v41)[first(&v4) & 7] as u64);
		core::ptr::copy((v42 as u64) as *const u8, (v37 as u64) as *mut u8, 296);
		v46 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v47 = ceq_r(v46, splat(6u32 as u32));
		v50 = orr_r(v47, ceq_r(v46, splat(8u32 as u32)));
		v51 = and_r(v4, v50);
		v52 = any(&v51);
		if v52 {
			if ((a11 != 0u64)) {
				ide126c7bdd31319f(cx, fp.wrapping_add(43520), v51, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v57, v58) = (v51, 1u32);
				break 'b5;
			} else {
				(v57, v58) = (v51, 1u32);
				break 'b5;
			}
		} else {
			(v57, v58) = (v18, v25);
			break 'b5;
		}
	}
	'b10: {
		v59 = bic_r(v4, v57);
		v60 = any(&v59);
		if v60 {
			'b11: {
				v65 = ide3152c1c7089808(cx, fp.wrapping_add(43520), v59, a1, a7, a8, a9);
				v67 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
				v68 = and_r(v59, v67);
				v69 = any(&v68);
				if v69 {
					v74 = i042e7dc6f1e8dcbb(cx, fp.wrapping_add(43520), v68, v37, a8, a5, a9, a10, a11, a12);
					v75 = bsl_r(v68, v74, splat(v58 as u32));
					v76 = orr_r(v57, v68);
					(v79, v80) = (v76, v75);
					break 'b11;
				} else {
					(v79, v80) = (v57, splat(v58 as u32));
					break 'b11;
				}
			}
			v81 = bic_r(v59, v79);
			v82 = any(&v81);
			if v82 {
				'b16: {
					v85 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v89 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v85 as u32), a8), splat(1u32 as u32))));
					v92 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v81, v89), 1);
					v93 = fla((fp as u64).wrapping_add(29440), 184);
					v94 = fla((fp as u64).wrapping_add(35328), 184);
					v95 = (fp as u64).wrapping_add(35328);
					v96 = (fp as u64).wrapping_add(61952);
					i6ad26dffdcb71bdb(cx, fp.wrapping_add(43520), v81, a0, a2, v92, a3, v36, v95.wrapping_sub(v96));
					cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(35328), &v81, 184);
					v103 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v92), splat(0u32 as u32))));
					v106 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v81, v103), 1);
					v107 = v106;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v82 {
								'b30: {
									if ((a10 == 3u32)) {
										v166 = i10a52c19c5e78707(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
										v167 = lo::<2, 4>(v166);
										v169 = lo::<2, 4>(shr64(v166, (32u64 as u32) % 64));
										v170 = i2001c300b1da97c3(cx, fp.wrapping_add(43520), v81, v93, v169, v167);
										(v185, v186, v187) = (v81, v170, splat(if false { u32::MAX } else { 0 }));
										'l29: loop {
											'b42: {
												v188 = any(&v185);
												if v188 {
													v205 = cne_r(v186, splat(4294967295u32 as u32));
													v208 = and_r(v205, ceq_r(v187, R([vdupq_n_u32(0); 2])));
													v209 = and_r(v185, v208);
													v210 = any(&v209);
													if v210 {
														v213 = ice636088c3f6f318(cx, fp.wrapping_add(43520), v209, splat64(v37 as u64), a8, v93, v107, a9, v186);
														v214 = bsl_r(v209, v213, v187);
														v215 = bic_r(v209, v79);
														v216 = any(&v215);
														if v216 {
															v219 = i7d11dc8610abc48b(cx, fp.wrapping_add(43520), v215, v93, v169, v167, v186);
															(v185, v186, v187) = (v215, v219, v214);
															continue 'l29;
														} else {
															v190 = v214;
															break 'b42;
														}
													} else {
														v190 = v187;
														break 'b42;
													}
												} else {
													v190 = v187;
													break 'b42;
												}
											}
											v191 = and_r(v190, splat(1));
											v192 = add_r(a9, splat(12u32 as u32));
											v195 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v192), 1);
											v201 = cne_r(v191, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
											v202 = bic_r(v81, v201);
											v203 = bsl_r(v202, splat(0u32 as u32), splat(1u32 as u32));
											v177 = v203;
											break 'b30;
										}
									} else {
										v172 = i0a6a779cabb1d2bc(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
										v173 = v172;
										v174 = bic_r(v81, v173);
										v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
										v177 = v175;
										break 'b30;
									}
								}
								'b43: {
									v178 = ceq_r(v177, splat(1u32 as u32));
									v181 = and_r(v178, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
									v182 = and_r(v81, v181);
									v183 = any(&v182);
									if v183 {
										ide126c7bdd31319f(cx, fp.wrapping_add(43520), v182, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
										break 'b43;
									} else {
										break 'b43;
									}
								}
								v225 = bsl_r(v81, v177, v80);
								v72 = v225;
								break 'b10;
							} else {
								v72 = v80;
								break 'b10;
							}
						}
					}
				}
				v111 = add_r(a9, splat(24u32 as u32));
				v114 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v111), 1);
				v115 = i10a52c19c5e78707(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
				v116 = lo::<2, 4>(v115);
				v118 = lo::<2, 4>(shr64(v115, (32u64 as u32) % 64));
				v119 = i2001c300b1da97c3(cx, fp.wrapping_add(43520), v81, v93, v118, v116);
				(v126, v127, v128) = (v81, v119, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v129 = any(&v126);
						if v129 {
							v135 = cne_r(v127, splat(4294967295u32 as u32));
							v136 = and_r(v126, v135);
							v137 = any(&v136);
							if v137 {
								'b39: {
									v140 = ice636088c3f6f318(cx, fp.wrapping_add(43520), v136, splat64(v37 as u64), a8, v93, v107, a9, v127);
									v141 = v140;
									v142 = and_r(v136, v141);
									v143 = any(&v142);
									if v143 {
										'b44: {
											if ((a11 != 0u64)) {
												ie709fa1d5c11dd10(cx, fp.wrapping_add(43520), v142, a7, a8, a11, add_r(splat(a12 as u32), v128), splat((1i64 as i32) as u32), v114, v127);
												break 'b44;
											} else {
												break 'b44;
											}
										}
										v158 = bsl_r(v142, add_r(v128, splat(1u32 as u32)), v128);
										v149 = v158;
										break 'b39;
									} else {
										v149 = v128;
										break 'b39;
									}
								}
								v150 = bic_r(v136, v79);
								v151 = any(&v150);
								if v151 {
									v160 = i7d11dc8610abc48b(cx, fp.wrapping_add(43520), v150, v93, v118, v116, v127);
									(v126, v127, v128) = (v150, v160, v149);
									continue 'l19;
								} else {
									v131 = v149;
									break 'b28;
								}
							} else {
								v131 = v128;
								break 'b28;
							}
						} else {
							v131 = v128;
							break 'b28;
						}
					}
					v132 = bsl_r(v81, v131, v80);
					v72 = v132;
					break 'b10;
				}
			} else {
				v72 = v80;
				break 'b10;
			}
		} else {
			v72 = splat(v58 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `one_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib18976af6d613502(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v66: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v161: R<2>;
	let mut v167: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v186: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v188: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v234: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v30 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v31 = v30.wrapping_sub(1u32);
	v33 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
	v36 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v3, v33), 1);
	v37 = add_r(a2, splat(1u32 as u32));
	v38 = ib846258a7cedf84f(cx, fp.wrapping_add(36864), v3, v19, v31);
	(v40, v41) = (v3, a2);
	'l1: loop {
		'b6: {
			v42 = any(&v40);
			if v42 {
				'b7: {
					v44 = cgt_r(v41, splat(0u32 as u32));
					v45 = v44;
					v46 = and_r(v40, v45);
					v47 = any(&v46);
					if v47 {
						v52 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), sub_r(v41, splat(1u32 as u32))));
						v55 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v46, v52), 1);
						v56 = iac78530051365331(cx, fp.wrapping_add(36864), v46, a0, splat64(v38 as u64), splat(v31 as u32), v55, v36);
						v57 = bsl_r(v46, v56, v44);
						v60 = v57;
						break 'b7;
					} else {
						v60 = v44;
						break 'b7;
					}
				}
				v61 = v60;
				v62 = and_r(v40, v61);
				v63 = any(&v62);
				if v63 {
					v66 = bsl_r(v62, sub_r(v41, splat(1u32 as u32)), v41);
					(v40, v41) = (v62, v66);
					continue 'l1;
				} else {
					(v69, v70) = (v3, v37);
					break 'b6;
				}
			} else {
				(v69, v70) = (v3, v37);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v71 = any(&v69);
				if v71 {
					'b15: {
						v74 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v75 = clt_r(v70, splat(v74 as u32));
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v82 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), v70));
							v85 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v77, v82), 1);
							v86 = iac78530051365331(cx, fp.wrapping_add(36864), v77, a0, splat64(v38 as u64), splat(v31 as u32), v85, v36);
							v87 = bsl_r(v77, v86, v75);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v75;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v69, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v70);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v120 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v100));
							v123 = ld_u32(base_on(&v118, 0u64.wrapping_add((v20 as u64))), ix_on(v118, v120), 1);
							v126 = and_r(v116, ceq_r(v123, splat(1u32 as u32)));
							v127 = and_r(v112, v126);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v101);
							v129 = orr_r(v102, v127);
							v130 = bic_r(v112, v129);
							v131 = any(&v130);
							if v131 {
								v134 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v130, v134, v128, v129);
								continue 'l14;
							} else {
								(v105, v106) = (v129, v128);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b28: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						v137 = fla((fp as u64).wrapping_add(10496), 384);
						v138 = (fp as u64).wrapping_add(43776);
						v139 = (fp as u64).wrapping_add(99328);
						id46468b534d96366(cx, fp.wrapping_add(80896), v107, a0, v26, v138.wrapping_sub(v139));
						v142 = fla((fp as u64).wrapping_add(44080), 384);
						stj_u32(v107, splat(v31 as u32), |j| (((fp as u64).wrapping_add(44080)).wrapping_add(j as u64 * 384)) as *mut u8);
						v144 = fla((fp as u64).wrapping_add(43952), 384);
						stj_u64(v107, splat64(v28 as u64), |j| (((fp as u64).wrapping_add(43952)).wrapping_add(j as u64 * 384)) as *mut u8);
						v146 = fla((fp as u64).wrapping_add(44072), 384);
						stj_u32(v107, v36, |j| (((fp as u64).wrapping_add(44072)).wrapping_add(j as u64 * 384)) as *mut u8);
						v148 = fla((fp as u64).wrapping_add(44056), 384);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(44056)).wrapping_add(j as u64 * 384)) as *mut u8);
						v150 = fla((fp as u64).wrapping_add(44064), 384);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(44064)).wrapping_add(j as u64 * 384)) as *mut u8);
						v152 = fla((fp as u64).wrapping_add(43776), 384);
						v153 = fla((fp as u64).wrapping_add(68608), 4);
						v155 = fla((fp as u64).wrapping_add(22784), 4);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(43776), &v107, 384);
						v158 = ib12153af08d061e4(cx, fp.wrapping_add(36864), v107, v137);
						(v163, v164, v165, v166) = (v107, v158, v105, v106);
						'l27: loop {
							'b33: {
								v167 = any(&v163);
								if v167 {
									v175 = cne_r(v164, splat(4294967295u32 as u32));
									v176 = and_r(v163, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(36864), v176, a0, v26, v164, v31);
										(v183, v184, v185) = (v176, v41, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v186 = any(&v183);
												if v186 {
													v198 = clt_r(v184, v70);
													v201 = and_r(v198, ceq_r(v185, R([vdupq_n_u32(0); 2])));
													v202 = and_r(v183, v201);
													v203 = any(&v202);
													if v203 {
														'b44: {
															v206 = mul_r(splat(4u32 as u32), v184);
															v207 = add_r(splat(v24 as u32), v206);
															v210 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v202, v207), 1);
															v211 = cne_r(v210, splat(1u32 as u32));
															v212 = v211;
															v213 = and_r(v202, v212);
															v214 = any(&v213);
															if v214 {
																v217 = add_r(splat(v22 as u32), v206);
																v220 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v213, v217), 1);
																v221 = id8a3393627a01b52(cx, fp.wrapping_add(36864), v213, a0, v220, v31);
																v223 = bsl_r(v213, eq64(v221, v180), v211);
																v226 = v223;
																break 'b44;
															} else {
																v226 = v211;
																break 'b44;
															}
														}
														v227 = bsl_r(v202, v226, v185);
														v228 = bic_r(v202, v165);
														v229 = any(&v228);
														if v229 {
															v231 = add_r(v184, splat(1u32 as u32));
															(v183, v184, v185) = (v228, v231, v227);
															continue 'l34;
														} else {
															v188 = v227;
															break 'b39;
														}
													} else {
														v188 = v185;
														break 'b39;
													}
												} else {
													v188 = v185;
													break 'b39;
												}
											}
											v189 = bic_r(v176, v165);
											v191 = ceq_r(v188, R([vdupq_n_u32(0); 2]));
											v192 = and_r(v189, v191);
											v193 = bsl_r(v192, splat(if false { u32::MAX } else { 0 }), v166);
											v194 = orr_r(v165, v192);
											v195 = bic_r(v176, v194);
											v196 = any(&v195);
											if v196 {
												v234 = ib12153af08d061e4(cx, fp.wrapping_add(36864), v195, v137);
												(v163, v164, v165, v166) = (v195, v234, v194, v193);
												continue 'l27;
											} else {
												(v169, v170) = (v194, v193);
												break 'b33;
											}
										}
									} else {
										(v169, v170) = (v165, v166);
										break 'b33;
									}
								} else {
									(v169, v170) = (v165, v166);
									break 'b33;
								}
							}
							v171 = bic_r(v107, v169);
							v172 = bsl_r(v171, splat(if true { u32::MAX } else { 0 }), v170);
							v161 = v172;
							break 'b28;
						}
					} else {
						v161 = v106;
						break 'b28;
					}
				}
				return v161;
			}
		}
	}
}

/// `enc_slope`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib19e06a71c683ebf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	'b3: {
		v6 = k;
		v16 = clt_r(a2, splat(2u32 as u32));
		v17 = and_r(v6, v16);
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((fp as u64).wrapping_add(7424), 16);
			stj_u64(v18, a1, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			v24 = fla((fp as u64).wrapping_add(7432), 16);
			stj_u64(v18, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(8192), 16);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v29 = fla((fp as u64).wrapping_add(1792), 16);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v18, 16);
			stj_u64(v18, a0, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v36 = fla((fp as u64).wrapping_add(2304), 16);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v18, 16);
			v38 = fla((fp as u64).wrapping_add(768), 16);
			v39 = (fp as u64).wrapping_add(768);
			v40 = (fp as u64).wrapping_add(8704);
			i593920390284602e(cx, fp.wrapping_add(7168), v18, v29, v36, v39.wrapping_sub(v40));
			v44 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(8u64)) as *const u8, iota(0), 16);
			v45 = lt64s(v44, splat64((0i64 as i64) as u64));
			stj_u64(v18, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v49 = fla((fp as u64).wrapping_add(4096), 16);
			cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(7424), &v18, 16);
			v51 = fla((fp as u64).wrapping_add(3584), 16);
			v52 = (fp as u64).wrapping_add(3584);
			i593920390284602e(cx, fp.wrapping_add(7168), v18, v49, v38, v52.wrapping_sub(v40));
			cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v18, 16);
			v56 = fla((fp as u64).wrapping_add(7936), 16);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v18, 16);
			v58 = v45;
			v59 = and_r(v18, v58);
			v60 = bic_r(v18, v58);
			v61 = ld_u64(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
			v62 = ld_u64(((fp as u64).wrapping_add(7936)) as *const u8, iota(0), 16);
			v63 = bsl_w(v60, v62, v61);
			v64 = ld_u64(((fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
			v65 = fla((fp as u64).wrapping_add(7944), 16);
			v66 = ld_u64(((fp as u64).wrapping_add(7944)) as *const u8, iota(0), 16);
			v67 = bsl_w(v60, v66, v64);
			v68 = fla((fp as u64).wrapping_add(9216), 16);
			stj_u64(v18, v63, |j| (((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, v67, |j| (((fp as u64).wrapping_add(9216).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			v73 = fla((fp as u64).wrapping_add(3072), 16);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v18, 16);
			cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v18, 16);
			v77 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v79 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v80 = shl64(v77, (16u64 as u32) % 64);
			v81 = shr64(v77, (48u64 as u32) % 64);
			v83 = shl64(({ let w0 = l64(v81); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v85 = orr_r(v83, shr64(v80, (32u64 as u32) % 64));
			v86 = { let w0 = l64(v85); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) };
			v88 = shl64(({ let w0 = l64(v85); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v91 = orr_r(v88, and_r(v80, splat64(((4294967295u32 as u64)) as u64)));
			v92 = shl64(v86, (32u64 as u32) % 64);
			v94 = orr_r(v92, ({ let w0 = l64(v91); let w1 = l64(v79); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
			v96 = sub64(splat64(0u64 as u64), v94);
			v99 = bsl_w(v18, bsl_w(v60, v94, v96), splat64((0i64 as i64) as u64));
			v102 = v99;
			break 'b3;
		} else {
			v102 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v102;
}

