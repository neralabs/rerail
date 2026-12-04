//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `src_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2450e6d88b0ab3c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v121: R<1>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v90: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v13 = false;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = mul_r(a4, splat(16u32 as u32));
			v27 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v25);
			v29 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v34 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v36 = add_r(v27, sub_r(a5, v29));
			v39 = clt_r(sub_r(a3, v27), v25);
			v40 = bic_r(v0, v39);
			v42 = bsl_r(v40, add_r(v27, v25), a3);
			(v48, v49, v50, v51, v52) = (v0, v27, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v36);
			'l3: loop {
				v53 = any(&v48);
				if v53 {
					v56 = clt_r(v49, v42);
					v57 = and_r(v48, v56);
					v58 = any(&v57);
					if v58 {
						'b12: {
							v62 = ceq_r(v49, v29);
							v63 = and_r(v57, v62);
							v64 = bic_r(v57, v63);
							v65 = any(&v64);
							if v65 {
								v70 = clt_r(sub_r(v42, v49), a4);
								v71 = and_r(v64, v70);
								v72 = bic_r(v64, v70);
								v73 = bsl_r(v71, v42, v50);
								v75 = bsl_r(v72, add_r(v49, a4), v73);
								(v82, v83, v84, v85) = (v64, v49, v75, v51);
								'l11: loop {
									'b19: {
										v86 = any(&v82);
										if v86 {
											v93 = clt_r(v83, v84);
											v94 = and_r(v82, v93);
											v95 = any(&v94);
											if v95 {
												v99 = R(core::array::from_fn(|r| vshlq_u32(add_r(v83, v84).0[r], vdupq_n_s32(-1))));
												v104 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v99)), R([vdupq_n_u32(0); 1]))), v94);
												v105 = i65578fa8c347a93f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v94, a0, v104, v34);
												v106 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v105.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v107 = ceq_r(v105, splat((0i64 as i32) as u32));
												v111 = bsl_r(v94, orr_r(v106, and_r(v107, clt_r(v104, v34))), v85);
												v112 = v111;
												v113 = and_r(v94, v112);
												v114 = bic_r(v94, v112);
												v116 = bsl_r(v113, add_r(v99, splat(1u32 as u32)), v83);
												v117 = bsl_r(v114, v99, v84);
												(v82, v83, v84, v85) = (v94, v116, v117, v111);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v90 = bsl_r(v64, add_r(v52, sub_r(v83, v49)), v52);
									(v78, v79, v80) = (v75, v85, v90);
									break 'b12;
								}
							} else {
								(v78, v79, v80) = (v50, v51, v52);
								break 'b12;
							}
						}
						if v58 {
							v121 = bsl_r(v57, add_r(v49, a4), v49);
							(v48, v49, v50, v51, v52) = (v57, v121, v78, v79, v80);
							continue 'l3;
						} else {
							v46 = v80;
							break 'b4;
						}
					} else {
						v46 = v52;
						break 'b4;
					}
				} else {
					v46 = v52;
					break 'b4;
				}
			}
		} else {
			v44 = i34ef85370b63608b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, a3, a4, a5);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic24eb50333491f71(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v106: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v136: u32;
	let mut v137: bool;
	let mut v151: R<1>;
	let mut v148: u32;
	let mut v149: bool;
	let mut v142: u32;
	let mut v143: bool;
	let mut v152: bool;
	let mut v160: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v333: u64;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: i64;
	let mut v344: R<1>;
	let mut v303: bool;
	let mut v233: u32;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v292: u32;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v351: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v359: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v293: u32;
	let mut v257: bool;
	let mut v364: R<1>;
	let mut v391: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v259: R<1>;
	let mut v367: u32;
	let mut v397: bool;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v400: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v287: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v772: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v751: u32;
	let mut v764: R<2>;
	let mut v767: R<2>;
	let mut v768: R<1>;
	let mut v770: bool;
	let mut v773: R<1>;
	let mut v774: u64;
	let mut v836: bool;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: u32;
	let mut v780: R<1>;
	let mut v794: R<1>;
	let mut v782: u32;
	let mut v787: u32;
	let mut v788: u64;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v470: R<2>;
	let mut v795: u32;
	let mut v803: u64;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v474: R<1>;
	let mut v475: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v540: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v822: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: u32;
	let mut v508: R<2>;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v825: u32;
	let mut v853: u32;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v860: R<2>;
	let mut v861: u32;
	let mut v864: u64;
	let mut v865: u32;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v513: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v723: u64;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v731: R<1>;
	let mut v876: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v878: u32;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v904: R<1>;
	let mut v574: u32;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v732: R<2>;
	let mut v734: u64;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: u32;
	let mut v739: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v743: u32;
	let mut v894: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v897: u32;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v692: u32;
	let mut v667: R<2>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v676: R<2>;
	let mut v680: u32;
	let mut v656: u32;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v687: u64;
	let mut v688: u32;
	let mut v690: u32;
	let mut v703: u32;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as u64);
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v48 = R([vdupq_n_u32(0); 1]);
		v49 = (cx.tg as u64 + 0);
		v50 = (cx.tg as u64 + 272);
		v51 = 0u32;
		v63 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v73 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v69 >= v73)) {
				return;
			} else {
				v78 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v83 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v78 >= v83)) {
					return;
				} else {
					v87 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v92 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v87 >= v92)) {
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
	v97 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v98 = iota(cx.lid0);
	v99 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v100 = (cx.fp as u64 + 16896);
	v101 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v103 = (cx.fp as u64 + 61952);
	{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v20, v18, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v20, v18, v106);
			v114 = v16.wrapping_add((((v106.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v117 = v17.wrapping_add(((v106.wrapping_mul(v65) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = v19.wrapping_add(v123);
			v125 = v20.wrapping_add(v123);
			v126 = v97.wrapping_sub(v110);
			v128 = ceq_r(v98, splat(0u32 as u32));
			v129 = any(&v128);
			if v129 {
				'b17: {
					v131 = v49.wrapping_add(0u64);
					v136 = (((v124.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v137 = (v126 >= v136);
					if v137 {
						v151 = splat(if v137 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v148 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 != 0u32);
							if v149 {
								v160 = splat(if v149 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v156 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v128, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
								v160 = v158;
								break 'b24;
							}
						}
						v162 = (words1(and_r(v160, splat(1)))[first(&v128)] as i32);
						v164 = bsl_r(v128, splat(if ((v162 != 0)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v151 = v164;
						break 'b17;
					}
				}
				'b26: {
					v152 = (words1(v151)[first(&v128)] != 0);
					if v152 {
						v168 = 1u32;
						break 'b26;
					} else {
						v168 = 0u32;
						break 'b26;
					}
				}
				(((v131 as u64)) as *mut u32).write_unaligned(v168);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v142 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v143 = (v142 != 0u32);
		if v143 {
			return;
		} else {
			v173 = (((v114.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v100, v173);
			v175 = (cx.fp as u64 + 45056);
			{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(51712), ..cx }, v14, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v100, v181);
			v184 = (((v179.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v185 = (v184 as u32);
			v190 = (((v174.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
			(v192, v193, v194, v195, v196) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), 4294967295u32);
			'l25: loop {
				v198 = ((v192 < v190));
				if v198 {
					'b33: {
						v200 = add_r(splat(v192 as u32), v98);
						v201 = clt_r(v200, splat(v190 as u32));
						v202 = v201;
						v203 = any(&v202);
						if v203 {
							v210 = bsl_r(v202, splat(420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v193);
							v214 = add_r(v210, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v200), splat(0u32 as u32))));
							v217 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v202, v214), 1);
							v219 = bsl_r(v202, ceq_r(v217, splat(4294967295u32 as u32)), v201);
							(v222, v223) = (v219, v210);
							break 'b33;
						} else {
							(v222, v223) = (v201, v193);
							break 'b33;
						}
					}
					'b41: {
						v224 = v222;
						v225 = bic_r(v14, v224);
						v227 = bsl_r(v225, splat(4294967295u32 as u32), bsl_r(v224, v200, v194));
						v228 = and_r(v98, splat(15));
						v229 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
						v230 = v99.checked_div(16u32).unwrap_or(0);
						if ((v230 <= 1u32)) {
							v233 = { let v = words1(v227); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v240, v241) = (v233, v195);
							break 'b41;
						} else {
							'b48: {
								v235 = { let v = words1(v227); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v237 = ceq_r(v228, splat(0u32 as u32));
								v238 = any(&v237);
								if v238 {
									{ let i = words1(v229); stj_u32(v237, splat(v235 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v251 = fla(cx.fp as u64 + 47104, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 47104)) as *mut u32).add(16 * r), v.0[r]); } }
							(v254, v255, v256) = (v14, v228, v195);
							'l52: loop {
								'b64: {
									v257 = any(&v254);
									if v257 {
										v265 = clt_r(v255, splat(v230 as u32));
										v266 = and_r(v254, v265);
										v267 = any(&v266);
										if v267 {
											v272 = add64(splat64(v49 as u64), mul64(cat_w(v255, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v273 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v266, v255), 4);
											v274 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
											v276 = clt_r(v273, v274);
											v277 = and_r(v266, v276);
											v278 = bic_r(v266, v276);
											v279 = ld_u32(base_on(&v277, 0u64.wrapping_add((v49 as u64))), ix_on(v277, v255), 4);
											v280 = bsl_r(v277, v279, v256);
											v281 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
											v282 = bsl_r(v278, v281, v280);
											{ let i = words1(iota(0)); stj_u32(v266, v282, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v267 {
												v287 = bsl_r(v266, add_r(v255, splat(16u32 as u32)), v255);
												(v254, v255, v256) = (v266, v287, v282);
												continue 'l52;
											} else {
												v259 = v282;
												break 'b64;
											}
										} else {
											v259 = v256;
											break 'b64;
										}
									} else {
										v259 = v256;
										break 'b64;
									}
								}
								v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
								v261 = { let v = words1(v260); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v240, v241) = (v261, v259);
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v240 < v196)) {
							v292 = v240;
							break 'b51;
						} else {
							v292 = v196;
							break 'b51;
						}
					}
					v293 = v192.wrapping_add(v99);
					(v192, v193, v194, v195, v196) = (v293, v223, v227, v241, v292);
					continue 'l25;
				} else {
					'b36: {
						if ((v196 != 4294967295u32)) {
							v296 = cne_r(v98, splat(0u32 as u32));
							v297 = bic_r(v14, v296);
							v298 = any(&v297);
							if v298 {
								v305 = fla(cx.fp as u64 + 38912, 4);
								{ let i = words1(iota(0)); stj_u32(v297, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 38912)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v307 = fla(cx.fp as u64 + 30720, 248);
								v308 = fla(cx.fp as u64 + 38656, 4);
								v309 = i8b6527ecc83c3366(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v297, splat64(v100 as u64), v114, v117, splat(v196 as u32), v307, v308);
								v310 = fla(cx.fp as u64 + 39424, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v297, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v297, 36);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 39424)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v314 = fla(cx.fp as u64 + 39460, 152);
								zro(at((cx.fp as u64 + 39460), iota(0), 152), &v297, 36);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 39460)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v317 = fla(cx.fp as u64 + 39496, 152);
								zro(at((cx.fp as u64 + 39496), iota(0), 152), &v297, 72);
								{ let i = words1(iota(0)); stj_u64(v297, splat64(0u64 as u64), |j| (((cx.fp as u64 + 39496)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v320 = fla(cx.fp as u64 + 39568, 152);
								{ let i = words1(iota(0)); stj_u8(v297, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 39568)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 39572, 152);
								{ let i = words1(iota(0)); stj_u32(v297, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 39572)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v324 = v174.wrapping_add(328u64);
								v325 = (words1(v309)[first(&v297)] as u32);
								v326 = i18e4a69b8ffb368a(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v297, v307, v310, splat(v325 as u32), v305);
								(((v324 as u64)) as *mut u32).write_unaligned((words1(v326)[last(&v297)] as u32));
								v328 = v174.wrapping_add(320u64);
								v329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38912)) as *const u32).add(16 * r))));
								v330 = (((cx.fp as u64 + 38912).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v328 as u64)) as *mut u64).write_unaligned(((v330 as u64)));
								v333 = v174.wrapping_add(332u64);
								v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38656)) as *const u32).add(16 * r))));
								v335 = (((cx.fp as u64 + 38656).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v333 as u64)) as *mut u32).write_unaligned(v335);
								v337 = v174.wrapping_add(344u64);
								v338 = fla(cx.fp as u64 + 30888, 248);
								v339 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 248);
								v340 = (((cx.fp as u64 + 30888).wrapping_add(first(&v297) as u64 * 248)) as *const i64).read_unaligned();
								(((v337 as u64)) as *mut i64).write_unaligned(v340);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v344 = orr_r(v296, v297);
								(v301, v302) = (v48, v344);
								break 'b36;
							} else {
								(v301, v302) = (v297, v296);
								break 'b36;
							}
						} else {
							(v301, v302) = (v14, v48);
							break 'b36;
						}
					}
					v303 = any(&v301);
					if v303 {
						'b50: {
							if v303 {
								(v349, v350) = (v301, splat(0u32 as u32));
								'l49: loop {
									v351 = fla(cx.fp as u64 + 30720, 36);
									sta_u32(add64(v351, mul64(cat_w(v350, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v349, splat(0u32 as u32));
									v356 = bic_r(v349, v302);
									v357 = any(&v356);
									if v357 {
										v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
										if v357 {
											v367 = (words1(v364)[first(&v356)] as u32);
											if ((v367 < 9u32)) {
												(v349, v350) = (v356, v364);
												continue 'l49;
											} else {
												break 'b50;
											}
										} else {
											break 'b50;
										}
									} else {
										break 'b50;
									}
								}
							} else {
								break 'b50;
							}
						}
						v359 = bic_r(v301, v302);
						(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
						'l55: loop {
							'b69: {
								v391 = any(&v359);
								if v391 {
									v397 = ((v373 < v190));
									if v397 {
										'b77: {
											v400 = add_r(splat(v373 as u32), v98);
											if v391 {
												(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v374, 0u32, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
												'l76: loop {
													'b88: {
														v422 = clt_r(v400, splat(v190 as u32));
														v423 = and_r(v359, v422);
														v424 = bic_r(v359, v422);
														v425 = any(&v423);
														if v425 {
															v450 = bsl_r(v423, splat(420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v403);
															v454 = add_r(v450, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v400), splat(v404 as u32))));
															v457 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v423, v454), 1);
															v458 = bsl_r(v423, v457, v405);
															(v461, v462) = (v458, v450);
															break 'b88;
														} else {
															(v461, v462) = (v405, v403);
															break 'b88;
														}
													}
													'b110: {
														v463 = bsl_r(v424, splat(0u32 as u32), v461);
														v464 = fla(cx.fp as u64 + 33024, 8);
														v465 = and_r(v98, splat(15));
														v466 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
														v467 = v99.checked_div(16u32).unwrap_or(0);
														if ((v467 <= 1u32)) {
															'b107: {
																v470 = fla(cx.fp as u64 + 47104, 4);
																{ let i = words1(iota(0)); stj_u32(v359, splat(0u32 as u32), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v391 {
																	(v474, v475, v476, v477) = (v463, 1u32, v406, v407);
																	'l106: loop {
																		v478 = { let v = words1(v474); let l = words1(splat(v475 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v479 = iota(cx.lid0 % 32);
																		v481 = cge_r(v479, splat(v475 as u32));
																		v482 = and_r(v359, v481);
																		v483 = bic_r(v359, v481);
																		v485 = bsl_r(v483, v474, bsl_r(v482, v478, v476));
																		v486 = bsl_r(v359, v485, v477);
																		v488 = cge_r(v465, splat(v475 as u32));
																		v489 = and_r(v359, v488);
																		v491 = bsl_r(v489, add_r(v474, v486), v474);
																		if v391 {
																			v513 = v475.wrapping_shl(1u32 as u32);
																			if v391 {
																				if ((v513 < 16u32)) {
																					(v474, v475, v476, v477) = (v491, v513, v485, v486);
																					continue 'l106;
																				} else {
																					(v493, v494, v495) = (v491, v485, v486);
																					break 'b107;
																				}
																			} else {
																				(v493, v494, v495) = (v491, v485, v486);
																				break 'b107;
																			}
																		} else {
																			(v493, v494, v495) = (v491, v485, v486);
																			break 'b107;
																		}
																	}
																} else {
																	(v493, v494, v495) = (v463, v406, v407);
																	break 'b107;
																}
															}
															v496 = bsl_r(v359, v493, v408);
															v497 = { let v = words1(v496); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v498 = bsl_r(v359, v497, v409);
															{ let i = words1(iota(0)); stj_u32(v359, v498, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v500 = bsl_r(v359, v493, v410);
															v501 = fla(cx.fp as u64 + 46848, 8);
															{ let i = words1(iota(0)); stj_u32(v359, sub_r(v500, v463), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v504 = fla(cx.fp as u64 + 46852, 8);
															v505 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
															v506 = (((cx.fp as u64 + 47104).wrapping_add(first(&v359) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v359, splat(v506 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v508 = fla(cx.fp as u64 + 48128, 8);
															cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v359, 8);
															(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v494, v495, v496, v498, v500, v411, v412, v413, v414, v415, v416, v417, v418, v419);
															break 'b110;
														} else {
															if v391 {
																'b118: {
																	v540 = fla(cx.fp as u64 + 47104, 4);
																	if v391 {
																		(v543, v544, v545, v546) = (v463, 1u32, v411, v412);
																		'l117: loop {
																			v547 = { let v = words1(v543); let l = words1(splat(v544 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v548 = iota(cx.lid0 % 32);
																			v550 = cge_r(v548, splat(v544 as u32));
																			v551 = and_r(v359, v550);
																			v552 = bic_r(v359, v550);
																			v554 = bsl_r(v552, v543, bsl_r(v551, v547, v545));
																			v555 = bsl_r(v359, v554, v546);
																			v557 = cge_r(v465, splat(v544 as u32));
																			v558 = and_r(v359, v557);
																			v560 = bsl_r(v558, add_r(v543, v555), v543);
																			if v391 {
																				v574 = v544.wrapping_shl(1u32 as u32);
																				if v391 {
																					if ((v574 < 16u32)) {
																						(v543, v544, v545, v546) = (v560, v574, v554, v555);
																						continue 'l117;
																					} else {
																						(v562, v563, v564) = (v560, v554, v555);
																						break 'b118;
																					}
																				} else {
																					(v562, v563, v564) = (v560, v554, v555);
																					break 'b118;
																				}
																			} else {
																				(v562, v563, v564) = (v560, v554, v555);
																				break 'b118;
																			}
																		}
																	} else {
																		(v562, v563, v564) = (v463, v411, v412);
																		break 'b118;
																	}
																}
																'b139: {
																	v565 = bsl_r(v359, v562, v413);
																	{ let i = words1(iota(0)); stj_u32(v359, v565, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v568 = ceq_r(v465, splat(15u32 as u32));
																	v569 = and_r(v359, v568);
																	v570 = any(&v569);
																	if v570 {
																		v584 = add64(splat64(v49 as u64), mul64(cat_w(v466, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
																		{ let i = words1(v466); stj_u32(v569, v585, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v467 <= 16u32)) {
																		'b161: {
																			v593 = clt_r(v465, splat(v467 as u32));
																			v594 = and_r(v359, v593);
																			v595 = bic_r(v359, v593);
																			v599 = ld_u32(base_on(&v594, 0u64.wrapping_add((v49 as u64))), ix_on(v594, v465), 4);
																			v601 = bsl_r(v595, splat(0u32 as u32), bsl_r(v594, v599, v414));
																			if v391 {
																				(v617, v618, v619, v620) = (v601, 1u32, v415, v416);
																				'l160: loop {
																					v621 = { let v = words1(v617); let l = words1(splat(v618 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v622 = iota(cx.lid0 % 32);
																					v624 = cge_r(v622, splat(v618 as u32));
																					v625 = and_r(v359, v624);
																					v626 = bic_r(v359, v624);
																					v628 = bsl_r(v626, v617, bsl_r(v625, v621, v619));
																					v629 = bsl_r(v359, v628, v620);
																					v631 = cge_r(v465, splat(v618 as u32));
																					v632 = and_r(v359, v631);
																					v634 = bsl_r(v632, add_r(v617, v629), v617);
																					if v391 {
																						v656 = v618.wrapping_shl(1u32 as u32);
																						if v391 {
																							if ((v656 < 16u32)) {
																								(v617, v618, v619, v620) = (v634, v656, v628, v629);
																								continue 'l160;
																							} else {
																								(v636, v637, v638) = (v634, v628, v629);
																								break 'b161;
																							}
																						} else {
																							(v636, v637, v638) = (v634, v628, v629);
																							break 'b161;
																						}
																					} else {
																						(v636, v637, v638) = (v634, v628, v629);
																						break 'b161;
																					}
																				}
																			} else {
																				(v636, v637, v638) = (v601, v415, v416);
																				break 'b161;
																			}
																		}
																		v639 = bsl_r(v359, v636, v417);
																		v640 = fla(cx.fp as u64 + 46848, 8);
																		v641 = sub_r(v639, v601);
																		v643 = { let v = words1(v641); let l = words1(and_r(v466, splat(15u32 as u32))); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v644 = bsl_r(v359, v643, v418);
																		v645 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v644, v645), v463), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v649 = fla(cx.fp as u64 + 46852, 8);
																		v650 = { let v = words1(v639); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v651 = bsl_r(v359, v650, v419);
																		{ let i = words1(iota(0)); stj_u32(v359, v651, |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v601, v637, v638, v639, v644, v651);
																		break 'b167;
																	} else {
																		'b164: {
																			v603 = and_r(v359, v128);
																			v604 = any(&v603);
																			if v604 {
																				'b170: {
																					if v604 {
																						if ((0u32 < v467)) {
																							(v683, v684) = (0u32, 0u32);
																							'l173: loop {
																								v687 = v49.wrapping_add((((v683 as u64)).wrapping_mul(4u64)));
																								v688 = (((v687 as u64)) as *const u32).read_unaligned();
																								(((v687 as u64)) as *mut u32).write_unaligned(v684);
																								v690 = v684.wrapping_add(v688);
																								if v604 {
																									v703 = v683.wrapping_add(1u32);
																									if v604 {
																										if ((v703 < v467)) {
																											(v683, v684) = (v703, v690);
																											continue 'l173;
																										} else {
																											v692 = v690;
																											break 'b170;
																										}
																									} else {
																										v692 = v690;
																										break 'b170;
																									}
																								} else {
																									v692 = v690;
																									break 'b170;
																								}
																							}
																						} else {
																							v692 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v692 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v692);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v667 = fla(cx.fp as u64 + 46848, 8);
																		v671 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v359, v466), 4);
																		v672 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v671, v672), v463), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v676 = fla(cx.fp as u64 + 46852, 8);
																		v680 = (((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v359, splat(v680 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v414, v415, v416, v417, v418, v419);
																		break 'b167;
																	}
																}
																v613 = fla(cx.fp as u64 + 46848, 8);
																v614 = fla(cx.fp as u64 + 48128, 8);
																cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v359, 8);
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v563, v564, v565, v606, v607, v608, v609, v610, v611);
																break 'b110;
															} else {
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419);
																break 'b110;
															}
														}
													}
													'b133: {
														v535 = fla(cx.fp as u64 + 48128, 8);
														v536 = fla(cx.fp as u64 + 33280, 8);
														cpy(at((cx.fp as u64 + 33280), iota(0), 8), at((cx.fp as u64 + 48128), iota(0), 8), &v359, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 33280), iota(0), 8), &v359, 8);
														if v425 {
															v714 = bsl_r(v423, splat(420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v420);
															v718 = add_r(v714, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v400), splat(v404 as u32))));
															v720 = add64(splat64(v174 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
															v721 = fla(cx.fp as u64 + 30720, 36);
															v723 = ((v404 as u64)).wrapping_mul(4u64);
															v725 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v723 as u64))) as *const u8, iota(0), 36);
															v726 = ld_u32(((cx.fp as u64 + 33024)) as *const u8, iota(0), 8);
															{ let i = words1(v718); stj_u32(v423, add_r(v725, v726), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v731 = v714;
															break 'b133;
														} else {
															v731 = v420;
															break 'b133;
														}
													}
													v732 = fla(cx.fp as u64 + 30720, 36);
													v734 = ((v404 as u64)).wrapping_mul(4u64);
													v735 = add64(v732, splat64(v734 as u64));
													v736 = fla(cx.fp as u64 + 33028, 8);
													v737 = ld_u32(((cx.fp as u64 + 33028)) as *const u8, iota(0), 8);
													v738 = (((cx.fp as u64 + 33028).wrapping_add(first(&v359) as u64 * 8)) as *const u32).read_unaligned();
													v739 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v734 as u64))) as *const u8, iota(0), 36);
													{ let i = words1(iota(0)); stj_u32(v359, add_r(v739, splat(v738 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v734 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
													if v391 {
														v743 = v404.wrapping_add(1u32);
														if v391 {
															if ((v743 < 9u32)) {
																(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v462, v743, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
																continue 'l76;
															} else {
																(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
																break 'b77;
															}
														} else {
															(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
															break 'b77;
														}
													} else {
														(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
														break 'b77;
													}
												}
											} else {
												(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
												break 'b77;
											}
										}
										if v391 {
											v751 = v373.wrapping_add(v99);
											(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v751, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443);
											continue 'l55;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							'b80: {
								v393 = and_r(v359, v128);
								v394 = any(&v393);
								if v394 {
									'b86: {
										if v394 {
											(v758, v759, v760, v761, v762, v763) = (v393, splat(0u32 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v764 = fla(cx.fp as u64 + 30720, 36);
													v767 = add64(v764, mul64(cat_w(v759, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v768 = lda_u32(v767, v758);
													v770 = (words1(ceq_r(v768, splat(0u32 as u32)))[first(&v758)] != 0);
													if v770 {
														v780 = bsl_r(v758, splat(0u32 as u32), v760);
														v794 = v780;
														break 'b95;
													} else {
														v782 = (words1(v759)[first(&v758)] as u32);
														v787 = (((base_on(&v758, (v114.wrapping_add((((4u32.wrapping_add(v782) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v788 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v758, v100, v787);
														v789 = lda_u32(v767, v758);
														v790 = (words1(v789)[first(&v758)] as u32);
														v791 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v758, splat64(v788 as u64), v790);
														v792 = bsl_r(v758, v791, v760);
														v794 = v792;
														break 'b95;
													}
												}
												v795 = (words1(v759)[first(&v758)] as u32);
												if any(&v758) { (((v50.wrapping_add((((v795 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v794)[last(&v758)] as u32)); }
												v803 = v174.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v795)) as u64)));
												v805 = ceq_r(v794, splat(4294967295u32 as u32));
												v806 = and_r(v758, v805);
												v807 = bic_r(v758, v805);
												v808 = bsl_r(v806, splat(4294967295u32 as u32), v761);
												v809 = lda_u32(v767, v807);
												v811 = bsl_r(v807, add_r(v794, v809), v808);
												if any(&v758) { (((v803 as u64)) as *mut u32).write_unaligned((words1(v811)[last(&v758)] as u32)); }
												v813 = bsl_r(v806, splat(0u32 as u32), v762);
												v814 = lda_u32(v767, v807);
												v815 = bsl_r(v807, v814, v813);
												v817 = bsl_r(v758, add_r(v763, v815), v763);
												v818 = bic_r(v758, v302);
												v819 = any(&v818);
												if v819 {
													v822 = bsl_r(v818, add_r(v759, splat(1u32 as u32)), v759);
													if v819 {
														v825 = (words1(v822)[first(&v818)] as u32);
														if ((v825 < 9u32)) {
															(v758, v759, v760, v761, v762, v763) = (v818, v822, v794, v811, v815, v817);
															continue 'l85;
														} else {
															v772 = v817;
															break 'b86;
														}
													} else {
														v772 = v817;
														break 'b86;
													}
												} else {
													v772 = v817;
													break 'b86;
												}
											}
										} else {
											v772 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v773 = bic_r(v393, v302);
									v774 = v174.wrapping_add(336u64);
									if any(&v773) { (((v774 as u64)) as *mut u64).write_unaligned((l64(cat_w(v772, R([vdupq_n_u32(0); 1])))[last(&v773)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v831, v832, v833, v834, v835) = (v359, v98, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
							'l87: loop {
								v836 = any(&v831);
								if v836 {
									v839 = clt_r(v832, splat(v190 as u32));
									v840 = and_r(v831, v839);
									v841 = any(&v840);
									if v841 {
										'b114: {
											if v841 {
												(v846, v847, v848, v849, v850) = (v840, v833, splat(0u32 as u32), v834, v835);
												'l113: loop {
													'b134: {
														v853 = 420u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
														v854 = bsl_r(v846, splat(v853 as u32), v847);
														v857 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v832), v848));
														v858 = add_r(v854, v857);
														v860 = add64(splat64(v174 as u64), cat_w(v858, R([vdupq_n_u32(0); 1])));
														v861 = (words1(v848)[first(&v846)] as u32);
														v864 = v50.wrapping_add((((v861 as u64)).wrapping_mul(4u64)));
														v865 = (((base_on(&v846, (v864 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v865 == 4294967295u32)) {
															v876 = bsl_r(v846, splat(4294967295u32 as u32), v849);
															(v887, v888) = (v876, v850);
															break 'b134;
														} else {
															v878 = (((base_on(&v846, (v864 as u64)) as u64)) as *const u32).read_unaligned();
															v879 = bsl_r(v846, splat(v853 as u32), v850);
															v880 = add_r(v879, v857);
															v883 = ld_u32(base_on(&v846, 0u64.wrapping_add((v174 as u64))), ix_on(v846, v880), 1);
															v885 = bsl_r(v846, add_r(splat(v878 as u32), v883), v849);
															(v887, v888) = (v885, v879);
															break 'b134;
														}
													}
													{ let i = words1(v858); stj_u32(v846, v887, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v890 = bic_r(v846, v302);
													v891 = any(&v890);
													if v891 {
														v894 = bsl_r(v890, add_r(v848, splat(1u32 as u32)), v848);
														if v891 {
															v897 = (words1(v894)[first(&v890)] as u32);
															if ((v897 < 9u32)) {
																(v846, v847, v848, v849, v850) = (v890, v854, v894, v887, v888);
																continue 'l113;
															} else {
																(v868, v869, v870) = (v854, v887, v888);
																break 'b114;
															}
														} else {
															(v868, v869, v870) = (v854, v887, v888);
															break 'b114;
														}
													} else {
														(v868, v869, v870) = (v854, v887, v888);
														break 'b114;
													}
												}
											} else {
												(v868, v869, v870) = (v833, v834, v835);
												break 'b114;
											}
										}
										v871 = bic_r(v840, v302);
										v872 = any(&v871);
										if v872 {
											v904 = bsl_r(v871, add_r(v832, splat(v99 as u32)), v832);
											(v831, v832, v833, v834, v835) = (v871, v904, v868, v869, v870);
											continue 'l87;
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `enc_region`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26e976d970a92a0(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	v0 = k;
	v20 = (l64(a0)[first(&v0)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		v26 = lda_u64(a0, v0);
		v27 = add64(a0, splat64(60u64 as u64));
		v28 = lda_u32(v27, v0);
		v31 = lda_u32(add64(v26, cat_w(v28, R([vdupq_n_u32(0); 1]))), v0);
		v32 = lda_u32(v27, v0);
		v33 = add_r(v32, splat(64u32 as u32));
		v35 = add_r(v33, mul_r(v31, splat(32u32 as u32)));
		v36 = lda_u64(a0, v0);
		sta_u32(add64(v36, cat_w(v35, R([vdupq_n_u32(0); 1]))), v0, splat(a1 as u32));
		v40 = lda_u64(a0, v0);
		sta_u32(add64(v40, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a2 as u32));
		v45 = lda_u64(a0, v0);
		v48 = add64(v45, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v49 = lda_u64(a0, v0);
		v50 = lda_u32(v27, v0);
		v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v48, v0, v54);
		v56 = lda_u64(a0, v0);
		sta_u32(add64(v56, cat_w(add_r(v35, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a3 as u32));
		v61 = lda_u64(a0, v0);
		sta_u32(add64(v61, cat_w(add_r(v35, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a4 as u32));
		v66 = lda_u64(a0, v0);
		sta_u32(add64(v66, cat_w(add_r(v35, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a5 as u32));
		v71 = lda_u64(a0, v0);
		sta_u32(add64(v71, cat_w(add_r(v35, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a6 as u32));
		v76 = lda_u64(a0, v0);
		sta_u32(add64(v76, cat_w(add_r(v35, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a7 as u32));
		v81 = lda_u64(a0, v0);
		v82 = lda_u32(v27, v0);
		v84 = add64(v81, cat_w(v82, R([vdupq_n_u32(0); 1])));
		sta_u32(v84, v0, add_r(v31, splat(1u32 as u32)));
		v87 = lda_u64(a0, v0);
		v88 = lda_u32(v27, v0);
		v91 = add64(v87, cat_w(add_r(v88, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		v92 = lda_u32(v91, v0);
		sta_u32(v91, v0, add_r(v92, splat(a2 as u32)));
		return ;
	} else {
		i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2a12a03c86abadb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v53: bool;
	let mut v63: i32;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v192: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v274: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v200: R<1>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v299: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v251: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v269: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v544: u32;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v403: u32;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v443: u32;
	let mut v444: u32;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v536: u32;
	let mut v480: R<1>;
	let mut v486: R<1>;
	let mut v484: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v533: R<1>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v514: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v530: R<2>;
	v10 = k;
	v40 = 0u32;
	v53 = false;
	v63 = 0i32;
	v64 = (l64(a3)[first(&v10)] as u64);
	v66 = eq64(a3, splat64(v64 as u64));
	v67 = bic_r(v10, v66);
	v68 = any(&v67);
	if v68 {
		v70 = (cx.fp as u64 + 7936);
		v71 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v73 = (cx.fp as u64 + 41472);
		{ let f = [(v73 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v71 as u64) as *mut u8, 176); }
		{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v70 as u64) as *mut u8, 176); }
		v76 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v78 = ceq_r(v76, splat(4294967295u32 as u32));
		v79 = and_r(v10, v78);
		v80 = bic_r(v10, v79);
		v81 = any(&v80);
		if v81 {
			'b7: {
				v85 = (words1(v76)[first(&v80)] as u32);
				v86 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v80, a5, a3, v85);
				v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v80);
				v93 = bsl_w(v80, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v76, v88), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v95 = lda_u32(add64(a3, splat64(16u64 as u64)), v80);
				v99 = bsl_w(v80, add64(splat64(a2 as u64), cat_w(mul_r(v76, v95), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v105 = mul64(cat_w(mul_r(v76, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v107 = bsl_w(v80, add64(splat64(a4 as u64), v105), splat64(a4 as u64));
				v109 = bsl_w(v80, add64(splat64(a5 as u64), v105), splat64(a5 as u64));
				v112 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(16u32 as u32)), a28);
				v113 = lda_u32(a3, v80);
				v118 = lda_u32(add64(v107, mul64(cat_w(add_r(splat(0u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v80);
				v119 = cge_r(v112, v118);
				v120 = v119;
				v121 = bic_r(v80, v120);
				v122 = any(&v121);
				if v122 {
					v126 = lda_u32(add64(v109, splat64(360u64 as u64)), v121);
					v127 = cne_r(v126, splat(0u32 as u32));
					v128 = v127;
					v129 = bic_r(v121, v128);
					v131 = lda_u32(add64(v109, splat64(364u64 as u64)), v129);
					v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v119);
					v137 = v134;
					break 'b7;
				} else {
					v137 = v119;
					break 'b7;
				}
			}
			v138 = v137;
			v139 = and_r(v80, v138);
			v140 = orr_r(v79, v139);
			v141 = bic_r(v80, v140);
			v142 = any(&v141);
			if v142 {
				'b14: {
					v145 = lda_u32(add64(v93, splat64(0u64 as u64)), v141);
					v146 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v141, v70, v145);
					v148 = lda_u32(add64(v93, splat64(4u64 as u64)), v141);
					v149 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v141, v70, v148);
					v151 = lda_u32(add64(v99, splat64(12u64 as u64)), v141);
					v153 = lda_u32(add64(v99, splat64(8u64 as u64)), v141);
					v155 = lda_u32(add64(v149, splat64(320u64 as u64)), v141);
					v157 = ceq_r(v153, splat(4u32 as u32));
					v158 = and_r(v141, v157);
					v159 = any(&v158);
					if v159 {
						v163 = lda_u32(add64(v149, splat64(352u64 as u64)), v158);
						v164 = ceq_r(v163, splat(0u32 as u32));
						v165 = v164;
						v166 = bic_r(v158, v165);
						v168 = lda_u32(add64(v149, splat64(356u64 as u64)), v166);
						v171 = orr_r(v164, cne_r(v168, splat(0u32 as u32)));
						v172 = and_r(v158, v171);
						v173 = orr_r(v140, v172);
						v174 = bic_r(v158, v173);
						v175 = any(&v174);
						if v175 {
							v183 = lda_u32(add64(v149, splat64(364u64 as u64)), v174);
							v185 = lda_u32(add64(v149, splat64(368u64 as u64)), v174);
							(v188, v189, v190, v191) = (v174, splat(0u32 as u32), splat(v40 as u32), splat(v40 as u32));
							'l15: loop {
								v192 = any(&v188);
								if v192 {
									v195 = clt_r(v189, v155);
									v196 = and_r(v188, v195);
									v197 = any(&v196);
									if v197 {
										'b31: {
											v200 = mul_r(splat(8u32 as u32), v189);
											v205 = add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v206 = lda_u32(v205, v196);
											v212 = lda_u32(add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v196);
											v213 = cne_r(v212, splat(0u32 as u32));
											v214 = ceq_r(v183, splat(1u32 as u32));
											v216 = and_r(v214, ceq_r(v206, splat(1u32 as u32)));
											v217 = v216;
											v218 = and_r(v196, v217);
											v224 = lda_u32(add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v218);
											v227 = and_r(v216, ceq_r(v224, v185));
											v228 = and_r(v196, v227);
											v229 = bic_r(v196, v227);
											v230 = any(&v228);
											if v230 {
												v234 = ceq_r(v213, R([vdupq_n_u32(0); 1]));
												v235 = and_r(v228, v234);
												v236 = bic_r(v228, v234);
												v237 = bsl_r(v235, splat(5u32 as u32), v190);
												v240 = cle_r(sub_r(splat(4294967295u32 as u32), v212), v185);
												v241 = and_r(v236, v240);
												v242 = bic_r(v236, v240);
												v244 = bsl_r(v242, splat(7u32 as u32), bsl_r(v241, splat(2u32 as u32), v191));
												v245 = bsl_r(v236, v244, v237);
												sta_u32(v205, v228, v245);
												(v249, v250) = (v245, v244);
												break 'b31;
											} else {
												(v249, v250) = (v190, v191);
												break 'b31;
											}
										}
										'b41: {
											v251 = any(&v229);
											if v251 {
												v253 = ceq_r(v183, splat(2u32 as u32));
												v257 = and_r(and_r(v253, ceq_r(v206, splat(3u32 as u32))), v213);
												v258 = and_r(v229, v257);
												v259 = any(&v258);
												if v259 {
													sta_u32(v205, v258, splat(6u32 as u32));
													break 'b41;
												} else {
													break 'b41;
												}
											} else {
												break 'b41;
											}
										}
										v262 = bic_r(v196, v173);
										v263 = any(&v262);
										if v263 {
											v269 = bsl_r(v262, add_r(v189, splat(1u32 as u32)), v189);
											(v188, v189, v190, v191) = (v262, v269, v249, v250);
											continue 'l15;
										} else {
											v178 = v173;
											break 'b14;
										}
									} else {
										v178 = v173;
										break 'b14;
									}
								} else {
									v178 = v173;
									break 'b14;
								}
							}
						} else {
							v178 = v173;
							break 'b14;
						}
					} else {
						v178 = v140;
						break 'b14;
					}
				}
				v179 = bic_r(v141, v178);
				v180 = any(&v179);
				if v180 {
					'b25: {
						if v180 {
							(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284) = (0u32, splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(if v53 { u32::MAX } else { 0 }), splat(v63 as u32), splat64(0u64 as u64));
							'l24: loop {
								(v290, v291, v292, v293, v294, v295, v296, v297, v298) = (v179, splat(0u32 as u32), v275, v276, v277, v278, splat(0u32 as u32), v279, splat(0u32 as u32));
								'l28: loop {
									'b38: {
										v299 = any(&v290);
										if v299 {
											v310 = clt_r(v291, v155);
											v311 = and_r(v290, v310);
											v312 = any(&v311);
											if v312 {
												'b48: {
													v315 = (words1(v151)[first(&v311)] as u32);
													v316 = (words1(v153)[first(&v311)] as u32);
													v317 = i2b8c61b26ca48fb5(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v311, v146, v149, v291, v315, v316);
													v319 = cne_r(v317, splat(v274 as u32));
													v320 = and_r(v311, v319);
													v321 = bic_r(v311, v320);
													v322 = bic_r(v321, v178);
													v323 = any(&v322);
													if v323 {
														v332 = lda_u32(add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v291), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v322);
														v334 = bsl_r(v322, cne_r(v332, splat(6u32 as u32)), v292);
														v335 = v334;
														v336 = and_r(v322, v335);
														v337 = bic_r(v322, v335);
														v339 = bsl_r(v337, splat(0u32 as u32), bsl_r(v336, splat(1u32 as u32), v293));
														v340 = ceq_r(v332, splat(6u32 as u32));
														v342 = orr_r(v340, ceq_r(v332, splat(7u32 as u32)));
														v343 = bsl_r(v322, v342, v294);
														v344 = v343;
														v345 = and_r(v322, v344);
														v346 = bic_r(v322, v344);
														v348 = bsl_r(v346, splat(0u32 as u32), bsl_r(v345, splat(1u32 as u32), v295));
														v351 = bsl_r(v322, add_r(v296, add_r(v339, v348)), v296);
														v352 = bsl_r(v322, v342, v297);
														v353 = v352;
														v354 = and_r(v322, v353);
														v356 = bsl_r(v354, add_r(v298, splat(1u32 as u32)), v298);
														(v359, v360, v361, v362, v363, v364, v365) = (v334, v339, v343, v348, v351, v352, v356);
														break 'b48;
													} else {
														(v359, v360, v361, v362, v363, v364, v365) = (v292, v293, v294, v295, v296, v297, v298);
														break 'b48;
													}
												}
												v366 = bic_r(v311, v178);
												v367 = any(&v366);
												if v367 {
													v370 = bsl_r(v366, add_r(v291, splat(1u32 as u32)), v291);
													(v290, v291, v292, v293, v294, v295, v296, v297, v298) = (v366, v370, v359, v360, v361, v362, v363, v364, v365);
													continue 'l28;
												} else {
													(v301, v302, v303, v304, v305, v306, v307) = (v365, v363, v359, v360, v361, v362, v364);
													break 'b38;
												}
											} else {
												(v301, v302, v303, v304, v305, v306, v307) = (v298, v296, v292, v293, v294, v295, v297);
												break 'b38;
											}
										} else {
											(v301, v302, v303, v304, v305, v306, v307) = (v298, v296, v292, v293, v294, v295, v297);
											break 'b38;
										}
									}
									'b51: {
										if v180 {
											'b54: {
												v373 = and_r(v179, v157);
												v374 = any(&v373);
												if v374 {
													sta_u32(add64(v149, splat64(((448u32.wrapping_add(4u32.wrapping_mul(v274)) as u64)) as u64)), v373, v301);
													break 'b54;
												} else {
													break 'b54;
												}
											}
											v391 = ceq_r(v302, splat(0u32 as u32));
											v392 = and_r(v179, v391);
											v393 = bic_r(v179, v392);
											v394 = bic_r(v393, v178);
											v395 = any(&v394);
											if v395 {
												v401 = lda_u32(add64(v93, splat64((((2u32.wrapping_add(v274) as u64)).wrapping_mul(4u64)) as u64)), v394);
												v402 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v394, v70, v401);
												v403 = (words1(v302)[first(&v394)] as u32);
												v404 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v394, v402, v403);
												v406 = ceq_r(v404, splat(4294967295u32 as u32));
												v407 = and_r(v394, v406);
												v408 = bic_r(v394, v406);
												v410 = bsl_r(v408, v404, bsl_r(v407, splat(268435455u32 as u32), v280));
												if v395 {
													(v413, v414, v415, v416, v417, v418) = (v281, v282, 0u32, v283, v410, v284);
													'l65: loop {
														(v422, v423, v424, v425, v426, v427, v428) = (v394, splat(0u32 as u32), v413, v414, v416, v417, v418);
														'l66: loop {
															'b71: {
																v429 = any(&v422);
																if v429 {
																	v438 = clt_r(v423, v155);
																	v439 = and_r(v422, v438);
																	v440 = any(&v439);
																	if v440 {
																		'b78: {
																			v443 = (words1(v151)[first(&v439)] as u32);
																			v444 = (words1(v153)[first(&v439)] as u32);
																			v445 = i2b8c61b26ca48fb5(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v439, v146, v149, v423, v443, v444);
																			v447 = cne_r(v445, splat(v274 as u32));
																			v448 = and_r(v439, v447);
																			v449 = bic_r(v439, v448);
																			v450 = bic_r(v449, v178);
																			v451 = any(&v450);
																			if v451 {
																				'b81: {
																					v454 = mul_r(splat(8u32 as u32), v423);
																					v460 = lda_u32(add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v454, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v450);
																					v462 = bsl_r(v450, cne_r(v460, splat(6u32 as u32)), v424);
																					v463 = ceq_r(v460, splat(6u32 as u32));
																					v466 = bsl_r(v450, orr_r(v463, ceq_r(v460, splat(7u32 as u32))), v425);
																					v467 = (v415 != 0u32);
																					if v467 {
																						v480 = bsl_r(v450, and_r(ceq_r(v466, R([vdupq_n_u32(0); 1])), splat(1)), v426);
																						v486 = v480;
																						break 'b81;
																					} else {
																						v484 = bsl_r(v450, and_r(ceq_r(v462, R([vdupq_n_u32(0); 1])), splat(1)), v426);
																						v486 = v484;
																						break 'b81;
																					}
																				}
																				v488 = cne_r(v486, R([vdupq_n_u32(0); 1]));
																				v489 = and_r(v450, v488);
																				v490 = orr_r(v448, v489);
																				v491 = bic_r(v450, v490);
																				v492 = bic_r(v491, v178);
																				v493 = any(&v492);
																				if v493 {
																					'b90: {
																						if v467 {
																							v497 = bsl_r(v492, v462, splat(if v467 { u32::MAX } else { 0 }));
																							v500 = v497;
																							break 'b90;
																						} else {
																							v500 = splat(if v467 { u32::MAX } else { 0 });
																							break 'b90;
																						}
																					}
																					'b93: {
																						v501 = v500;
																						v502 = and_r(v492, v501);
																						v503 = bic_r(v492, v501);
																						v504 = any(&v502);
																						if v504 {
																							sta_u32(add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v454, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v502, v427);
																							break 'b93;
																						} else {
																							break 'b93;
																						}
																					}
																					'b96: {
																						v514 = any(&v503);
																						if v514 {
																							sta_u32(add64(v149, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v454, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v503, v427);
																							break 'b96;
																						} else {
																							break 'b96;
																						}
																					}
																					v525 = cne_r(v427, splat(268435455u32 as u32));
																					v526 = and_r(v492, v525);
																					v528 = bsl_r(v526, add_r(v427, splat(1u32 as u32)), v427);
																					v530 = bsl_w(v526, add64(v428, splat64(1u64 as u64)), v428);
																					(v470, v471, v472, v473, v474) = (v462, v466, v486, v528, v530);
																					break 'b78;
																				} else {
																					(v470, v471, v472, v473, v474) = (v462, v466, v486, v427, v428);
																					break 'b78;
																				}
																			} else {
																				(v470, v471, v472, v473, v474) = (v424, v425, v426, v427, v428);
																				break 'b78;
																			}
																		}
																		v475 = bic_r(v439, v178);
																		v476 = any(&v475);
																		if v476 {
																			v533 = bsl_r(v475, add_r(v423, splat(1u32 as u32)), v423);
																			(v422, v423, v424, v425, v426, v427, v428) = (v475, v533, v470, v471, v472, v473, v474);
																			continue 'l66;
																		} else {
																			(v431, v432, v433, v434, v435) = (v470, v471, v472, v473, v474);
																			break 'b71;
																		}
																	} else {
																		(v431, v432, v433, v434, v435) = (v424, v425, v426, v427, v428);
																		break 'b71;
																	}
																} else {
																	(v431, v432, v433, v434, v435) = (v424, v425, v426, v427, v428);
																	break 'b71;
																}
															}
															if v395 {
																v536 = v415.wrapping_add(1u32);
																if v395 {
																	if ((v536 < 2u32)) {
																		(v413, v414, v415, v416, v417, v418) = (v431, v432, v536, v433, v434, v435);
																		continue 'l65;
																	} else {
																		(v377, v378, v379, v380, v381) = (v410, v431, v432, v433, v435);
																		break 'b51;
																	}
																} else {
																	(v377, v378, v379, v380, v381) = (v410, v431, v432, v433, v435);
																	break 'b51;
																}
															} else {
																(v377, v378, v379, v380, v381) = (v410, v431, v432, v433, v435);
																break 'b51;
															}
														}
													}
												} else {
													(v377, v378, v379, v380, v381) = (v410, v281, v282, v283, v284);
													break 'b51;
												}
											} else {
												(v377, v378, v379, v380, v381) = (v280, v281, v282, v283, v284);
												break 'b51;
											}
										} else {
											(v377, v378, v379, v380, v381) = (v280, v281, v282, v283, v284);
											break 'b51;
										}
									}
									if v180 {
										v544 = v274.wrapping_add(1u32);
										if v180 {
											if ((v544 < 8u32)) {
												(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284) = (v544, v303, v304, v305, v306, v307, v377, v378, v379, v380, v381);
												continue 'l24;
											} else {
												v286 = v381;
												break 'b25;
											}
										} else {
											v286 = v381;
											break 'b25;
										}
									} else {
										v286 = v381;
										break 'b25;
									}
								}
							}
						} else {
							v286 = splat64(0u64 as u64);
							break 'b25;
						}
					}
					if v180 {
						v552 = add64(v149, splat64(344u64 as u64));
						v553 = lda_u64(v552, v179);
						sta_u64(v552, v179, add64(v553, v286));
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
		ib86497d43b3aa6d0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v64, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `order_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2c6f5247d93c42b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = if5d08b7b59d54157(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2de92f3115fd42d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2e4259c7580a1a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u32;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v189: R<1>;
	let mut v195: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v197: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v220: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v259: bool;
	let mut v241: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v261: R<1>;
	let mut v269: R<1>;
	let mut v275: R<1>;
	let mut v281: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v306: R<1>;
	let mut v313: bool;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v315: R<1>;
	let mut v404: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v349: u32;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v400: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: u64;
	let mut v362: R<2>;
	let mut v364: R<1>;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v386: R<1>;
	let mut v377: u32;
	v18 = k;
	v48 = 0u32;
	v64 = (l64(a3)[first(&v18)] as u64);
	v66 = eq64(a3, splat64(v64 as u64));
	v67 = bic_r(v18, v66);
	v68 = any(&v67);
	if v68 {
		v70 = (cx.fp as u64 + 7936);
		v71 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v73 = (cx.fp as u64 + 42496);
		{ let f = [(v73 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v71 as u64) as *mut u8, 176); }
		{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v70 as u64) as *mut u8, 176); }
		v76 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, a27);
		v78 = ceq_r(v76, splat(4294967295u32 as u32));
		v79 = and_r(v18, v78);
		v80 = bic_r(v18, v79);
		v81 = any(&v80);
		if v81 {
			'b7: {
				v85 = (words1(v76)[first(&v80)] as u32);
				v86 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v80, a5, a3, v85);
				v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v80);
				v93 = bsl_w(v80, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v76, v88), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v99 = mul64(cat_w(mul_r(v76, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v80, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v80, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(16u32 as u32)), a28);
				v107 = lda_u32(a3, v80);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v80);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v80, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v80, v132);
			v134 = orr_r(v79, v133);
			v135 = bic_r(v80, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v93, splat64(44u64 as u64)), v135);
				v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v70, v139);
				v142 = lda_u32(add64(v93, splat64(52u64 as u64)), v135);
				v143 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v70, v142);
				v145 = lda_u32(add64(v93, splat64(48u64 as u64)), v135);
				v146 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v70, v145);
				v148 = lda_u32(add64(v140, splat64(484u64 as u64)), v135);
				v150 = lda_u32(add64(v140, splat64(480u64 as u64)), v135);
				(v153, v154) = (v135, splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v155 = any(&v153);
						if v155 {
							v170 = clt_r(v154, v150);
							v171 = and_r(v153, v170);
							v172 = any(&v171);
							if v172 {
								v176 = add_r(v148, mul_r(splat(8u32 as u32), v154));
								sta_u32(add64(v140, cat_w(v176, R([vdupq_n_u32(0); 1]))), v171, splat(0u32 as u32));
								sta_u32(add64(v140, cat_w(add_r(v176, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, splat(0u32 as u32));
								v184 = bic_r(v171, v134);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v154, splat(1u32 as u32)), v154);
									(v153, v154) = (v184, v189);
									continue 'l10;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
					v157 = add64(v140, splat64(476u64 as u64));
					v159 = lda_u32(add64(v140, splat64(448u64 as u64)), v135);
					v160 = (l64(v140)[first(&v135)] as u64);
					v161 = (words1(v159)[first(&v135)] as u32);
					v162 = ib8cde21de794421c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v160, v161);
					sta_u32(v157, v135, splat(v162 as u32));
					v164 = add64(v140, splat64(496u64 as u64));
					v165 = lda_u32(v164, v135);
					v166 = add64(v140, splat64(452u64 as u64));
					v167 = lda_u32(v166, v135);
					(v192, v193, v194) = (v135, splat(0u32 as u32), v165);
					'l18: loop {
						'b23: {
							v195 = any(&v192);
							if v195 {
								v200 = clt_r(v193, v167);
								v201 = and_r(v192, v200);
								v202 = any(&v201);
								if v202 {
									'b28: {
										v210 = lda_u32(add64(v143, cat_w(add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v193)), splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v201);
										v212 = ceq_r(v210, splat(0u32 as u32));
										v213 = and_r(v201, v212);
										v214 = bic_r(v201, v213);
										v215 = bic_r(v214, v134);
										v216 = any(&v215);
										if v216 {
											v220 = lda_u32(add64(v140, splat64(488u64 as u64)), v215);
											v225 = lda_u32(add64(v140, cat_w(add_r(v220, mul_r(splat(4u32 as u32), v193)), R([vdupq_n_u32(0); 1]))), v215);
											v229 = lda_u32(add64(v140, cat_w(add_r(v225, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v215);
											v231 = cgt_r(v229, v194);
											v232 = and_r(v215, v231);
											v233 = bsl_r(v232, v229, v194);
											v236 = v233;
											break 'b28;
										} else {
											v236 = v194;
											break 'b28;
										}
									}
									v237 = bic_r(v201, v134);
									v238 = any(&v237);
									if v238 {
										v241 = bsl_r(v237, add_r(v193, splat(1u32 as u32)), v193);
										(v192, v193, v194) = (v237, v241, v236);
										continue 'l18;
									} else {
										v197 = v236;
										break 'b23;
									}
								} else {
									v197 = v194;
									break 'b23;
								}
							} else {
								v197 = v194;
								break 'b23;
							}
						}
						if v136 {
							sta_u32(v164, v135, v197);
							v245 = lda_u32(v166, v135);
							v247 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v245));
							v248 = lda_u32(v166, v135);
							v250 = add_r(v247, mul_r(splat(4u32 as u32), v248));
							v252 = lda_u32(add64(v146, splat64(320u64 as u64)), v135);
							(v255, v256, v257, v258) = (v135, splat(0u32 as u32), splat(v48 as u32), splat(0u32 as u32));
							'l29: loop {
								'b36: {
									v259 = any(&v255);
									if v259 {
										v264 = clt_r(v256, v252);
										v265 = and_r(v255, v264);
										v266 = any(&v265);
										if v266 {
											'b42: {
												v269 = mul_r(splat(8u32 as u32), v256);
												v275 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v269, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v265);
												v281 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v269, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v265);
												v287 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v269, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v265);
												v289 = cne_r(v281, splat(4294967295u32 as u32));
												v290 = and_r(v265, v289);
												v291 = bic_r(v265, v289);
												v293 = bsl_r(v291, v287, bsl_r(v290, v281, v257));
												v294 = ceq_r(v275, splat(0u32 as u32));
												v297 = orr_r(v294, ceq_r(v293, splat(4294967295u32 as u32)));
												v298 = and_r(v265, v297);
												v299 = bic_r(v265, v298);
												v300 = bic_r(v299, v134);
												v301 = any(&v300);
												if v301 {
													(v310, v311, v312) = (v300, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l41: loop {
														'b49: {
															v313 = any(&v310);
															if v313 {
																v317 = clt_r(v311, v150);
																v320 = and_r(v317, ceq_r(v312, R([vdupq_n_u32(0); 1])));
																v321 = and_r(v310, v320);
																v322 = any(&v321);
																if v322 {
																	'b56: {
																		v326 = add_r(v148, mul_r(splat(8u32 as u32), v311));
																		v329 = lda_u32(add64(v140, cat_w(v326, R([vdupq_n_u32(0); 1]))), v321);
																		v331 = cne_r(v329, v275);
																		v332 = and_r(v321, v331);
																		v333 = bic_r(v321, v332);
																		v334 = bic_r(v333, v134);
																		v335 = any(&v334);
																		if v335 {
																			'b60: {
																				v341 = lda_u32(add64(v140, cat_w(add_r(v326, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v334);
																				v342 = R(core::array::from_fn(|r| vshlq_u32(v341.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
																				if v335 {
																					(v349, v350, v351) = (0u32, splat(0u32 as u32), splat64(0u64 as u64));
																					'l59: loop {
																						v355 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v342.0[r], vdupq_n_s32(-(((v349 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																						v356 = and_r(v334, v355);
																						v357 = (v349 as u64);
																						v362 = bsl_w(v356, orr_r(v351, shlv64(splat64(v357 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v350), R([vdupq_n_u32(0); 1]))), splat(63)))), v351);
																						v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
																						if v335 {
																							v377 = v349.wrapping_add(1u32);
																							if v335 {
																								if ((v377 < 16u32)) {
																									(v349, v350, v351) = (v377, v364, v362);
																									continue 'l59;
																								} else {
																									(v366, v367) = (v362, v364);
																									break 'b60;
																								}
																							} else {
																								(v366, v367) = (v362, v364);
																								break 'b60;
																							}
																						} else {
																							(v366, v367) = (v362, v364);
																							break 'b60;
																						}
																					}
																				} else {
																					(v366, v367) = (splat64(0u64 as u64), splat(0u32 as u32));
																					break 'b60;
																				}
																			}
																			v368 = (words1(v293)[first(&v334)] as u32);
																			v369 = (l64(v366)[first(&v334)] as u64);
																			v370 = (words1(v367)[first(&v334)] as u32);
																			v371 = i98e1b111b1739b40(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v334, v70, v368, v369, v370);
																			v373 = bsl_r(v334, ceq_r(v371, R([vdupq_n_u32(0); 1])), v312);
																			v345 = v373;
																			break 'b56;
																		} else {
																			v345 = v312;
																			break 'b56;
																		}
																	}
																	v346 = bic_r(v321, v134);
																	v347 = any(&v346);
																	if v347 {
																		v386 = bsl_r(v346, add_r(v311, splat(1u32 as u32)), v311);
																		(v310, v311, v312) = (v346, v386, v345);
																		continue 'l41;
																	} else {
																		v315 = v345;
																		break 'b49;
																	}
																} else {
																	v315 = v312;
																	break 'b49;
																}
															} else {
																v315 = v312;
																break 'b49;
															}
														}
														if v301 {
															v389 = v315;
															v390 = and_r(v300, v389);
															v391 = any(&v390);
															if v391 {
																sta_u32(add64(v143, cat_w(add_r(v250, mul_r(splat(4u32 as u32), v258)), R([vdupq_n_u32(0); 1]))), v390, v275);
																v400 = bsl_r(v390, add_r(v258, splat(1u32 as u32)), v258);
																v306 = v400;
																break 'b42;
															} else {
																v306 = v258;
																break 'b42;
															}
														} else {
															v306 = v258;
															break 'b42;
														}
													}
												} else {
													v306 = v258;
													break 'b42;
												}
											}
											v307 = bic_r(v265, v134);
											v308 = any(&v307);
											if v308 {
												v404 = bsl_r(v307, add_r(v256, splat(1u32 as u32)), v256);
												(v255, v256, v257, v258) = (v307, v404, v293, v306);
												continue 'l29;
											} else {
												v261 = v306;
												break 'b36;
											}
										} else {
											v261 = v258;
											break 'b36;
										}
									} else {
										v261 = v258;
										break 'b36;
									}
								}
								if v136 {
									sta_u32(add64(v143, splat64(324u64 as u64)), v135, v261);
									return ;
								} else {
									return ;
								}
							}
						} else {
							return ;
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8872daf265b83b9d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, a0, a1, a2, v64, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3358d6d7b1af138(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), splat(a1 as u32), splat(v14 as u32));
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33907cf6bae3a3f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: bool;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a3)[first(&v4)] as u64);
		v22 = eq64(a3, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v29 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v28 as u32));
				v31 = lda_u32(add64(v29, splat64(352u64 as u64)), v4);
				v32 = cne_r(v31, splat(0u32 as u32));
				v33 = v32;
				v34 = and_r(v4, v33);
				v36 = lda_u32(add64(v29, splat64(356u64 as u64)), v34);
				v38 = and_r(v32, ceq_r(v36, splat(0u32 as u32)));
				v39 = v38;
				v40 = and_r(v4, v39);
				v42 = lda_u32(add64(v29, splat64(364u64 as u64)), v40);
				v44 = and_r(v38, ceq_r(v42, splat(1u32 as u32)));
				v45 = (((a2 as u64)) as *const u32).read_unaligned();
				v46 = (v45 == 4u32);
				if v46 {
					v54 = v44;
					break 'b6;
				} else {
					v54 = splat(if v46 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v55 = v54;
				v56 = and_r(v4, v55);
				v57 = bic_r(v4, v55);
				v58 = any(&v56);
				if v58 {
					v61 = lda_u32(add64(v29, splat64(320u64 as u64)), v56);
					v64 = v61;
					break 'b9;
				} else {
					v64 = splat(v15 as u32);
					break 'b9;
				}
			}
			v65 = bsl_r(v57, splat(0u32 as u32), v64);
			v50 = v65;
			break 'b5;
		} else {
			v48 = ib36b652607c40689(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2, v20, a4, a5);
			v50 = splat(v48 as u32);
			break 'b5;
		}
	}
	return v50;
}

