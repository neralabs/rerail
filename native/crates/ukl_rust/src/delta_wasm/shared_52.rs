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
pub(super) unsafe fn ia27e674853f71d81(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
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
							v67 = i4c93e506f634d5d2(cx, fp.wrapping_add(20992), v63, a0, a1, splat(v38 as u32));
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
						v676 = (fp as u64).wrapping_add(12544);
						{ let v: R<4> = a2; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v128 = fla((fp as u64).wrapping_add(12800), 4);
						v677 = (fp as u64).wrapping_add(12800);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v130 = fla((fp as u64).wrapping_add(13056), 4);
						v678 = (fp as u64).wrapping_add(13056);
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v113, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v132 = i1fa0ba7523eeb12d(cx, fp.wrapping_add(20992), v113, a0, a1, v676, v677, v678);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v160 = i93bd53aa426d961a(cx, fp.wrapping_add(20992), v138, a3, a4, v45, v159);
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
																			v266 = ifaa33467a617ae38(cx, fp.wrapping_add(20992), v262, a0, a1, v252, v224);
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
																						v323 = ifaa33467a617ae38(cx, fp.wrapping_add(20992), v315, a0, a1, v298, v224);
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
																					v679 = (fp as u64).wrapping_add(15872);
																					v337 = i69bcfeae10858601(cx, fp.wrapping_add(20992), v333, a0, a1, v298, v224, v679);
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
																							v396 = ifaa33467a617ae38(cx, fp.wrapping_add(20992), v385, a0, a1, v368, v224);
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
																								v680 = (fp as u64).wrapping_add(15872);
																								v415 = i69bcfeae10858601(cx, fp.wrapping_add(20992), v410, a0, a1, v368, v224, v680);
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
																								v428 = fla((fp as u64).wrapping_add(16128), 4);
																								v683 = (fp as u64).wrapping_add(16128);
																								v429 = fla((fp as u64).wrapping_add(17664), 4);
																								v430 = (l64(a0)[first(&v425) & 7] as u64);
																								v432 = eq64(a0, splat64(v430 as u64));
																								v433 = bic_r(v425, v432);
																								v434 = (l64(a1)[first(&v425) & 7] as u64);
																								v436 = eq64(a1, splat64(v434 as u64));
																								v437 = bic_r(v425, v436);
																								v438 = orr_r(v433, v437);
																								v439 = any(&v438);
																								if v439 {
																									i52380a22cdc96e87(cx, fp.wrapping_add(20992), v425, a0, a1, v368, v224);
																									v443 = fla((fp as u64).wrapping_add(38912), 4);
																									cpyw((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(38912), &v425, 48);
																									break 'b127;
																								} else {
																									iea97224bfb6e19dd(cx, fp.wrapping_add(20992), v425, v430, v434, v368, v224);
																									v447 = fla((fp as u64).wrapping_add(38912), 4);
																									cpyw((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(38912), &v425, 48);
																									break 'b127;
																								}
																							}
																							cpyw((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(17664), &v425, 48);
																							v452 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																							v454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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
																									v466 = fla((fp as u64).wrapping_add(19200), 4);
																									v685 = (fp as u64).wrapping_add(19200);
																									v467 = ibcfc926bf0fe0d24(cx, fp.wrapping_add(20992), v463, v683, v208, v220);
																									{ let v: R<4> = v467; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																									v469 = fla((fp as u64).wrapping_add(19456), 4);
																									v686 = (fp as u64).wrapping_add(19456);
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
																										v488 = ia535c5f3056ad31d(cx, fp.wrapping_add(22528), v478, shr64(v485, (16u64 as u32) % 64), v486);
																										v489 = bsl_w(v478, v488, v476);
																										v492 = v489;
																										break 'b132;
																									} else {
																										v492 = v476;
																										break 'b132;
																									}
																								}
																								{ let v: R<4> = v492; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v494 = fla((fp as u64).wrapping_add(19712), 4);
																								v684 = (fp as u64).wrapping_add(19712);
																								{ let v: R<4> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v372), splat(63)))); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v463, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																								v498 = i1fa0ba7523eeb12d(cx, fp.wrapping_add(20992), v463, a0, a1, v684, v685, v686);
																								v500 = ceq_r(v498, R([vdupq_n_u32(0); 2]));
																								v501 = and_r(v463, v500);
																								v502 = bsl_r(v501, splat(if false { u32::MAX } else { 0 }), v460);
																								v503 = orr_r(v461, v501);
																								v504 = bic_r(v477, v503);
																								v505 = any(&v504);
																								if v505 {
																									v507 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v508 = i93bd53aa426d961a(cx, fp.wrapping_add(20992), v504, a3, a4, v45, v507);
																									v510 = add_r(a4, mul_r(splat(24u32 as u32), v508));
																									v511 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																									v513 = add64(a3, cat_w(v510, R([vdupq_n_u32(0); 2])));
																									v514 = lda_u64(v513, v504);
																									v516 = lt64(v511, v514);
																									v517 = and_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										v521 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v513, v517, v521);
																										v525 = add64(a3, cat_w(add_r(v510, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v526 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																										sta_u64(v525, v517, v526);
																										v530 = add64(a3, cat_w(add_r(v510, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v531 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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

/// `src_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia2933231e0c594b1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ica08788947647f5d(cx, fp.wrapping_add(9728), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `fx_hi`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia2a2cc97e7eb1a01(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `wv_within`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia2c8960e920311e8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: i64;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v23 = cne_r(a4, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v28 = add64(a0, splat64(208u64 as u64));
			v29 = fla((fp as u64).wrapping_add(12288), 56);
			cpy(at((fp as u64).wrapping_add(12288), iota(0), 56), l64(v28), &v25, 56);
			v31 = fla((fp as u64).wrapping_add(12340), 56);
			v32 = ld_u32(((fp as u64).wrapping_add(12340)) as *const u8, iota(0), 56);
			v33 = ceq_r(v32, splat(4u32 as u32));
			v34 = v33;
			v35 = and_r(v25, v34);
			v36 = fla((fp as u64).wrapping_add(12332), 56);
			v37 = ld_u32(((fp as u64).wrapping_add(12332)) as *const u8, iota(0), 56);
			v40 = bsl_r(v25, and_r(v33, ceq_r(v37, splat(1u32 as u32))), v23);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v23;
			break 'b3;
		}
	}
	'b6: {
		v44 = v43;
		v45 = and_r(v0, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(184u64 as u64)), v45);
			v56 = lda_u32_o(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v45);
			v57 = sub_r(v56, splat(1u32 as u32));
			v58 = (9223372036854775808u64 as i64);
			v60 = lda_u32(add64(a0, splat64(256u64 as u64)), v45);
			v61 = cat_w(v60, R([vdupq_n_u32(0); 2]));
			sta_u32(add64(a1, splat64(352u64 as u64)), v45, v57);
			sta_u64(add64(a1, splat64(360u64 as u64)), v45, splat64(v58 as u64));
			sta_u64(add64(a1, splat64(368u64 as u64)), v45, v61);
			v70 = v45;
			break 'b6;
		} else {
			v70 = v7;
			break 'b6;
		}
	}
	v71 = bic_r(v0, v70);
	v72 = any(&v71);
	if v72 {
		v74 = add64(a0, splat64(176u64 as u64));
		v75 = lda_u64(v74, v71);
		v76 = fla((fp as u64).wrapping_add(10240), 4);
		v77 = fla((fp as u64).wrapping_add(10496), 4);
		v78 = fla((fp as u64).wrapping_add(10752), 4);
		v79 = i67ead1e27a2624af(cx, fp.wrapping_add(12288), v71, v75, a2, v76, v77, v78);
		v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
		v82 = and_r(v71, v81);
		v83 = orr_r(v70, v82);
		v84 = bic_r(v71, v83);
		v85 = any(&v84);
		if v85 {
			v89 = lda_u64(add64(a0, splat64(184u64 as u64)), v84);
			v90 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v91 = ia12a8931a1fa1cc0(cx, fp.wrapping_add(12288), v84, v89, a3, v90);
			v93 = ceq_r(v91, splat(4294967295u32 as u32));
			v94 = and_r(v84, v93);
			v95 = orr_r(v83, v94);
			v96 = bic_r(v84, v95);
			v97 = any(&v96);
			if v97 {
				v100 = lda_u64(v74, v96);
				v101 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v105 = lda_u32_o(add64(v100, cat_w(add_r(v101, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
				v106 = and_r(v105, splat(255u32 as u32));
				v107 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v108 = ceq_r(v107, splat(0u32 as u32));
				v109 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v110 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v116 = i7d7de3aa23149d88(cx, fp.wrapping_add(12288), v96, a0, add_r(v109, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), sub_r(splat(1u32 as u32), v110))))));
				v117 = fla((fp as u64).wrapping_add(11264), 8);
				v118 = fla((fp as u64).wrapping_add(11520), 8);
				idb330c7b8451fa74(cx, fp.wrapping_add(12288), v96, v106, v108, v116, v117, v118);
				v120 = ld64n((fp as u64).wrapping_add(11264) as u64);
				v121 = ld64n((fp as u64).wrapping_add(11520) as u64);
				sta_u32(add64(a1, splat64(352u64 as u64)), v96, v91);
				sta_u64(add64(a1, splat64(360u64 as u64)), v96, v120);
				sta_u64(add64(a1, splat64(368u64 as u64)), v96, v121);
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

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia2d775859035c23f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i43c7d67a34861295(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = ie24399d859769db4(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia2d97492c05f7f68(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i8a3fa7952d411824(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia3587f8da2c970ad(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i1d29a64543057fc7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia388643f12bc58f5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						sta_u32(a1, v47, orr_r(v52, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							v79 = orr_r(v74, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							sta_u32(a1, v69, orr_r(v79, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v100 = orr_r(v95, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v105 = orr_r(v100, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						sta_u32(a1, v91, orr_r(v105, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i82bb51c1b664032f(cx, fp.wrapping_add(0), v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia3adf44949998dcf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia3cec6e93ff6f955(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ib2b089b2beefe1e6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia3d5cc95ca4459dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v59: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v81: bool;
	let mut v84: bool;
	let mut v61: u32;
	let mut v65: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v94: bool;
	let mut v119: u8;
	let mut v120: u32;
	let mut v121: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v239: u32;
	let mut v237: u32;
	let mut v98: u8;
	let mut v99: u32;
	let mut v101: u64;
	let mut v107: bool;
	let mut v110: bool;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v242: R<2>;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v154: bool;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v259: u32;
	let mut v261: bool;
	let mut v264: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v266: u64;
	let mut v270: u16;
	let mut v271: u32;
	let mut v272: u32;
	let mut v274: bool;
	let mut v277: bool;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<4>;
	let mut v190: i64;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v203: bool;
	let mut v278: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v301: bool;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v223: R<4>;
	let mut v225: i64;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v307: bool;
	let mut v310: bool;
	let mut v302: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v328: bool;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v282: bool;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v283: u64;
	let mut v287: u16;
	let mut v288: u32;
	let mut v290: u64;
	let mut v297: bool;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v453: u32;
	let mut v342: i64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u32;
	let mut v351: i64;
	let mut v354: i32;
	let mut v362: u64;
	let mut v366: u32;
	let mut v314: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u32;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v317: bool;
	let mut v378: bool;
	let mut v320: bool;
	let mut v323: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v389: R<2>;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: u32;
	let mut v400: R<4>;
	let mut v402: i64;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v429: R<2>;
	let mut v431: u64;
	let mut v433: u32;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: u32;
	let mut v440: R<4>;
	let mut v442: i64;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v419: bool;
	let mut v420: R<2>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v38 = false;
		v40 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v48 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v49 = (((a1 as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(352u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		if ((v51 == 4294967295u32)) {
			v59 = false;
			break 'b3;
		} else {
			'b6: {
				v56 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v57 = (0u32 < v56);
				if v57 {
					v68 = (0u32 < v40);
					v71 = v68;
					break 'b6;
				} else {
					v71 = v57;
					break 'b6;
				}
			}
			'b9: {
				if v71 {
					v74 = (((v42.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v75 = (v74 as u32);
					v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v81 = (v75 == ((((v77.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v84 = v81;
					break 'b9;
				} else {
					v84 = v71;
					break 'b9;
				}
			}
			'b13: {
				if v84 {
					v61 = 0u32;
					'l12: loop {
						v62 = v61.wrapping_add(1u32);
						v63 = any(&v10);
						if v63 {
							'b23: {
								v88 = (v62 < v56);
								if v88 {
									v91 = (v62 < v40);
									v94 = v91;
									break 'b23;
								} else {
									v94 = v88;
									break 'b23;
								}
							}
							'b32: {
								if v94 {
									v98 = (((v42.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
									v99 = (v98 as u32);
									v101 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v107 = (v99 == ((((v101.wrapping_shr(((4u32.wrapping_mul(v62) as u64)) as u32) as u32)) & 15u32)));
									v110 = v107;
									break 'b32;
								} else {
									v110 = v94;
									break 'b32;
								}
							}
							if v110 {
								v61 = v62;
								continue 'l12;
							} else {
								v65 = v62;
								break 'b13;
							}
						} else {
							v65 = v62;
							break 'b13;
						}
					}
				} else {
					v65 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v65 == v56)) {
					if ((v56 < v40)) {
						v119 = (((v42.wrapping_add(((v56 as u64))) as u64)) as *const u8).read_unaligned();
						v120 = (v119 as u32);
						v121 = (((v50 as u64)) as *const u32).read_unaligned();
						if ((v120 == v121)) {
							(v128, v129, v130) = (v10, splat(v44 as u32), splat(v46 as u32));
							'l30: loop {
								'b41: {
									v131 = any(&v128);
									if v131 {
										v134 = clt_r(v129, v130);
										v135 = and_r(v128, v134);
										v136 = any(&v135);
										if v136 {
											v140 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v129, v130).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v141 = i53d29fadf9a37259(cx, fp.wrapping_add(6144), v135, a0, a1, v140, splat(v56 as u32));
											v143 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v141.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v144 = and_r(v135, v143);
											v145 = bic_r(v135, v143);
											v147 = bsl_r(v144, add_r(v140, splat(1u32 as u32)), v129);
											v148 = bsl_r(v145, v140, v130);
											(v128, v129, v130) = (v135, v147, v148);
											continue 'l30;
										} else {
											(v151, v152, v153) = (v10, v129, splat(v46 as u32));
											break 'b41;
										}
									} else {
										(v151, v152, v153) = (v10, v129, splat(v46 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v154 = any(&v151);
										if v154 {
											v157 = clt_r(v152, v153);
											v158 = and_r(v151, v157);
											v159 = any(&v158);
											if v159 {
												v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v152, v153).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
												v164 = i53d29fadf9a37259(cx, fp.wrapping_add(6144), v158, a0, a1, v163, splat(v56 as u32));
												v166 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v164.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v167 = and_r(v158, v166);
												v168 = bic_r(v158, v166);
												v170 = bsl_r(v167, add_r(v163, splat(1u32 as u32)), v152);
												v171 = bsl_r(v168, v163, v153);
												(v151, v152, v153) = (v158, v170, v171);
												continue 'l41;
											} else {
												(v174, v175, v176) = (v10, v129, v152);
												break 'b50;
											}
										} else {
											(v174, v175, v176) = (v10, v129, v152);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v177 = any(&v174);
											if v177 {
												v180 = clt_r(v175, v176);
												v181 = and_r(v174, v180);
												v182 = any(&v181);
												if v182 {
													v186 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v175, v176).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
													v187 = (((v50 as u64)) as *const u32).read_unaligned();
													v188 = i29bbe544d70bdc28(cx, fp.wrapping_add(6144), v181, a1, v186, splat(v187 as u32));
													v190 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v192 = lt64s(v188, splat64(v190 as u64));
													v193 = and_r(v181, v192);
													v194 = bic_r(v181, v192);
													v196 = bsl_r(v193, add_r(v186, splat(1u32 as u32)), v175);
													v197 = bsl_r(v194, v186, v176);
													(v174, v175, v176) = (v181, v196, v197);
													continue 'l50;
												} else {
													(v200, v201, v202) = (v10, v175, v152);
													break 'b58;
												}
											} else {
												(v200, v201, v202) = (v10, v175, v152);
												break 'b58;
											}
										}
										'l58: loop {
											'b66: {
												v203 = any(&v200);
												if v203 {
													v215 = clt_r(v201, v202);
													v216 = and_r(v200, v215);
													v217 = any(&v216);
													if v217 {
														v221 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v201, v202).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
														v222 = (((v50 as u64)) as *const u32).read_unaligned();
														v223 = i29bbe544d70bdc28(cx, fp.wrapping_add(6144), v216, a1, v221, splat(v222 as u32));
														v225 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
														v227 = ge64s(splat64(v225 as u64), v223);
														v228 = and_r(v216, v227);
														v229 = bic_r(v216, v227);
														v231 = bsl_r(v228, add_r(v221, splat(1u32 as u32)), v201);
														v232 = bsl_r(v229, v221, v202);
														(v200, v201, v202) = (v216, v231, v232);
														continue 'l58;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
											(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v56);
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v175)[last(&v10)] as u32));
											(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v201)[last(&v10)] as u32));
											v59 = true;
											break 'b3;
										}
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v48 {
					v239 = 0u32;
					break 'b31;
				} else {
					v237 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v239 = v237;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v239)) {
					(v242, v243, v244, v245) = (v10, 0u32, v16, v38);
					'l42: loop {
						'b51: {
							v246 = i1e69263c0adb85d7(cx, fp.wrapping_add(6144), v242, a1, v243);
							v248 = (((base_on(&v242, (v246.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v249 = (v248 == 2u32);
							if v249 {
								v259 = (((base_on(&v242, (v246.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v261 = if any(&v242) { ((v259 > v56)) } else { v249 };
								v264 = v261;
								break 'b51;
							} else {
								v264 = v249;
								break 'b51;
							}
						}
						'b59: {
							if v264 {
								v266 = v246.wrapping_add(8u64);
								v270 = (((base_on(&v242, (v266.wrapping_add(((2u32.wrapping_mul(v56) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v271 = (v270 as u32);
								v272 = (((base_on(&v242, (v50 as u64)) as u64)) as *const u32).read_unaligned();
								v274 = if any(&v242) { ((v271 == v272)) } else { v264 };
								v277 = v274;
								break 'b59;
							} else {
								v277 = v264;
								break 'b59;
							}
						}
						'b69: {
							v278 = any(&v242);
							if v278 {
								'b70: {
									if v57 {
										v307 = if any(&v242) { v277 } else { v57 };
										v310 = v307;
										break 'b70;
									} else {
										v310 = v57;
										break 'b70;
									}
								}
								if v310 {
									(v280, v281, v282) = (v242, 0u32, v277);
									'l78: loop {
										v283 = v246.wrapping_add(8u64);
										v287 = (((base_on(&v280, (v283.wrapping_add(((2u32.wrapping_mul(v281) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v288 = (v287 as u32);
										v290 = (((base_on(&v280, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v297 = if any(&v280) { ((v288 == ((((v290.wrapping_shr(((4u32.wrapping_mul(v281) as u64)) as u32) as u32)) & 15u32)))) } else { v282 };
										v298 = bic_r(v280, v244);
										v299 = any(&v298);
										if v299 {
											v314 = v281.wrapping_add(1u32);
											if v299 {
												'b97: {
													v317 = (v314 < v56);
													if v317 {
														v320 = if any(&v298) { v297 } else { v317 };
														v323 = v320;
														break 'b97;
													} else {
														v323 = v317;
														break 'b97;
													}
												}
												if v323 {
													(v280, v281, v282) = (v298, v314, v297);
													continue 'l78;
												} else {
													v301 = v297;
													break 'b69;
												}
											} else {
												v301 = v297;
												break 'b69;
											}
										} else {
											v301 = v297;
											break 'b69;
										}
									}
								} else {
									v301 = v277;
									break 'b69;
								}
							} else {
								v301 = v277;
								break 'b69;
							}
						}
						'b75: {
							v302 = bic_r(v242, v244);
							if ((!v301)) {
								(v330, v331) = (v244, v245);
								break 'b75;
							} else {
								v328 = any(&v302);
								if v328 {
									'b87: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v56 != 0u32)) {
											i0aaf528ecdf4dc1d(cx, fp.wrapping_add(6144), v302, a0, splat64(v246 as u64));
											break 'b87;
										} else {
											v342 = (v246 as i64);
											v346 = (v342.wrapping_sub(((v49 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v347 = a0.wrapping_add(340u64);
											v348 = v346.wrapping_add(40u32);
											v351 = (((v348 & ((!3u32)))) as i64);
											v354 = (((v49.wrapping_add(((v348 as u64))) as u64)) as *const i32).read_unaligned();
											(((v347 as u64)) as *mut u32).write_unaligned(((v351.wrapping_add((((v354 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v362 = a0.wrapping_add(332u64);
											v366 = (((v49.wrapping_add(((v348.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v362 as u64)) as *mut u32).write_unaligned(v366);
											break 'b87;
										}
									}
									v369 = a0.wrapping_add(328u64);
									v370 = (((v369 as u64)) as *const u32).read_unaligned();
									v371 = a0.wrapping_add(332u64);
									v372 = (((v371 as u64)) as *const u32).read_unaligned();
									v373 = (((v371 as u64)) as *const u32).read_unaligned();
									(v375, v376, v377) = (v302, splat(v370 as u32), splat(v372 as u32));
									'l92: loop {
										'b100: {
											v378 = any(&v375);
											if v378 {
												v383 = clt_r(v376, v377);
												v384 = and_r(v375, v383);
												v385 = any(&v384);
												if v385 {
													v389 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v376, v377).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
													v391 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v393 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v395 = add_r(splat(v393 as u32), mul_r(splat(4u32 as u32), v389));
													v398 = ld_u32((0u64.wrapping_add((v391 as u64))) as *const u8, ix_on(v384, v395), 1);
													v399 = (((v50 as u64)) as *const u32).read_unaligned();
													v400 = i97c2483ec8ffd8d3(cx, fp.wrapping_add(6144), v384, a1, v398, v399);
													v402 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v404 = lt64s(v400, splat64(v402 as u64));
													v405 = and_r(v384, v404);
													v406 = bic_r(v384, v404);
													v408 = bsl_r(v405, add_r(v389, splat(1u32 as u32)), v376);
													v409 = bsl_r(v406, v389, v377);
													v410 = bic_r(v384, v244);
													(v375, v376, v377) = (v410, v408, v409);
													continue 'l92;
												} else {
													break 'b100;
												}
											} else {
												break 'b100;
											}
										}
										(((v369 as u64)) as *mut u32).write_unaligned((words2(v376)[last(&v302)] as u32));
										(v413, v414, v415) = (v302, v376, splat(v373 as u32));
										'l103: loop {
											'b108: {
												v416 = any(&v413);
												if v416 {
													v423 = clt_r(v414, v415);
													v424 = and_r(v413, v423);
													v425 = any(&v424);
													if v425 {
														v429 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v414, v415).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
														v431 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v433 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v435 = add_r(splat(v433 as u32), mul_r(splat(4u32 as u32), v429));
														v438 = ld_u32((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v424, v435), 1);
														v439 = (((v50 as u64)) as *const u32).read_unaligned();
														v440 = i97c2483ec8ffd8d3(cx, fp.wrapping_add(6144), v424, a1, v438, v439);
														v442 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
														v444 = ge64s(splat64(v442 as u64), v440);
														v445 = and_r(v424, v444);
														v446 = bic_r(v424, v444);
														v448 = bsl_r(v445, add_r(v429, splat(1u32 as u32)), v414);
														v449 = bsl_r(v446, v429, v415);
														v450 = bic_r(v424, v244);
														(v413, v414, v415) = (v450, v448, v449);
														continue 'l103;
													} else {
														break 'b108;
													}
												} else {
													break 'b108;
												}
											}
											(((v371 as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v302)] as u32));
											v419 = if any(&v302) { true } else { v245 };
											v420 = orr_r(v244, v302);
											(v330, v331) = (v420, v419);
											break 'b75;
										}
									}
								} else {
									(v330, v331) = (v244, v245);
									break 'b75;
								}
							}
						}
						v332 = bic_r(v242, v330);
						v333 = any(&v332);
						if v333 {
							v453 = v243.wrapping_add(1u32);
							if v333 {
								if ((v453 < v239)) {
									(v242, v243, v244, v245) = (v332, v453, v330, v331);
									continue 'l42;
								} else {
									(v251, v252) = (v330, v331);
									break 'b43;
								}
							} else {
								(v251, v252) = (v330, v331);
								break 'b43;
							}
						} else {
							(v251, v252) = (v330, v331);
							break 'b43;
						}
					}
				} else {
					(v251, v252) = (v16, v38);
					break 'b43;
				}
			}
			v253 = bic_r(v10, v251);
			v254 = if any(&v253) { false } else { v252 };
			v59 = v254;
			break 'b3;
		}
	}
	return v59;
}

/// `ord_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia4348473574ddd7e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v11 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = ie1e84c32a40698e5(cx, fp.wrapping_add(7680), v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, splat(a4 as u32));
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia43773b9670851c1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = iae5209cdf4b927cb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wv_hole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia47643895cfdaf66(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v38: R<4>;
	let mut v44: u32;
	let mut v47: u32;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, 0u32);
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(splat(v26 as u32), v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					'b10: {
						v38 = add64(a0, cat_w(add_r(v21, splat(4u32.wrapping_mul(v26) as u32)), R([vdupq_n_u32(0); 2])));
						if ((v26 == 0u32)) {
							v44 = 4294967295u32;
							break 'b10;
						} else {
							v44 = 0u32;
							break 'b10;
						}
					}
					sta_u32(v38, v31, splat(v44 as u32));
					if v32 {
						v47 = v26.wrapping_add(1u32);
						(v25, v26) = (v31, v47);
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
		ibedbf048a6b67a51(cx, fp.wrapping_add(0), v1, v9, a1);
		return ;
	}
}

/// `wv_chain_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia47d038adc798a78(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v13 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), a1));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v17 = add_r(v16, splat(20u32 as u32));
	v20 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v17), 1);
	v22 = ceq_r(v20, splat(3u32 as u32));
	v23 = bic_r(v1, v22);
	v25 = ceq_r(v20, splat(4u32 as u32));
	v26 = bic_r(v23, v25);
	return bsl_r(v23, bsl_r(v26, splat(0u32 as u32), splat(2u32 as u32)), splat(1u32 as u32));
}

