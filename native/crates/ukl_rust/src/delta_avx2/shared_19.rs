//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_search`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3227009a07573bb0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v14: R<1>;
	let mut v19: bool;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v124: bool;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v105: u32;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v126: R<2>;
	let mut v735: u64;
	let mut v128: R<2>;
	let mut v736: u64;
	let mut v130: R<2>;
	let mut v737: u64;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v156: u32;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v205: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v607: R<1>;
	let mut v612: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v237: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v239: R<1>;
	let mut v604: R<1>;
	let mut v627: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v629: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: R<1>;
	let mut v302: bool;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v304: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v656: bool;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v663: R<2>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v658: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v338: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v677: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v692: bool;
	let mut v296: u32;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v394: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v699: u32;
	let mut v700: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v358: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v701: u64;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v709: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<2>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v714: R<1>;
	let mut v718: R<2>;
	let mut v722: R<1>;
	let mut v725: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v383: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v428: R<1>;
	let mut v375: R<2>;
	let mut v738: u64;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v727: u32;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v601: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<2>;
	let mut v739: u64;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v487: R<2>;
	let mut v742: u64;
	let mut v488: R<2>;
	let mut v489: u64;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: u64;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v502: R<2>;
	let mut v506: R<2>;
	let mut v511: R<2>;
	let mut v513: R<1>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v525: R<2>;
	let mut v744: u64;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v745: u64;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<2>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v743: u64;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v566: R<2>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v580: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v595: R<2>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 1]);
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
							v67 = i76e3165a7c270cd3(cx, fp.wrapping_add(18944), v63, a0, a1, splat(v38 as u32));
							v69 = bsl_r(v63, ceq_r(v67, R([vdupq_n_u32(0); 1])), v61);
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
								v98 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v40), R([vdupq_n_u32(0); 1])));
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
					v119 = R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v45.0[r], vdupq_n_u32(31)))) }]);
					(v122, v123) = (v113, 0u32);
					'l17: loop {
						'b27: {
							v124 = any(&v122);
							if v124 {
								v142 = clt_r(splat(v123 as u32), v119);
								v143 = and_r(v122, v142);
								v144 = any(&v143);
								if v144 {
									sta_u64(add64(a3, cat_w(add_r(a4, splat(24u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v143, splat64(18446744073709551615u64 as u64));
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
						v735 = (fp as u64).wrapping_add(10496);
						{ let v: R<2> = a2; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v128 = fla((fp as u64).wrapping_add(10752), 4);
						v736 = (fp as u64).wrapping_add(10752);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v130 = fla((fp as u64).wrapping_add(11008), 4);
						v737 = (fp as u64).wrapping_add(11008);
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v132 = i50eeafbcb8db5c16(cx, fp.wrapping_add(18944), v113, a0, a1, v735, v736, v737);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 1]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v160 = iedf00ea721c5ae7f(cx, fp.wrapping_add(18944), v138, a3, a4, v45, v159);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(a3, cat_w(v162, R([vdupq_n_u32(0); 1])));
							v165 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							sta_u64_o(v164, v138, v165);
							v169 = add64(a3, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v170 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							sta_u64_o(v169, v138, v170);
							v174 = add64(a3, cat_w(add_r(v162, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v175 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							sta_u64_o(v174, v138, v175);
							v177 = add_r(a4, splat(98304u32 as u32));
							sta_u32_o(add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 1]))), v138, splat(4294967295u32 as u32));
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
												v208 = lda_u64(add64(a3, cat_w(v205, R([vdupq_n_u32(0); 1]))), v200);
												v210 = eq64(v208, splat64(18446744073709551615u64 as u64));
												v211 = and_r(v200, v210);
												v212 = bic_r(v200, v211);
												v213 = bic_r(v212, v187);
												v214 = any(&v213);
												if v214 {
													v220 = lda_u64(add64(a3, cat_w(add_r(v205, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v224 = lda_u64(add64(a3, cat_w(add_r(v205, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													(v234, v235, v236) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v237 = any(&v234);
															if v237 {
																v242 = clt_r(splat(v235 as u32), v45);
																v243 = and_r(v234, v242);
																v244 = any(&v243);
																if v244 {
																	'b64: {
																		v251 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v235 as u32)), R([vdupq_n_u32(0); 1]))), v243);
																		v252 = v251;
																		v255 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v186.0[r], vdupq_n_s32(-(((v235 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																		v260 = and_r(v255, eq64(and_r(shrv64(v224, and_r(lo::<1, 2>(cat_w(v251, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v261 = v260;
																		v262 = and_r(v243, v261);
																		v263 = any(&v262);
																		if v263 {
																			'b70: {
																				v266 = ib0a85a2b8dcad678(cx, fp.wrapping_add(29184), v262, a0, a1, v252);
																				v267 = ceq_r(v266, R([vdupq_n_u32(0); 1]));
																				v268 = v267;
																				v269 = bic_r(v262, v268);
																				v270 = any(&v269);
																				if v270 {
																					v278 = i55dbd738cd0384b5(cx, fp.wrapping_add(29184), v269, a0, a1, v252, v224);
																					v279 = bsl_r(v269, v278, v267);
																					v282 = v279;
																					break 'b70;
																				} else {
																					v282 = v267;
																					break 'b70;
																				}
																			}
																			v283 = bsl_r(v262, v282, v260);
																			v273 = v283;
																			break 'b64;
																		} else {
																			v273 = v260;
																			break 'b64;
																		}
																	}
																	'b78: {
																		v274 = v273;
																		v275 = and_r(v243, v274);
																		v276 = any(&v275);
																		if v276 {
																			v285 = i88f8af03be0cd9fb(cx, fp.wrapping_add(18944), v275, a0, a1, v252, v224);
																			v286 = bsl_r(v275, v285, v273);
																			v289 = v286;
																			break 'b78;
																		} else {
																			v289 = v273;
																			break 'b78;
																		}
																	}
																	v290 = v289;
																	v291 = and_r(v243, v290);
																	v292 = bsl_r(v291, splat(if true { u32::MAX } else { 0 }), v236);
																	v293 = bic_r(v243, v187);
																	v294 = any(&v293);
																	if v294 {
																		v296 = v235.wrapping_add(1u32);
																		(v234, v235, v236) = (v293, v296, v292);
																		continue 'l42;
																	} else {
																		v239 = v292;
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
														(v299, v300, v301) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b75: {
																v302 = any(&v299);
																if v302 {
																	v307 = clt_r(splat(v300 as u32), v45);
																	v308 = and_r(v299, v307);
																	v309 = any(&v308);
																	if v309 {
																		'b90: {
																			v316 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v300 as u32)), R([vdupq_n_u32(0); 1]))), v308);
																			v317 = v316;
																			v320 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v186.0[r], vdupq_n_s32(-(((v300 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																			v325 = orr_r(v320, ne64(and_r(shrv64(v224, and_r(lo::<1, 2>(cat_w(v316, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v326 = v325;
																			v327 = bic_r(v308, v326);
																			v328 = any(&v327);
																			if v328 {
																				'b96: {
																					v331 = ib0a85a2b8dcad678(cx, fp.wrapping_add(29184), v327, a0, a1, v317);
																					v332 = ceq_r(v331, R([vdupq_n_u32(0); 1]));
																					v333 = v332;
																					v334 = bic_r(v327, v333);
																					v335 = any(&v334);
																					if v335 {
																						v345 = i55dbd738cd0384b5(cx, fp.wrapping_add(29184), v334, a0, a1, v317, v224);
																						v346 = bsl_r(v334, v345, v332);
																						v349 = v346;
																						break 'b96;
																					} else {
																						v349 = v332;
																						break 'b96;
																					}
																				}
																				v351 = bsl_r(v327, ceq_r(v349, R([vdupq_n_u32(0); 1])), v325);
																				v338 = v351;
																				break 'b90;
																			} else {
																				v338 = v325;
																				break 'b90;
																			}
																		}
																		'b105: {
																			v339 = v338;
																			v340 = and_r(v308, v339);
																			v341 = bic_r(v308, v340);
																			v342 = bic_r(v341, v187);
																			v343 = any(&v342);
																			if v343 {
																				'b110: {
																					v353 = v239;
																					v354 = and_r(v342, v353);
																					v355 = any(&v354);
																					if v355 {
																						v362 = i88f8af03be0cd9fb(cx, fp.wrapping_add(18944), v354, a0, a1, v317, v224);
																						v364 = bsl_r(v354, ceq_r(v362, R([vdupq_n_u32(0); 1])), v239);
																						v367 = v364;
																						break 'b110;
																					} else {
																						v367 = v239;
																						break 'b110;
																					}
																				}
																				v368 = v367;
																				v369 = and_r(v342, v368);
																				v370 = orr_r(v340, v369);
																				v371 = bic_r(v342, v370);
																				v372 = bic_r(v371, v187);
																				v373 = any(&v372);
																				if v373 {
																					v375 = fla((fp as u64).wrapping_add(13824), 4);
																					v738 = (fp as u64).wrapping_add(13824);
																					v376 = i3697b0f15d10b7d5(cx, fp.wrapping_add(18944), v372, a0, a1, v317, v224, v738);
																					v378 = cne_r(v376, splat(0u32 as u32));
																					v379 = and_r(v372, v378);
																					v380 = bsl_r(v379, splat(if true { u32::MAX } else { 0 }), v301);
																					v358 = v380;
																					break 'b105;
																				} else {
																					v358 = v301;
																					break 'b105;
																				}
																			} else {
																				v358 = v301;
																				break 'b105;
																			}
																		}
																		v359 = bic_r(v308, v187);
																		v360 = any(&v359);
																		if v360 {
																			v383 = v300.wrapping_add(1u32);
																			(v299, v300, v301) = (v359, v383, v358);
																			continue 'l58;
																		} else {
																			v304 = v358;
																			break 'b75;
																		}
																	} else {
																		v304 = v301;
																		break 'b75;
																	}
																} else {
																	v304 = v301;
																	break 'b75;
																}
															}
															if v214 {
																(v388, v389, v390, v391, v392, v393) = (v213, 0u32, v187, v188, v189, v190);
																'l91: loop {
																	v394 = any(&v388);
																	if v394 {
																		v397 = clt_r(splat(v389 as u32), v45);
																		v398 = and_r(v388, v397);
																		v399 = any(&v398);
																		if v399 {
																			'b120: {
																				v406 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v389 as u32)), R([vdupq_n_u32(0); 1]))), v398);
																				v407 = v406;
																				v410 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v186.0[r], vdupq_n_s32(-(((v389 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																				v411 = cat_w(v406, R([vdupq_n_u32(0); 1]));
																				v415 = orr_r(v410, ne64(and_r(shrv64(v224, and_r(lo::<1, 2>(v411), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v416 = v415;
																				v417 = bic_r(v398, v416);
																				v418 = any(&v417);
																				if v418 {
																					'b123: {
																						v421 = ib0a85a2b8dcad678(cx, fp.wrapping_add(29184), v417, a0, a1, v407);
																						v422 = ceq_r(v421, R([vdupq_n_u32(0); 1]));
																						v423 = v422;
																						v424 = bic_r(v417, v423);
																						v425 = any(&v424);
																						if v425 {
																							v435 = i55dbd738cd0384b5(cx, fp.wrapping_add(29184), v424, a0, a1, v407, v224);
																							v436 = bsl_r(v424, v435, v422);
																							v439 = v436;
																							break 'b123;
																						} else {
																							v439 = v422;
																							break 'b123;
																						}
																					}
																					v441 = bsl_r(v417, ceq_r(v439, R([vdupq_n_u32(0); 1])), v415);
																					v428 = v441;
																					break 'b120;
																				} else {
																					v428 = v415;
																					break 'b120;
																				}
																			}
																			'b130: {
																				v429 = v428;
																				v430 = and_r(v398, v429);
																				v431 = bic_r(v398, v430);
																				v432 = bic_r(v431, v390);
																				v433 = any(&v432);
																				if v433 {
																					'b133: {
																						v443 = v239;
																						v444 = and_r(v432, v443);
																						v445 = any(&v444);
																						if v445 {
																							v455 = i88f8af03be0cd9fb(cx, fp.wrapping_add(18944), v444, a0, a1, v407, v224);
																							v457 = bsl_r(v444, ceq_r(v455, R([vdupq_n_u32(0); 1])), v239);
																							v460 = v457;
																							break 'b133;
																						} else {
																							v460 = v239;
																							break 'b133;
																						}
																					}
																					v461 = v460;
																					v462 = and_r(v432, v461);
																					v463 = orr_r(v430, v462);
																					v464 = bic_r(v432, v463);
																					v465 = bic_r(v464, v390);
																					v466 = any(&v465);
																					if v466 {
																						'b140: {
																							v468 = v304;
																							v469 = and_r(v465, v468);
																							v470 = any(&v469);
																							if v470 {
																								v473 = fla((fp as u64).wrapping_add(13824), 4);
																								v739 = (fp as u64).wrapping_add(13824);
																								v474 = i3697b0f15d10b7d5(cx, fp.wrapping_add(18944), v469, a0, a1, v407, v224, v739);
																								v476 = bsl_r(v469, ceq_r(v474, splat(0u32 as u32)), v304);
																								v479 = v476;
																								break 'b140;
																							} else {
																								v479 = v304;
																								break 'b140;
																							}
																						}
																						v480 = v479;
																						v481 = and_r(v465, v480);
																						v482 = orr_r(v463, v481);
																						v483 = bic_r(v465, v482);
																						v484 = bic_r(v483, v390);
																						v485 = any(&v484);
																						if v485 {
																							'b145: {
																								v487 = fla((fp as u64).wrapping_add(14080), 4);
																								v742 = (fp as u64).wrapping_add(14080);
																								v488 = fla((fp as u64).wrapping_add(15616), 4);
																								v489 = (l64(a0)[first(&v484) & 7] as u64);
																								v491 = eq64(a0, splat64(v489 as u64));
																								v492 = bic_r(v484, v491);
																								v493 = (l64(a1)[first(&v484) & 7] as u64);
																								v495 = eq64(a1, splat64(v493 as u64));
																								v496 = bic_r(v484, v495);
																								v497 = orr_r(v492, v496);
																								v498 = any(&v497);
																								if v498 {
																									i7b077b8d39f80d89(cx, fp.wrapping_add(18944), v484, a0, a1, v407, v224);
																									v502 = fla((fp as u64).wrapping_add(33280), 4);
																									cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(33280), &v484, 48);
																									break 'b145;
																								} else {
																									i25bc121fc95ba67b(cx, fp.wrapping_add(18944), v484, v489, v493, v407, v224);
																									v506 = fla((fp as u64).wrapping_add(33280), 4);
																									cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(33280), &v484, 48);
																									break 'b145;
																								}
																							}
																							cpyw((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(15616), &v484, 48);
																							v511 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																							v513 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																							v514 = bsl_w(v484, v511, v391);
																							v515 = bsl_r(v484, v513, v392);
																							v517 = ceq_r(v515, splat(0u32 as u32));
																							v518 = and_r(v484, v517);
																							v519 = bsl_r(v518, splat(if false { u32::MAX } else { 0 }), v393);
																							v520 = orr_r(v390, v518);
																							v521 = bic_r(v484, v482);
																							v522 = bic_r(v521, v520);
																							v523 = any(&v522);
																							if v523 {
																								'b150: {
																									v525 = fla((fp as u64).wrapping_add(17152), 4);
																									v744 = (fp as u64).wrapping_add(17152);
																									v526 = i1476a09e7b4688cc(cx, fp.wrapping_add(18944), v522, v742, v208, v220);
																									{ let v: R<2> = v526; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v522, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v522, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																									v528 = fla((fp as u64).wrapping_add(17408), 4);
																									v745 = (fp as u64).wrapping_add(17408);
																									v529 = ge64(splat64(4294967295u64 as u64), v220);
																									v532 = and_r(v529, ge64(splat64(4294967295u64 as u64), v514));
																									v533 = and_r(v522, v532);
																									v535 = shr64(mul64(v220, v514), (16u64 as u32) % 64);
																									v536 = bic_r(v522, v482);
																									v537 = bic_r(v536, v533);
																									v538 = any(&v537);
																									if v538 {
																										v542 = ge64(v220, v514);
																										v543 = bic_r(v537, v542);
																										v544 = bsl_w(v543, v514, v220);
																										v545 = bsl_w(v543, v220, v514);
																										v547 = if5da3d5a5da37f56(cx, fp.wrapping_add(20480), v537, shr64(v544, (16u64 as u32) % 64), v545);
																										v548 = bsl_w(v537, v547, v535);
																										v551 = v548;
																										break 'b150;
																									} else {
																										v551 = v535;
																										break 'b150;
																									}
																								}
																								{ let v: R<2> = v551; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v522, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v522, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																								v553 = fla((fp as u64).wrapping_add(17664), 4);
																								v743 = (fp as u64).wrapping_add(17664);
																								{ let v: R<2> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v411), splat(63)))); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v522, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v522, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																								v557 = i50eeafbcb8db5c16(cx, fp.wrapping_add(18944), v522, a0, a1, v743, v744, v745);
																								v559 = ceq_r(v557, R([vdupq_n_u32(0); 1]));
																								v560 = and_r(v522, v559);
																								v561 = bsl_r(v560, splat(if false { u32::MAX } else { 0 }), v519);
																								v562 = orr_r(v520, v560);
																								v563 = bic_r(v536, v562);
																								v564 = any(&v563);
																								if v564 {
																									v566 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																									v567 = iedf00ea721c5ae7f(cx, fp.wrapping_add(18944), v563, a3, a4, v45, v566);
																									v569 = add_r(a4, mul_r(splat(24u32 as u32), v567));
																									v570 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																									v572 = add64(a3, cat_w(v569, R([vdupq_n_u32(0); 1])));
																									v573 = lda_u64(v572, v563);
																									v575 = lt64(v570, v573);
																									v576 = and_r(v563, v575);
																									v577 = any(&v576);
																									if v577 {
																										v580 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																										sta_u64(v572, v576, v580);
																										v584 = add64(a3, cat_w(add_r(v569, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v585 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																										sta_u64(v584, v576, v585);
																										v589 = add64(a3, cat_w(add_r(v569, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v590 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																										sta_u64(v589, v576, v590);
																										v595 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v567)), R([vdupq_n_u32(0); 1])));
																										sta_u32(v595, v576, orr_r(v186, splat(v389.wrapping_shl(16u32 as u32) as u32)));
																										(v448, v449, v450, v451) = (v562, v514, v515, v561);
																										break 'b130;
																									} else {
																										(v448, v449, v450, v451) = (v562, v514, v515, v561);
																										break 'b130;
																									}
																								} else {
																									(v448, v449, v450, v451) = (v562, v514, v515, v561);
																									break 'b130;
																								}
																							} else {
																								(v448, v449, v450, v451) = (v520, v514, v515, v519);
																								break 'b130;
																							}
																						} else {
																							(v448, v449, v450, v451) = (v390, v391, v392, v393);
																							break 'b130;
																						}
																					} else {
																						(v448, v449, v450, v451) = (v390, v391, v392, v393);
																						break 'b130;
																					}
																				} else {
																					(v448, v449, v450, v451) = (v390, v391, v392, v393);
																					break 'b130;
																				}
																			}
																			v452 = bic_r(v398, v448);
																			v453 = any(&v452);
																			if v453 {
																				v601 = v389.wrapping_add(1u32);
																				(v388, v389, v390, v391, v392, v393) = (v452, v601, v448, v449, v450, v451);
																				continue 'l91;
																			} else {
																				(v227, v228, v229, v230) = (v448, v449, v450, v451);
																				break 'b43;
																			}
																		} else {
																			(v227, v228, v229, v230) = (v390, v391, v392, v393);
																			break 'b43;
																		}
																	} else {
																		(v227, v228, v229, v230) = (v390, v391, v392, v393);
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
												v604 = add_r(v186, splat(1u32 as u32));
												(v185, v186, v187, v188, v189, v190) = (v231, v604, v227, v228, v229, v230);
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
									v607 = sub_r(v119, splat(1u32 as u32));
									v612 = lda_u64_o(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v607)), R([vdupq_n_u32(0); 1]))), v195);
									v614 = eq64(v612, splat64(18446744073709551615u64 as u64));
									v615 = and_r(v195, v614);
									v616 = bsl_r(v615, splat(if false { u32::MAX } else { 0 }), v194);
									v617 = orr_r(v193, v615);
									v618 = bic_r(v195, v617);
									v619 = any(&v618);
									if v619 {
										(v624, v625, v626) = (v618, v607, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v627 = any(&v624);
												if v627 {
													v634 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v625)), R([vdupq_n_u32(0); 1])));
													v635 = lda_u32(v634, v624);
													v637 = cne_r(v635, splat(4294967295u32 as u32));
													v638 = and_r(v624, v637);
													v639 = any(&v638);
													if v639 {
														v643 = bsl_r(v638, add_r(v626, splat(1u32 as u32)), v626);
														v644 = bic_r(v638, v617);
														v645 = any(&v644);
														if v645 {
															v648 = lda_u32(v634, v644);
															v649 = and_r(v648, splat(65535u32 as u32));
															(v624, v625, v626) = (v644, v649, v643);
															continue 'l50;
														} else {
															v629 = v643;
															break 'b61;
														}
													} else {
														v629 = v626;
														break 'b61;
													}
												} else {
													v629 = v626;
													break 'b61;
												}
											}
											(v652, v653, v654, v655) = (v618, v607, v629, splat64(0u64 as u64));
											'l69: loop {
												'b85: {
													v656 = any(&v652);
													if v656 {
														v663 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v653)), R([vdupq_n_u32(0); 1])));
														v664 = lda_u32(v663, v652);
														v666 = cne_r(v664, splat(4294967295u32 as u32));
														v667 = and_r(v652, v666);
														v668 = any(&v667);
														if v668 {
															v671 = add_r(a4, splat(114688u32 as u32));
															v672 = lda_u32(v663, v667);
															v677 = lda_u8(add64(a3, cat_w(add_r(v671, R([{ let r = 0usize; vshlq_u32(v672.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }])), R([vdupq_n_u32(0); 1]))), v667);
															v679 = bsl_r(v667, sub_r(v654, splat(1u32 as u32)), v654);
															v681 = lda_u32(add64(a1, splat64(56u64 as u64)), v667);
															sta_u8(add64(a5, cat_w(add_r(add_r(v681, splat(24u32 as u32)), v679), R([vdupq_n_u32(0); 1]))), v667, v677);
															v690 = bsl_w(v667, orr_r(v655, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v677, R([vdupq_n_u32(0); 1]))), splat(63)))), v655);
															v691 = bic_r(v667, v617);
															v692 = any(&v691);
															if v692 {
																v695 = lda_u32(v663, v691);
																v696 = and_r(v695, splat(65535u32 as u32));
																(v652, v653, v654, v655) = (v691, v696, v679, v690);
																continue 'l69;
															} else {
																v658 = v690;
																break 'b85;
															}
														} else {
															v658 = v655;
															break 'b85;
														}
													} else {
														v658 = v655;
														break 'b85;
													}
												}
												'b102: {
													if v619 {
														(v699, v700) = (0u32, v629);
														'l101: loop {
															'b115: {
																v701 = (v699 as u64);
																v705 = eq64(and_r(shr64(v658, (v701 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v706 = and_r(v618, v705);
																v707 = any(&v706);
																if v707 {
																	v714 = lda_u32(add64(a1, splat64(56u64 as u64)), v706);
																	v718 = add64(a5, cat_w(add_r(add_r(v714, splat(24u32 as u32)), v700), R([vdupq_n_u32(0); 1])));
																	sta_u8(v718, v706, splat(((v699 as u8)) as u32));
																	v722 = bsl_r(v706, add_r(v700, splat(1u32 as u32)), v700);
																	v725 = v722;
																	break 'b115;
																} else {
																	v725 = v700;
																	break 'b115;
																}
															}
															if v619 {
																v727 = v699.wrapping_add(1u32);
																if v619 {
																	if ((v727 < 64u32)) {
																		(v699, v700) = (v727, v725);
																		continue 'l101;
																	} else {
																		break 'b102;
																	}
																} else {
																	break 'b102;
																}
															} else {
																break 'b102;
															}
														}
													} else {
														break 'b102;
													}
												}
												v709 = bsl_r(v618, splat(if true { u32::MAX } else { 0 }), v616);
												v117 = v709;
												break 'b14;
											}
										}
									} else {
										v117 = v616;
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

/// `src_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32371748ccd95453(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v27: R<1>;
	let mut v57: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v10 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32_o(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22) = (v1, 0u32, splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = lda_u64(v14, v32);
					v40 = lda_u8(add64(v36, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v32);
					v41 = v40;
					v42 = ia589f3a32d7624ea(cx, fp.wrapping_add(9216), v32, a0, a1, v41);
					v43 = ia589f3a32d7624ea(cx, fp.wrapping_add(9216), v32, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v32, v45);
					v48 = lt64s(v42, v43);
					v49 = bic_r(v46, v48);
					v51 = bsl_r(v46, bsl_r(v49, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v52 = orr_r(v22, v46);
					v53 = bic_r(v32, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v53, v57, v51, v52);
						continue 'l1;
					} else {
						(v25, v26) = (v52, v51);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i325d9e6a28881778(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, R([{ let r = 0usize; vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = id7877f4a81529438(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3277ac9a8f11d833(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v15);
			v29 = ia589f3a32d7624ea(cx, fp.wrapping_add(9216), v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i87b975794be8ea85(cx, fp.wrapping_add(10752), v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3290f5948c17825c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v74: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(180u64 as u64));
			v20 = lda_u32(v19, v2);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v2, v22);
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((fp as u64).wrapping_add(8960), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((fp as u64).wrapping_add(40704), 368);
					v34 = fla((fp as u64).wrapping_add(52480), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i12b1d164e3362e19(cx, fp.wrapping_add(76288), v24, a0, v32);
						v43 = fla((fp as u64).wrapping_add(94208), 368);
						cpyb((fp as u64).wrapping_add(52480), (fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					} else {
						i2038aa69780055a3(cx, fp.wrapping_add(76288), v24, v35, v32);
						v47 = fla((fp as u64).wrapping_add(94208), 368);
						cpyb((fp as u64).wrapping_add(52480), (fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40704), (fp as u64).wrapping_add(52480), &v24, 368);
				v51 = fla((fp as u64).wrapping_add(41008), 368);
				stj_u32(v24, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 368)) as *mut u8);
				v53 = fla((fp as u64).wrapping_add(40984), 368);
				stj_u64(v24, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 368)) as *mut u8);
				v55 = fla((fp as u64).wrapping_add(40968), 368);
				stj_u64(v24, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 368)) as *mut u8);
				v57 = fla((fp as u64).wrapping_add(40976), 368);
				stj_u64(v24, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 368)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(64512), 368);
				cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40704), &v24, 368);
				v61 = fla((fp as u64).wrapping_add(20736), 368);
				cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(64512), &v24, 368);
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v24, 368);
				v64 = id2759e3051c36eeb(cx, fp.wrapping_add(33792), v24, v31);
				(v66, v67, v68, v69, v70) = (v24, v64, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v71 = any(&v66);
						if v71 {
							v77 = cne_r(v67, splat(4294967295u32 as u32));
							v78 = and_r(v66, v77);
							v79 = any(&v78);
							if v79 {
								'b17: {
									v82 = lda_u32(v19, v78);
									v83 = iaaef0555156b2dbf(cx, fp.wrapping_add(33792), v78, a0, v82, v67, splat(2u32 as u32));
									v84 = lda_u32(v19, v78);
									v85 = iaaef0555156b2dbf(cx, fp.wrapping_add(33792), v78, a0, v84, v67, splat(3u32 as u32));
									v86 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
									v87 = v86;
									v88 = and_r(v78, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lt64s(a4, v83);
										v93 = eq64(a4, v83);
										v98 = bsl_r(v88, ceq_r(orr_r(v92, and_r(v93, lt64s(a5, v85))), R([vdupq_n_u32(0); 1])), v86);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v86;
										break 'b17;
									}
								}
								'b22: {
									v102 = v101;
									v103 = and_r(v78, v102);
									v104 = bic_r(v78, v103);
									v105 = bic_r(v104, v23);
									v106 = any(&v105);
									if v106 {
										'b23: {
											v108 = ceq_r(v68, splat(4294967295u32 as u32));
											v109 = v108;
											v110 = bic_r(v105, v109);
											v111 = any(&v110);
											if v111 {
												v120 = lt64s(v83, v69);
												v121 = eq64(v83, v69);
												v125 = bsl_r(v110, orr_r(v120, and_r(v121, lt64s(v85, v70))), v108);
												v128 = v125;
												break 'b23;
											} else {
												v128 = v108;
												break 'b23;
											}
										}
										v129 = v128;
										v130 = and_r(v105, v129);
										v131 = bsl_r(v130, v67, v68);
										v132 = bsl_w(v130, v83, v69);
										v133 = bsl_w(v130, v85, v70);
										(v114, v115, v116) = (v131, v132, v133);
										break 'b22;
									} else {
										(v114, v115, v116) = (v68, v69, v70);
										break 'b22;
									}
								}
								v117 = bic_r(v78, v23);
								v118 = any(&v117);
								if v118 {
									v135 = id2759e3051c36eeb(cx, fp.wrapping_add(33792), v117, v31);
									(v66, v67, v68, v69, v70) = (v117, v135, v114, v115, v116);
									continue 'l9;
								} else {
									v73 = v114;
									break 'b14;
								}
							} else {
								v73 = v68;
								break 'b14;
							}
						} else {
							v73 = v68;
							break 'b14;
						}
					}
					v74 = bsl_r(v24, v73, splat(4294967295u32 as u32));
					v29 = v74;
					break 'b5;
				}
			} else {
				v29 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v27 = id7103c5d608f5d3c(cx, fp.wrapping_add(0), v2, v13, a1, a2, a3, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3366ae87bd1ac35b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i336bede90e51d071(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v120: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v127: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: u32;
	let mut v167: u64;
	'b3: {
		v7 = k;
		v52 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v55 = (fp as u64).wrapping_add(17664);
		i51982775fbd0472d(cx, fp.wrapping_add(29696), v7, a1);
		v57 = (fp as u64).wrapping_add(45568);
		core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 216);
		v60 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = v60.wrapping_add(v62).wrapping_mul(a2);
		v67 = (!63u32);
		v69 = ((383u32 & v67)).wrapping_add(4194304u32);
		v72 = v52.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v76 = (v69.wrapping_add(8u32.wrapping_mul(v52)).wrapping_add(63u32) & v67);
		v81 = (v76.wrapping_add(8u32.wrapping_mul(v72.wrapping_add(1u32))).wrapping_add(63u32) & v67);
		v88 = (v81.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v52.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v67);
		v92 = (v88.wrapping_add(8u32.wrapping_mul(v66)).wrapping_add(63u32) & v67);
		v93 = 4u32.wrapping_mul(v66);
		v96 = (v92.wrapping_add(v93).wrapping_add(63u32) & v67);
		v99 = (v96.wrapping_add(v93).wrapping_add(63u32) & v67);
		v101 = (((v54.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (((v54.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v104 = a2.wrapping_add(128u32);
		v106 = v104.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v107 = v104.checked_div(128u32).unwrap_or(0);
		v108 = (v103 == 2u32);
		if v108 {
			v112 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v115 = v112;
			break 'b3;
		} else {
			v115 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v103 == 0u32)) {
			v122 = 0u32;
			break 'b6;
		} else {
			v120 = v101.wrapping_add(2u32.wrapping_mul(v62));
			v122 = v120;
			break 'b6;
		}
	}
	'b9: {
		if v108 {
			v125 = 2u32.wrapping_mul(v101).wrapping_mul(v115);
			v131 = v125;
			break 'b9;
		} else {
			v127 = 4u32.wrapping_mul(v101);
			v129 = v127.wrapping_add(6u32.wrapping_mul(v64));
			v131 = v129;
			break 'b9;
		}
	}
	v136 = (v99.wrapping_add(384u32.wrapping_mul(v122).wrapping_mul(v106)).wrapping_add(63u32) & v67);
	v141 = (v136.wrapping_add(768u32.wrapping_mul(v122).wrapping_mul(v115)).wrapping_add(63u32) & v67);
	v146 = (v141.wrapping_add(128u32.wrapping_mul(v64).wrapping_mul(v107)).wrapping_add(63u32) & v67);
	v150 = (v146.wrapping_add(256u32.wrapping_mul(v64)).wrapping_add(63u32) & v67);
	v151 = 4u32.wrapping_mul(v62);
	v156 = (v150.wrapping_add(v151.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v67);
	v161 = (v156.wrapping_add(8u32.wrapping_mul(v62).wrapping_mul(a2)).wrapping_add(63u32) & v67);
	v162 = v161.wrapping_add(64u32);
	v166 = (v162.wrapping_add(32u32.wrapping_mul(v131)).wrapping_add(63u32) & v67);
	v167 = (fp as u64).wrapping_add(26112);
	(((v167.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v167.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v69);
	(((v167.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v76);
	(((v167.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v81);
	(((v167.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v88);
	(((v167.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v92);
	(((v167.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v96);
	(((v167.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v166);
	(((v167.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v99);
	(((v167.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v136);
	(((v167.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v141);
	(((v167.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v146);
	(((v167.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v150);
	(((v167.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v156);
	(((v167.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v161);
	(((v167.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v167.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v101);
	(((v167.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v103);
	(((v167.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v167.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v167.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	(((v167.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v106);
	(((v167.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v167.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v115);
	(((v167.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v122);
	return ;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3393c0692a032184(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v16: i64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v16 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = ifd3d334d5ffe1b72(cx, fp.wrapping_add(19968), v3, a0, v14, v16, a2);
		v19 = i644a3c7a633dea71(cx, fp.wrapping_add(19968), v3, a0, v12, v18, 4u32);
		v21 = (((v17.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v23 = ne64(v19, splat64(((v21 as i64)) as u64));
		v24 = v23;
		v25 = and_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			v29 = (((v17.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v32 = bsl_r(v25, ne64(v19, splat64(((v29 as i64)) as u64)), v23);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v23;
			break 'b3;
		}
	}
	'b6: {
		v36 = v35;
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v41 = (((v17.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v44 = bsl_r(v37, ne64(v19, splat64(((v41 as i64)) as u64)), v35);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v35;
			break 'b6;
		}
	}
	return v47;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33c69f8ef30b607c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((fp as u64).wrapping_add(1536), 24);
	zrob((fp as u64).wrapping_add(1536), &v3, 24);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(1536)).wrapping_add(j as u64 * 24)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ldg_u32_o(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((fp as u64).wrapping_add(1544)).wrapping_add(j as u64 * 24)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((fp as u64).wrapping_add(1548)).wrapping_add(j as u64 * 24)) as *mut u8);
	v43 = fla((fp as u64).wrapping_add(1552), 24);
	stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1552)).wrapping_add(j as u64 * 24)) as *mut u8);
	v45 = fla((fp as u64).wrapping_add(2560), 24);
	cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33db0c47c69d15d1(cx: Cx) {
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
	i6250741b64ec55c4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33fb61055eb0d479(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v25: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u64;
	let mut v43: bool;
	let mut v46: bool;
	let mut v34: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i25373c793e61d841(cx, fp.wrapping_add(4608), v1, v10);
		if ((v12 < v13)) {
			(v16, v17) = (v12, v13);
			'l3: loop {
				'b9: {
					v19 = v16.wrapping_add(v17).checked_div(2u32).unwrap_or(0);
					v20 = i0ab8d8ba84b44132(cx, fp.wrapping_add(6144), v1, v10, 0u32, v19, 0u32, 0u64);
					if ((((v20 as i64)) < a1)) {
						v29 = v19.wrapping_add(1u32);
						(v32, v33) = (v29, v17);
						break 'b9;
					} else {
						(v32, v33) = (v16, v19);
						break 'b9;
					}
				}
				v34 = any(&v1);
				if v34 {
					if ((v32 < v33)) {
						(v16, v17) = (v32, v33);
						continue 'l3;
					} else {
						v24 = v32;
						break 'b4;
					}
				} else {
					v24 = v32;
					break 'b4;
				}
			}
		} else {
			v24 = v12;
			break 'b4;
		}
	}
	'b10: {
		v25 = (v24 < v13);
		if v25 {
			v41 = i0ab8d8ba84b44132(cx, fp.wrapping_add(6144), v1, v10, 0u32, v24, 0u32, 0u64);
			v43 = (((v41 as i64)) == a1);
			v46 = v43;
			break 'b10;
		} else {
			v46 = v25;
			break 'b10;
		}
	}
	'b17: {
		if v46 {
			v50 = v24;
			break 'b17;
		} else {
			v50 = 4294967295u32;
			break 'b17;
		}
	}
	return v50;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3405549dae2b05c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34338321aa247f55(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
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
			v26 = ie4110da55625581c(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
			v28 = lo::<1, 2>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<1, 2>(v26);
			v30 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(3072), v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<1, 2>(v30);
			(v37, v38, v39) = (v1, 1u32, v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(splat(v38 as u32), v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i7e17cbdf209b10e7(cx, fp.wrapping_add(3072), v44, a0, a1, a2, v28, splat(v38 as u32), 1u32, 2u32, add_r(sub_r(a3, v29), splat(v38 as u32)));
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
			v33 = ic33996bc12edc626(cx, fp.wrapping_add(0), v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `plan_lines_list_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i345418769c7b4dbc(cx: Cx) {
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
	i6822737a95ec6061(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3465b30143b31796(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = if32143b614476747(cx, fp.wrapping_add(2048), v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

