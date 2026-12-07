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
pub(super) unsafe fn if9a0a7a5a5a7a1e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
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
	let mut v676: u64;
	let mut v128: R<4>;
	let mut v677: u64;
	let mut v130: R<4>;
	let mut v678: u64;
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
	let mut v548: R<2>;
	let mut v553: R<4>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v237: bool;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v239: R<2>;
	let mut v545: R<2>;
	let mut v568: bool;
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
	let mut v575: R<4>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v570: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v283: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v285: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v597: bool;
	let mut v277: u32;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v604: R<4>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v599: R<4>;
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
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v618: R<2>;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v355: bool;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v640: u32;
	let mut v641: R<2>;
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
	let mut v642: u64;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v650: R<2>;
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
	let mut v655: R<2>;
	let mut v659: R<4>;
	let mut v663: R<2>;
	let mut v666: R<2>;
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
	let mut v668: u32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v542: u32;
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
	let mut v429: u64;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v441: u64;
	let mut v442: u64;
	let mut v446: u64;
	let mut v447: u64;
	let mut v452: R<4>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v466: R<4>;
	let mut v680: u64;
	let mut v467: R<4>;
	let mut v469: R<4>;
	let mut v681: u64;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v494: R<4>;
	let mut v679: u64;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<4>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v530: R<4>;
	let mut v531: R<4>;
	let mut v536: R<4>;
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
							v67 = i75915f9a1b7e6c2f(cx, fp.wrapping_add(18944), v63, a0, a1, splat(v38 as u32));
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
						v676 = (fp as u64).wrapping_add(10496);
						{ let v: R<4> = a2; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v128 = fla((fp as u64).wrapping_add(10752), 4);
						v677 = (fp as u64).wrapping_add(10752);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v130 = fla((fp as u64).wrapping_add(11008), 4);
						v678 = (fp as u64).wrapping_add(11008);
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v132 = ie4c6eab84db12458(cx, fp.wrapping_add(18944), v113, a0, a1, v676, v677, v678);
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
																			v266 = i0dd1c660534519d1(cx, fp.wrapping_add(18944), v262, a0, a1, v252, v224);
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
																						v323 = i0dd1c660534519d1(cx, fp.wrapping_add(18944), v315, a0, a1, v298, v224);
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
																					v337 = i60c9db8c184bab35(cx, fp.wrapping_add(18944), v333, a0, a1, v298, v224, v336);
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
																							v396 = i0dd1c660534519d1(cx, fp.wrapping_add(18944), v385, a0, a1, v368, v224);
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
																								v415 = i60c9db8c184bab35(cx, fp.wrapping_add(18944), v410, a0, a1, v368, v224, v414);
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
																							'b127: {
																								v428 = fla((fp as u64).wrapping_add(14080), 48);
																								v429 = (l64(a0)[first(&v425) & 7] as u64);
																								v431 = eq64(a0, splat64(v429 as u64));
																								v432 = bic_r(v425, v431);
																								v433 = (l64(a1)[first(&v425) & 7] as u64);
																								v435 = eq64(a1, splat64(v433 as u64));
																								v436 = bic_r(v425, v435);
																								v437 = orr_r(v432, v436);
																								v438 = any(&v437);
																								if v438 {
																									v441 = (fp as u64).wrapping_add(14080);
																									v442 = (fp as u64).wrapping_add(33280);
																									id702741e36789722(cx, fp.wrapping_add(18944), v425, a0, a1, v368, v224, v441.wrapping_sub(v442));
																									break 'b127;
																								} else {
																									v446 = (fp as u64).wrapping_add(14080);
																									v447 = (fp as u64).wrapping_add(33280);
																									i8e6dcce290dd939b(cx, fp.wrapping_add(18944), v425, v429, v433, v368, v224, v446.wrapping_sub(v447));
																									break 'b127;
																								}
																							}
																							v452 = ld_u64(((fp as u64).wrapping_add(14080).wrapping_add(8u64)) as *const u8, iota(0), 48);
																							v454 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(44u64)) as *const u8, iota(0), 48);
																							v455 = bsl_w(v425, v452, v352);
																							v456 = bsl_r(v425, v454, v353);
																							v458 = ceq_r(v456, splat(0u32 as u32));
																							v459 = and_r(v425, v458);
																							v460 = bsl_r(v459, splat(if false { u32::MAX } else { 0 }), v354);
																							v461 = orr_r(v351, v459);
																							v462 = bic_r(v425, v423);
																							v463 = bic_r(v462, v461);
																							v464 = any(&v463);
																							if v464 {
																								'b132: {
																									v466 = fla((fp as u64).wrapping_add(17152), 4);
																									v680 = (fp as u64).wrapping_add(17152);
																									v467 = id39b57ec47104b48(cx, fp.wrapping_add(18944), v463, v428, v208, v220);
																									{ let v: R<4> = v467; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																									v469 = fla((fp as u64).wrapping_add(17408), 4);
																									v681 = (fp as u64).wrapping_add(17408);
																									v470 = ge64(splat64(4294967295u64 as u64), v220);
																									v473 = and_r(v470, ge64(splat64(4294967295u64 as u64), v455));
																									v474 = and_r(v463, v473);
																									v476 = shr64(mul64(v220, v455), (16u64 as u32) % 64);
																									v477 = bic_r(v463, v423);
																									v478 = bic_r(v477, v474);
																									v479 = any(&v478);
																									if v479 {
																										v483 = ge64(v220, v455);
																										v484 = bic_r(v478, v483);
																										v485 = bsl_w(v484, v455, v220);
																										v486 = bsl_w(v484, v220, v455);
																										v488 = ida1944dd57e9d62b(cx, fp.wrapping_add(20480), v478, shr64(v485, (16u64 as u32) % 64), v486);
																										v489 = bsl_w(v478, v488, v476);
																										v492 = v489;
																										break 'b132;
																									} else {
																										v492 = v476;
																										break 'b132;
																									}
																								}
																								{ let v: R<4> = v492; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v494 = fla((fp as u64).wrapping_add(17664), 4);
																								v679 = (fp as u64).wrapping_add(17664);
																								{ let v: R<4> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v372), splat(63)))); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v498 = ie4c6eab84db12458(cx, fp.wrapping_add(18944), v463, a0, a1, v679, v680, v681);
																								v500 = ceq_r(v498, R([vdupq_n_u32(0); 2]));
																								v501 = and_r(v463, v500);
																								v502 = bsl_r(v501, splat(if false { u32::MAX } else { 0 }), v460);
																								v503 = orr_r(v461, v501);
																								v504 = bic_r(v477, v503);
																								v505 = any(&v504);
																								if v505 {
																									v507 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v508 = if516fa8b93fd6139(cx, fp.wrapping_add(18944), v504, a3, a4, v45, v507);
																									v510 = add_r(a4, mul_r(splat(24u32 as u32), v508));
																									v511 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v513 = add64(a3, cat_w(v510, R([vdupq_n_u32(0); 2])));
																									v514 = lda_u64(v513, v504);
																									v516 = lt64(v511, v514);
																									v517 = and_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										v521 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v513, v517, v521);
																										v525 = add64(a3, cat_w(add_r(v510, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v526 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v525, v517, v526);
																										v530 = add64(a3, cat_w(add_r(v510, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v531 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v530, v517, v531);
																										v536 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v508)), R([vdupq_n_u32(0); 2])));
																										sta_u32(v536, v517, orr_r(v186, splat(v350.wrapping_shl(16u32 as u32) as u32)));
																										(v389, v390, v391, v392) = (v503, v455, v456, v502);
																										break 'b108;
																									} else {
																										(v389, v390, v391, v392) = (v503, v455, v456, v502);
																										break 'b108;
																									}
																								} else {
																									(v389, v390, v391, v392) = (v503, v455, v456, v502);
																									break 'b108;
																								}
																							} else {
																								(v389, v390, v391, v392) = (v461, v455, v456, v460);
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
																				v542 = v350.wrapping_add(1u32);
																				(v349, v350, v351, v352, v353, v354) = (v393, v542, v389, v390, v391, v392);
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
												v545 = add_r(v186, splat(1u32 as u32));
												(v185, v186, v187, v188, v189, v190) = (v231, v545, v227, v228, v229, v230);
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
									v548 = sub_r(v119, splat(1u32 as u32));
									v553 = lda_u64_o(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v548)), R([vdupq_n_u32(0); 2]))), v195);
									v555 = eq64(v553, splat64(18446744073709551615u64 as u64));
									v556 = and_r(v195, v555);
									v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v194);
									v558 = orr_r(v193, v556);
									v559 = bic_r(v195, v558);
									v560 = any(&v559);
									if v560 {
										(v565, v566, v567) = (v559, v548, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v568 = any(&v565);
												if v568 {
													v575 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v566)), R([vdupq_n_u32(0); 2])));
													v576 = lda_u32(v575, v565);
													v578 = cne_r(v576, splat(4294967295u32 as u32));
													v579 = and_r(v565, v578);
													v580 = any(&v579);
													if v580 {
														v584 = bsl_r(v579, add_r(v567, splat(1u32 as u32)), v567);
														v585 = bic_r(v579, v558);
														v586 = any(&v585);
														if v586 {
															v589 = lda_u32(v575, v585);
															v590 = and_r(v589, splat(65535u32 as u32));
															(v565, v566, v567) = (v585, v590, v584);
															continue 'l50;
														} else {
															v570 = v584;
															break 'b61;
														}
													} else {
														v570 = v567;
														break 'b61;
													}
												} else {
													v570 = v567;
													break 'b61;
												}
											}
											(v593, v594, v595, v596) = (v559, v548, v570, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v597 = any(&v593);
													if v597 {
														v604 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v594)), R([vdupq_n_u32(0); 2])));
														v605 = lda_u32(v604, v593);
														v607 = cne_r(v605, splat(4294967295u32 as u32));
														v608 = and_r(v593, v607);
														v609 = any(&v608);
														if v609 {
															v612 = add_r(a4, splat(114688u32 as u32));
															v613 = lda_u32(v604, v608);
															v618 = lda_u8(add64(a3, cat_w(add_r(v612, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v613.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), R([vdupq_n_u32(0); 2]))), v608);
															v620 = bsl_r(v608, sub_r(v595, splat(1u32 as u32)), v595);
															v622 = lda_u32(add64(a1, splat64(56u64 as u64)), v608);
															sta_u8(add64(a5, cat_w(add_r(add_r(v622, splat(24u32 as u32)), v620), R([vdupq_n_u32(0); 2]))), v608, v618);
															v631 = bsl_w(v608, orr_r(v596, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v618, R([vdupq_n_u32(0); 2]))), splat(63)))), v596);
															v632 = bic_r(v608, v558);
															v633 = any(&v632);
															if v633 {
																v636 = lda_u32(v604, v632);
																v637 = and_r(v636, splat(65535u32 as u32));
																(v593, v594, v595, v596) = (v632, v637, v620, v631);
																continue 'l67;
															} else {
																v599 = v631;
																break 'b81;
															}
														} else {
															v599 = v596;
															break 'b81;
														}
													} else {
														v599 = v596;
														break 'b81;
													}
												}
												'b96: {
													if v560 {
														(v640, v641) = (0u32, v570);
														'l95: loop {
															'b105: {
																v642 = (v640 as u64);
																v646 = eq64(and_r(shr64(v599, (v642 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v647 = and_r(v559, v646);
																v648 = any(&v647);
																if v648 {
																	v655 = lda_u32(add64(a1, splat64(56u64 as u64)), v647);
																	v659 = add64(a5, cat_w(add_r(add_r(v655, splat(24u32 as u32)), v641), R([vdupq_n_u32(0); 2])));
																	sta_u8(v659, v647, splat(((v640 as u8)) as u32));
																	v663 = bsl_r(v647, add_r(v641, splat(1u32 as u32)), v641);
																	v666 = v663;
																	break 'b105;
																} else {
																	v666 = v641;
																	break 'b105;
																}
															}
															if v560 {
																v668 = v640.wrapping_add(1u32);
																if v560 {
																	if ((v668 < 64u32)) {
																		(v640, v641) = (v668, v666);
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
												v650 = bsl_r(v559, splat(if true { u32::MAX } else { 0 }), v557);
												v117 = v650;
												break 'b14;
											}
										}
									} else {
										v117 = v557;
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

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if9a861d5f9636a21(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i14c373e1d25cfc15(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if9e2f1a4d7003c9f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa26ff283d98ce32(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v62: R<2>;
	'b3: {
		v0 = k;
		v9 = i426f93f960738a2a(cx, fp.wrapping_add(6656), v0, a0, a1);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (l64(a0)[first(&v0) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(2560);
			v20 = (fp as u64).wrapping_add(7168);
			iece0bf2b40137ed6(cx, fp.wrapping_add(5632), v0, a0, a1, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(2560);
			v25 = (fp as u64).wrapping_add(7168);
			iac71a5dcc07bdb44(cx, fp.wrapping_add(5632), v0, v13, a1, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v30 = fla((fp as u64).wrapping_add(817), 56);
		v31 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v31, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(816), 56);
		v36 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = cge_r(v10, splat(51u32 as u32));
				v42 = v41;
				v43 = and_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					v57 = ib137c011693f9401(cx, fp.wrapping_add(5632), v43, a0, a1);
					v58 = bsl_r(v43, v57, v41);
					v61 = v58;
					break 'b9;
				} else {
					v61 = v41;
					break 'b9;
				}
			}
			v62 = bsl_r(v38, v61, v36);
			v47 = v62;
			break 'b8;
		} else {
			v47 = v36;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(818), 56);
	v51 = i53c2e68c881686dc(cx, fp.wrapping_add(5632), v0, a0, a1, add64(v11, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v51, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v53 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `phase_seal`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa29346325a8c175(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (fp as u64).wrapping_add(10240);
				v37 = (fp as u64).wrapping_add(36352);
				i6abb607bfbe4fa8b(cx, fp.wrapping_add(18944), v15, a0, a2, v36.wrapping_sub(v37));
				v40 = i26138d0e7ea47327(cx, fp.wrapping_add(18944), v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = if4d177b29973b08b(cx, fp.wrapping_add(18944), v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = i320f7897c346221a(cx, fp.wrapping_add(18944), v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa478e86ecf8d682(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ic3ea7ed44f6df703(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa570083c2eca59d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

