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
pub(super) unsafe fn i956b3fde9a6e4914(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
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
	let mut v679: u64;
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
	let mut v680: u64;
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
	let mut v683: u64;
	let mut v429: R<4>;
	let mut v430: u64;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: u64;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v443: R<4>;
	let mut v447: R<4>;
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
	let mut v685: u64;
	let mut v467: R<4>;
	let mut v469: R<4>;
	let mut v686: u64;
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
	let mut v684: u64;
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
							v67 = ibdbe2aa648eb7ce2(cx, fp.wrapping_add(18944), v63, a0, a1, splat(v38 as u32));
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
						v132 = i44e041c0cb9fda44(cx, fp.wrapping_add(18944), v113, a0, a1, v676, v677, v678);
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
																			v266 = i5dcdc4cae20c0364(cx, fp.wrapping_add(18944), v262, a0, a1, v252, v224);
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
																						v323 = i5dcdc4cae20c0364(cx, fp.wrapping_add(18944), v315, a0, a1, v298, v224);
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
																					v679 = (fp as u64).wrapping_add(13824);
																					v337 = id0c8867cc90b4c14(cx, fp.wrapping_add(18944), v333, a0, a1, v298, v224, v679);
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
																							v396 = i5dcdc4cae20c0364(cx, fp.wrapping_add(18944), v385, a0, a1, v368, v224);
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
																								v680 = (fp as u64).wrapping_add(13824);
																								v415 = id0c8867cc90b4c14(cx, fp.wrapping_add(18944), v410, a0, a1, v368, v224, v680);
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
																								v428 = fla((fp as u64).wrapping_add(14080), 4);
																								v683 = (fp as u64).wrapping_add(14080);
																								v429 = fla((fp as u64).wrapping_add(15616), 4);
																								v430 = (l64(a0)[first(&v425) & 7] as u64);
																								v432 = eq64(a0, splat64(v430 as u64));
																								v433 = bic_r(v425, v432);
																								v434 = (l64(a1)[first(&v425) & 7] as u64);
																								v436 = eq64(a1, splat64(v434 as u64));
																								v437 = bic_r(v425, v436);
																								v438 = orr_r(v433, v437);
																								v439 = any(&v438);
																								if v439 {
																									i349d478f8e80616c(cx, fp.wrapping_add(18944), v425, a0, a1, v368, v224);
																									v443 = fla((fp as u64).wrapping_add(33280), 4);
																									cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(33280), &v425, 48);
																									break 'b127;
																								} else {
																									i713f82056dc06588(cx, fp.wrapping_add(18944), v425, v430, v434, v368, v224);
																									v447 = fla((fp as u64).wrapping_add(33280), 4);
																									cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(33280), &v425, 48);
																									break 'b127;
																								}
																							}
																							cpyw((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(15616), &v425, 48);
																							v452 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																							v454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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
																									v685 = (fp as u64).wrapping_add(17152);
																									v467 = i504f46732744966c(cx, fp.wrapping_add(18944), v463, v683, v208, v220);
																									{ let v: R<4> = v467; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																									v469 = fla((fp as u64).wrapping_add(17408), 4);
																									v686 = (fp as u64).wrapping_add(17408);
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
																								v684 = (fp as u64).wrapping_add(17664);
																								{ let v: R<4> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v372), splat(63)))); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v498 = i44e041c0cb9fda44(cx, fp.wrapping_add(18944), v463, a0, a1, v684, v685, v686);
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

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i958ee981613a6d21(cx: Cx) {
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
	ib64bca14b609b541(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `enc_pick`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i95ba281f3006f36c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (fp as u64).wrapping_add(7936);
			v19 = (fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (fp as u64).wrapping_add(9984);
			i6b6ba8943de18d04(cx, fp.wrapping_add(14848), v1, v20, v21);
			v24 = (fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (fp as u64).wrapping_add(7940);
			v90 = (fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (fp as u64).wrapping_add(7944);
			v94 = (fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (fp as u64).wrapping_add(7948);
			v98 = (fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (fp as u64).wrapping_add(7940);
						v121 = (fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (fp as u64).wrapping_add(7960);
						v125 = (fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (fp as u64).wrapping_add(7968);
						v129 = (fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (fp as u64).wrapping_add(7976);
						v133 = (fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (fp as u64).wrapping_add(7940);
			v145 = (fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `ch_is_test`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i95d908a98f74adb4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v22: bool;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v50: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v237: u64;
	let mut v59: R<4>;
	let mut v238: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v239: u64;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v89: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v179: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v165: R<2>;
	let mut v192: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v210: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v219: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v228: R<2>;
	let mut v235: R<2>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v29 = ia4cea74f83c2c7b4(cx, fp.wrapping_add(30208), v5, a0, v28, a6);
		v30 = fla((fp as u64).wrapping_add(26880), 80);
		ib8f1e233fd8b0629(cx, fp.wrapping_add(30208), v5, a0, v29);
		v32 = fla((fp as u64).wrapping_add(38912), 80);
		cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
		v34 = i7d64427bc1138725(cx, fp.wrapping_add(30208), v5, v30, a6, splat(2u32 as u32));
		v35 = ia4cea74f83c2c7b4(cx, fp.wrapping_add(30208), v5, a0, v28, a6);
		ib8f1e233fd8b0629(cx, fp.wrapping_add(30208), v5, a0, v35);
		cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
		v38 = i7d64427bc1138725(cx, fp.wrapping_add(30208), v5, v30, a6, splat(3u32 as u32));
		v39 = ia4cea74f83c2c7b4(cx, fp.wrapping_add(22528), v5, a0, v28, a6);
		v40 = fla((fp as u64).wrapping_add(19200), 80);
		ib8f1e233fd8b0629(cx, fp.wrapping_add(22528), v5, a0, v39);
		v42 = fla((fp as u64).wrapping_add(31232), 80);
		cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
		v44 = i7d64427bc1138725(cx, fp.wrapping_add(22528), v5, v40, a6, splat(4u32 as u32));
		v45 = ia4cea74f83c2c7b4(cx, fp.wrapping_add(22528), v5, a0, v28, a6);
		ib8f1e233fd8b0629(cx, fp.wrapping_add(22528), v5, a0, v45);
		cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
		v48 = i7d64427bc1138725(cx, fp.wrapping_add(22528), v5, v40, a6, splat(5u32 as u32));
		v50 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v53 = eq64(v44, splat64(((v50 as i64)) as u64));
		v54 = and_r(v5, v53);
		v55 = any(&v54);
		if v55 {
			v57 = i520421d834e39252(cx, fp.wrapping_add(12800), v54, a0, a4, a5, v34, v38);
			v58 = fla((fp as u64).wrapping_add(10496), 4);
			v237 = (fp as u64).wrapping_add(10496);
			v59 = fla((fp as u64).wrapping_add(10752), 4);
			v238 = (fp as u64).wrapping_add(10752);
			v60 = iaeca86801133c9cf(cx, fp.wrapping_add(12800), v54, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a4, a5, a6, v57, v237, v238);
			v62 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
			v63 = and_r(v54, v62);
			v64 = bic_r(v54, v63);
			v65 = any(&v64);
			if v65 {
				v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v74 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v75 = fla((fp as u64).wrapping_add(11008), 4);
				v239 = (fp as u64).wrapping_add(11008);
				v76 = i28a8ba3492e900b8(cx, fp.wrapping_add(12800), v64, splat64(a1 as u64), v48, v57, v73, v74, v239);
				v78 = bsl_r(v64, cne_r(v76, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v79 = orr_r(v63, v64);
				(v68, v69) = (v79, v78);
				break 'b5;
			} else {
				(v68, v69) = (v63, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v68, v69) = (v16, splat(if v22 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b9: {
		v70 = bic_r(v5, v68);
		v71 = any(&v70);
		if v71 {
			v82 = fla((fp as u64).wrapping_add(10752), 4);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v70, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v84 = fla((fp as u64).wrapping_add(11008), 4);
			v85 = i520421d834e39252(cx, fp.wrapping_add(12800), v70, a0, a4, a5, v34, v38);
			{ let v = v85; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v70, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v91, v92, v93, v94, v95) = (v70, v69, v68, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l8: loop {
				'b14: {
					v96 = any(&v91);
					if v96 {
						v105 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v106 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v108 = clt_r(v105, v106);
						v109 = and_r(v91, v108);
						v110 = any(&v109);
						if v110 {
							'b21: {
								v113 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v115 = i4086cf665de28755(cx, fp.wrapping_add(12800), v109, a0, a4, a5, v34, v38, cat_w(v113, R([vdupq_n_u32(0); 2])));
								v117 = ceq_r(v115, splat(4294967295u32 as u32));
								v118 = and_r(v109, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v92);
								v120 = orr_r(v93, v118);
								v121 = bic_r(v109, v120);
								v122 = any(&v121);
								if v122 {
									v125 = cat_w(v115, R([vdupq_n_u32(0); 2]));
									v126 = fla((fp as u64).wrapping_add(11520), 8);
									v127 = i8153c0f83688878e(cx, fp.wrapping_add(12800), v121, splat64(a0 as u64), a4, v125, v126);
									v129 = ceq_r(v127, splat(0u32 as u32));
									v130 = and_r(v121, v129);
									v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v119);
									v132 = orr_r(v120, v130);
									v133 = bic_r(v121, v132);
									v134 = any(&v133);
									if v134 {
										'b30: {
											v144 = ceq_r(v127, splat(1u32 as u32));
											v145 = v144;
											v146 = and_r(v133, v145);
											v147 = any(&v146);
											if v147 {
												v150 = ld64n((fp as u64).wrapping_add(11520) as u64);
												v151 = i0978926a3f0b12c5(cx, fp.wrapping_add(12800), v146, splat64(a1 as u64), a2, a3, v150);
												v153 = bsl_r(v146, ceq_r(v151, splat(4294967295u32 as u32)), v144);
												v156 = v153;
												break 'b30;
											} else {
												v156 = v144;
												break 'b30;
											}
										}
										v157 = v156;
										v158 = and_r(v133, v157);
										v159 = bsl_r(v158, splat(if true { u32::MAX } else { 0 }), v94);
										v161 = ceq_r(v127, splat(6u32 as u32));
										v162 = and_r(v133, v161);
										v163 = bsl_r(v162, splat(if true { u32::MAX } else { 0 }), v95);
										(v137, v138, v139, v140) = (v132, v131, v159, v163);
										break 'b21;
									} else {
										(v137, v138, v139, v140) = (v132, v131, v94, v95);
										break 'b21;
									}
								} else {
									(v137, v138, v139, v140) = (v120, v119, v94, v95);
									break 'b21;
								}
							}
							v141 = bic_r(v109, v137);
							v142 = any(&v141);
							if v142 {
								v165 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let v = add_r(v165, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v91, v92, v93, v94, v95) = (v141, v138, v137, v139, v140);
								continue 'l8;
							} else {
								(v98, v99, v100, v101) = (v137, v139, v138, v140);
								break 'b14;
							}
						} else {
							(v98, v99, v100, v101) = (v93, v94, v92, v95);
							break 'b14;
						}
					} else {
						(v98, v99, v100, v101) = (v93, v94, v92, v95);
						break 'b14;
					}
				}
				v102 = bic_r(v70, v98);
				v103 = any(&v102);
				if v103 {
					v170 = v99;
					v171 = and_r(v102, v170);
					v172 = bsl_r(v171, splat(if false { u32::MAX } else { 0 }), v100);
					v173 = orr_r(v98, v171);
					v174 = bic_r(v102, v173);
					v175 = any(&v174);
					if v175 {
						v179 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
						v182 = eq64(v44, splat64(((v179 as i64)) as u64));
						v183 = and_r(v174, v182);
						v185 = bsl_r(v183, ceq_r(v101, R([vdupq_n_u32(0); 2])), v172);
						v186 = orr_r(v173, v183);
						v187 = bic_r(v174, v186);
						v188 = any(&v187);
						if v188 {
							'b35: {
								v192 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
								v194 = eq64(v44, splat64(((v192 as i64)) as u64));
								v195 = v194;
								v196 = bic_r(v187, v195);
								v197 = any(&v196);
								if v197 {
									'b38: {
										v200 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
										v201 = and_r(v101, v200);
										v203 = and_r(v201, ceq_r(a8, R([vdupq_n_u32(0); 2])));
										v204 = v203;
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b41: {
												v212 = v200;
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													'b42: {
														v221 = eq64(v48, a9);
														v222 = v221;
														v223 = bic_r(v213, v222);
														v224 = any(&v223);
														if v224 {
															v230 = i9cbe24ec2bd19ebf(cx, fp.wrapping_add(12800), v223, splat64(a0 as u64), v48);
															v231 = bsl_r(v223, v230, v221);
															v234 = v231;
															break 'b42;
														} else {
															v234 = v221;
															break 'b42;
														}
													}
													v235 = bsl_r(v213, v234, v200);
													v227 = v235;
													break 'b41;
												} else {
													v227 = v200;
													break 'b41;
												}
											}
											v228 = bsl_r(v205, v227, v203);
											v217 = v228;
											break 'b38;
										} else {
											v217 = v203;
											break 'b38;
										}
									}
									v219 = bsl_r(v196, ceq_r(v217, R([vdupq_n_u32(0); 2])), v194);
									v209 = v219;
									break 'b35;
								} else {
									v209 = v194;
									break 'b35;
								}
							}
							v210 = bsl_r(v187, v209, v185);
							v89 = v210;
							break 'b9;
						} else {
							v89 = v185;
							break 'b9;
						}
					} else {
						v89 = v172;
						break 'b9;
					}
				} else {
					v89 = v100;
					break 'b9;
				}
			}
		} else {
			v89 = v69;
			break 'b9;
		}
	}
	return v89;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i960e9b80f6b1b70c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v16: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v216: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v258: u32;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v248: u32;
	let mut v252: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: u32;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v361: R<2>;
	let mut v363: u32;
	let mut v367: R<2>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(28672), v16);
	v72 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v72 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	core::ptr::copy((v70 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v75 = ia215259217eebe44(cx, fp.wrapping_add(28672), v16, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = i6506bd37c82c5674(cx, fp.wrapping_add(28672), v16, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v67) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v95 = v94.wrapping_add(360u64);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v104 = v97;
				break 'b5;
			} else {
				v101 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v102 = (v101 != 0u32);
				v104 = v102;
				break 'b5;
			}
		}
		if v104 {
			return ;
		} else {
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v16, v116);
			v118 = bic_r(v16, v117);
			v119 = any(&v118);
			if v119 {
				v122 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v123 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v118, v69, v122);
				v125 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v118, v69, v125);
				v128 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v118, v69, v128);
				v131 = (((v83.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v132 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v118, v69, v131);
				v134 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v118, v69, v134);
				v137 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v138 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v118, v69, v137);
				v139 = v135.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v109), splat(3u32 as u32))));
				v147 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v118, v144), 1);
				v149 = cne_r(v147, splat(1610612737u32 as u32));
				v150 = and_r(v118, v149);
				v151 = orr_r(v117, v150);
				v152 = bic_r(v118, v151);
				v153 = any(&v152);
				if v153 {
					'b16: {
						v156 = (((v86 as u64)) as *const u32).read_unaligned();
						v158 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v159 = (((v139 as u64)) as *const u32).read_unaligned();
						v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v109), splat(0u32 as u32))));
						v166 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v152, v163), 1);
						v167 = id9c2061abe392fe3(cx, fp.wrapping_add(28672), v152, v123, v166, v156);
						v168 = i8a34eaca595ba1ce(cx, fp.wrapping_add(28672), v152, v123, v132, v135, v109, v156);
						v169 = i1ad61a3ceb26c9f0(cx, fp.wrapping_add(28672), v152, v123, v132, v135, v109, v156, v158);
						v170 = (fp as u64).wrapping_add(22784);
						v171 = v83.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v152, v69, v172);
						v175 = (((v83.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v152, v69, v175);
						v178 = (((v83.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v152, v69, v178);
						v180 = (fp as u64).wrapping_add(24576);
						i2eaf1d84988a9335(cx, fp.wrapping_add(28672), v152, v83, v173, v176, 5u32, v158, 2u32, v179);
						v182 = (fp as u64).wrapping_add(32256);
						core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						core::ptr::copy((v180 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
						v186 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v188 = cne_r(v168, splat(4294967295u32 as u32));
						v189 = and_r(v152, v188);
						v190 = bic_r(v152, v188);
						v191 = any(&v189);
						if v191 {
							'b17: {
								v194 = i76f2dcfd16d3c42b(cx, fp.wrapping_add(28672), v189, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v169, v156, v158);
								v195 = add_r(v167, splat(8u32 as u32));
								v198 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v189, v195), 1);
								v199 = i94e18f723c49b07e(cx, fp.wrapping_add(28672), v189, v69, v132, v138, v194, v198, v168);
								v200 = mul_r(splat(4u32 as u32), v194);
								v203 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(1u32 as u32))));
								v206 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v189, v203), 1);
								v209 = add64(v199, sx64(v206));
								v211 = lt64s(v209, splat64((0i64 as i64) as u64));
								v212 = and_r(v189, v211);
								v213 = any(&v212);
								if v213 {
									v218 = (((v171 as u64)) as *const u32).read_unaligned();
									v219 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v212, v69, v218);
									{ let mut b = bits(&v212); if b != 0 { let a = [(v219.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v95 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v224 = orr_r(v151, v212);
									v227 = v224;
									break 'b17;
								} else {
									v227 = v151;
									break 'b17;
								}
							}
							v228 = bic_r(v189, v227);
							v229 = any(&v228);
							if v229 {
								v233 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(2u32 as u32))));
								v235 = add64(splat64(v138 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v233, 1, v228, (lo::<2, 4>(v199)));
								v238 = eq64(v199, splat64((0i64 as i64) as u64));
								v239 = eq64(v209, splat64((0i64 as i64) as u64));
								v240 = and_r(v238, splat(1));
								v243 = ceq_r(v240, and_r(v239, splat(1)));
								v244 = and_r(v228, v243);
								v245 = any(&v244);
								if v245 {
									v248 = (((v139 as u64)) as *const u32).read_unaligned();
									v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v248 as u32), v109), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v252, 1, v244, splat(1879048190u32 as u32));
									break 'b16;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v216 = any(&v190);
					if v216 {
						'b26: {
							v258 = (((v139 as u64)) as *const u32).read_unaligned();
							v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v258 as u32), v109), splat(2u32 as u32))));
							v265 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v190, v262), 1);
							v267 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v265.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
							v268 = v267;
							v269 = and_r(v190, v268);
							v270 = any(&v269);
							if v270 {
								v273 = i077aac97d3d8967b(cx, fp.wrapping_add(28672), v269, v123, v132, v135, v109, v156);
								v275 = bsl_r(v269, cne_r(v273, splat(4294967295u32 as u32)), v267);
								v278 = v275;
								break 'b26;
							} else {
								v278 = v267;
								break 'b26;
							}
						}
						v279 = v278;
						v280 = and_r(v190, v279);
						v281 = any(&v280);
						if v281 {
							'b33: {
								v283 = i077aac97d3d8967b(cx, fp.wrapping_add(28672), v280, v123, v132, v135, v109, v156);
								v284 = and_r(v169, splat(2147483647u32 as u32));
								v285 = i76f2dcfd16d3c42b(cx, fp.wrapping_add(28672), v280, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v284, v156, v158);
								v286 = cne_r(v285, splat(4294967295u32 as u32));
								v288 = add_r(splat(v158.wrapping_mul(8u32) as u32), v284);
								v290 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v293 = add_r(add_r(splat(v290 as u32), mul_r(splat(128u32 as u32), v288)), splat(8u32 as u32));
								v296 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v280, v293), 1);
								v297 = cne_r(v296, splat(0u32 as u32));
								v300 = and_r(v297, splat(if ((v186 != 0u32)) { u32::MAX } else { 0 }));
								v301 = and_r(v280, v300);
								v302 = any(&v301);
								if v302 {
									'b34: {
										v305 = i76f2dcfd16d3c42b(cx, fp.wrapping_add(28672), v301, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v169, v156, v158);
										v306 = add_r(v167, splat(8u32 as u32));
										v309 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v301, v306), 1);
										v310 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v310 as u64) as *mut u8, 176);
										v312 = mul_r(splat(8u32 as u32), v283);
										v315 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v312, splat(2u32 as u32))));
										v317 = add64(splat64(v132 as u64), cat_w(v315, R([vdupq_n_u32(0); 2])));
										v318 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v301, v315), 1);
										v319 = ibe54d33a2b6fa704(cx, fp.wrapping_add(36352), v301, v310, v138, v305, v309, v318);
										v323 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v305), splat(2u32 as u32))));
										v326 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v301, v323), 1);
										v328 = cat_w(sub_r(splat(4294967295u32 as u32), v326), R([vdupq_n_u32(0); 2]));
										v329 = ceq_r(v319, splat(4294967295u32 as u32));
										v330 = v329;
										v331 = bic_r(v301, v330);
										v332 = any(&v331);
										if v332 {
											v341 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v331, v315), 1);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v312, splat(1u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v331, v344), 1);
											v348 = sub_r(v347, splat(1u32 as u32));
											core::ptr::copy((v69 as u64) as *const u8, (v310 as u64) as *mut u8, 176);
											v350 = iab00379c1fb96e87(cx, fp.wrapping_add(38400), v331, v310, v341, v319);
											v351 = fla((fp as u64).wrapping_add(35072), 80);
											ib8f1e233fd8b0629(cx, fp.wrapping_add(38400), v331, v310, v350);
											v353 = fla((fp as u64).wrapping_add(47104), 80);
											cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(47104), &v331, 80);
											v355 = i7d64427bc1138725(cx, fp.wrapping_add(38400), v331, v351, v319, v348);
											v357 = bsl_r(v331, lt64s(v355, v328), v329);
											v360 = v357;
											break 'b34;
										} else {
											v360 = v329;
											break 'b34;
										}
									}
									v361 = bsl_r(v301, v360, splat(if false { u32::MAX } else { 0 }));
									v335 = v361;
									break 'b33;
								} else {
									v335 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v337 = orr_r(v286, v335);
							v338 = and_r(v280, v337);
							v339 = any(&v338);
							if v339 {
								v363 = (((v139 as u64)) as *const u32).read_unaligned();
								v367 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v363 as u32), v109), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v367, 1, v338, splat(1879048191u32 as u32));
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `src_diff`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9623cf4bfcb3828c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i32;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v81: u64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v63: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i32;
		v13 = add64(a0, splat64(176u64 as u64));
		v14 = lda_u64(v13, v1);
		v16 = ne64(v14, splat64(0u64 as u64));
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(v13, v17);
			v22 = lda_u64_o(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32_o(add64(v20, add64(v22, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v17);
			(v31, v32) = (v17, v28);
			break 'b3;
		} else {
			(v31, v32) = (v5, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			'b11: {
				v36 = fla((fp as u64).wrapping_add(7168), 4);
				v81 = (fp as u64).wrapping_add(7168);
				v37 = fla((fp as u64).wrapping_add(7424), 1);
				v38 = fla((fp as u64).wrapping_add(10240), 80);
				i4bc865fcb511125d(cx, fp.wrapping_add(13312), v33, a0, a1, v81, v37);
				v40 = fla((fp as u64).wrapping_add(29696), 80);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(29696), &v33, 80);
				v43 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v45 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v47 = cne_r(ld_u8(((fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v48 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v49 = v48;
				v50 = bic_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b12: {
						v56 = v47;
						v57 = and_r(v50, v56);
						v58 = bic_r(v50, v56);
						v59 = any(&v57);
						if v59 {
							v65 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v66 = sub_r(v65, v45);
							v68 = lda_u64_o(add64(v43, splat64(600u64 as u64)), v57);
							v74 = lda_u32_o(add64(v43, add64(v68, cat_w(mul_r(splat(4u32 as u32), v66), R([vdupq_n_u32(0); 2])))), v57);
							v77 = v74;
							break 'b12;
						} else {
							v77 = splat(v7 as u32);
							break 'b12;
						}
					}
					v79 = bsl_r(v50, bsl_r(v58, splat((1i64 as i32) as u32), v77), splat((-1i64 as i32) as u32));
					v62 = v79;
					break 'b11;
				} else {
					v62 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v63 = bsl_r(v33, v62, v32);
			v54 = v63;
			break 'b8;
		} else {
			v54 = v32;
			break 'b8;
		}
	}
	return v54;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i962e2e52bb33fbc9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i491e8428a7f92113(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
			v28 = lo::<2, 4>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<2, 4>(v26);
			v30 = icb81523e1dbb6364(cx, fp.wrapping_add(3072), v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<2, 4>(v30);
			(v37, v38, v39) = (v1, 1u32, v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(splat(v38 as u32), v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i2905ec87084f0a3b(cx, fp.wrapping_add(3072), v44, a0, a1, a2, v28, splat(v38 as u32), 1u32, 2u32, add_r(sub_r(a3, v29), splat(v38 as u32)));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v55 = v38.wrapping_add(1u32);
							(v37, v38, v39) = (v44, v55, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i26590a09f0aae2f2(cx, fp.wrapping_add(0), v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96f3ef17f447fd94(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `ch_maps_in`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i970536bf45044709(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

