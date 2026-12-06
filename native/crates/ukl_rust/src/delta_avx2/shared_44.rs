//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_search`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e73bcec79e238ed(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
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
	let mut v128: R<2>;
	let mut v130: R<2>;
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
	let mut v548: R<1>;
	let mut v553: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v237: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v239: R<1>;
	let mut v545: R<1>;
	let mut v568: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v570: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v283: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v285: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v597: bool;
	let mut v277: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v604: R<2>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v599: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v355: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v640: u32;
	let mut v641: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v344: u32;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v642: u64;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v650: R<1>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v655: R<1>;
	let mut v659: R<2>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v668: u32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v542: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: u64;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: u64;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v443: R<2>;
	let mut v447: R<2>;
	let mut v452: R<2>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v536: R<2>;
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
							v67 = ib22ea6e1c0ab8cde(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v63, a0, a1, splat(v38 as u32));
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
					v119 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v45.0[r], vdupq_n_u32(31))))));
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
						v126 = fla((cx.fp as u64).wrapping_add(10496), 8);
						{ let i = words1(iota(0)); stj_u64(v113, a2, |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v128 = fla((cx.fp as u64).wrapping_add(10752), 8);
						{ let i = words1(iota(0)); stj_u64(v113, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v130 = fla((cx.fp as u64).wrapping_add(11008), 8);
						{ let i = words1(iota(0)); stj_u64(v113, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v132 = if4da9a1712f54bc6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v113, a0, a1, v126, v128, v130);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 1]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							v160 = i9d2a273f792e715c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, a3, a4, v45, v159);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(a3, cat_w(v162, R([vdupq_n_u32(0); 1])));
							v165 = ld64n((cx.fp as u64).wrapping_add(10752) as u64);
							sta_u64(v164, v138, v165);
							v169 = add64(a3, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v170 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
							sta_u64(v169, v138, v170);
							v174 = add64(a3, cat_w(add_r(v162, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v175 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							sta_u64(v174, v138, v175);
							v177 = add_r(a4, splat(98304u32 as u32));
							sta_u32(add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 1]))), v138, splat(4294967295u32 as u32));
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
																	'b62: {
																		v251 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v235 as u32)), R([vdupq_n_u32(0); 1]))), v243);
																		v252 = v251;
																		v255 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v235 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v260 = and_r(v255, eq64(and_r(shrv64(v224, and_r(lo::<1, 2>(cat_w(v251, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v261 = v260;
																		v262 = and_r(v243, v261);
																		v263 = any(&v262);
																		if v263 {
																			v266 = i6a7b92c0acb8113a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v262, a0, a1, v252, v224);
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
																			v297 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v281 as u32)), R([vdupq_n_u32(0); 1]))), v289);
																			v298 = v297;
																			v301 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v281 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v307 = orr_r(v301, ne64(and_r(shrv64(v224, and_r(lo::<1, 2>(cat_w(v297, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
																						v323 = i6a7b92c0acb8113a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v315, a0, a1, v298, v224);
																						v325 = bsl_r(v315, ceq_r(v323, R([vdupq_n_u32(0); 1])), v239);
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
																					v336 = fla((cx.fp as u64).wrapping_add(13824), 4);
																					v337 = i359b00dc6f0286b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v333, a0, a1, v298, v224, v336);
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
																				v367 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v350 as u32)), R([vdupq_n_u32(0); 1]))), v359);
																				v368 = v367;
																				v371 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v350 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v372 = cat_w(v367, R([vdupq_n_u32(0); 1]));
																				v377 = orr_r(v371, ne64(and_r(shrv64(v224, and_r(lo::<1, 2>(v372), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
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
																							v396 = i6a7b92c0acb8113a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v385, a0, a1, v368, v224);
																							v398 = bsl_r(v385, ceq_r(v396, R([vdupq_n_u32(0); 1])), v239);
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
																								v414 = fla((cx.fp as u64).wrapping_add(13824), 4);
																								v415 = i359b00dc6f0286b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v410, a0, a1, v368, v224, v414);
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
																								v428 = fla((cx.fp as u64).wrapping_add(14080), 48);
																								v429 = fla((cx.fp as u64).wrapping_add(15616), 48);
																								v430 = (l64(a0)[first(&v425) & 7] as u64);
																								v432 = eq64(a0, splat64(v430 as u64));
																								v433 = bic_r(v425, v432);
																								v434 = (l64(a1)[first(&v425) & 7] as u64);
																								v436 = eq64(a1, splat64(v434 as u64));
																								v437 = bic_r(v425, v436);
																								v438 = orr_r(v433, v437);
																								v439 = any(&v438);
																								if v439 {
																									ibd22c46c156f4784(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v425, a0, a1, v368, v224);
																									v443 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v425, 48);
																									break 'b127;
																								} else {
																									ie328d512bb543b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v425, v430, v434, v368, v224);
																									v447 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v425, 48);
																									break 'b127;
																								}
																							}
																							cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(15616), &v425, 48);
																							v452 = ld_u64(((cx.fp as u64).wrapping_add(15616).wrapping_add(8u64)) as *const u8, iota(0), 48);
																							v454 = ld_u32(((cx.fp as u64).wrapping_add(15616).wrapping_add(44u64)) as *const u8, iota(0), 48);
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
																									v466 = fla((cx.fp as u64).wrapping_add(17152), 8);
																									v467 = id8ae96e5d06482a4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v463, v428, v208, v220);
																									{ let i = words1(iota(0)); stj_u64(v463, v467, |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v469 = fla((cx.fp as u64).wrapping_add(17408), 8);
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
																										v488 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v478, shr64(v485, (16u64 as u32) % 64), v486);
																										v489 = bsl_w(v478, v488, v476);
																										v492 = v489;
																										break 'b132;
																									} else {
																										v492 = v476;
																										break 'b132;
																									}
																								}
																								{ let i = words1(iota(0)); stj_u64(v463, v492, |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v494 = fla((cx.fp as u64).wrapping_add(17664), 8);
																								{ let i = words1(iota(0)); stj_u64(v463, orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v372), splat(63)))), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v498 = if4da9a1712f54bc6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v463, a0, a1, v494, v466, v469);
																								v500 = ceq_r(v498, R([vdupq_n_u32(0); 1]));
																								v501 = and_r(v463, v500);
																								v502 = bsl_r(v501, splat(if false { u32::MAX } else { 0 }), v460);
																								v503 = orr_r(v461, v501);
																								v504 = bic_r(v477, v503);
																								v505 = any(&v504);
																								if v505 {
																									v507 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																									v508 = i9d2a273f792e715c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v504, a3, a4, v45, v507);
																									v510 = add_r(a4, mul_r(splat(24u32 as u32), v508));
																									v511 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																									v513 = add64(a3, cat_w(v510, R([vdupq_n_u32(0); 1])));
																									v514 = lda_u64(v513, v504);
																									v516 = lt64(v511, v514);
																									v517 = and_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										v521 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																										sta_u64(v513, v517, v521);
																										v525 = add64(a3, cat_w(add_r(v510, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v526 = ld64n((cx.fp as u64).wrapping_add(17408) as u64);
																										sta_u64(v525, v517, v526);
																										v530 = add64(a3, cat_w(add_r(v510, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v531 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																										sta_u64(v530, v517, v531);
																										v536 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v508)), R([vdupq_n_u32(0); 1])));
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
									v553 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v548)), R([vdupq_n_u32(0); 1]))), v195);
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
													v575 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v566)), R([vdupq_n_u32(0); 1])));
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
														v604 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v594)), R([vdupq_n_u32(0); 1])));
														v605 = lda_u32(v604, v593);
														v607 = cne_r(v605, splat(4294967295u32 as u32));
														v608 = and_r(v593, v607);
														v609 = any(&v608);
														if v609 {
															v612 = add_r(a4, splat(114688u32 as u32));
															v613 = lda_u32(v604, v608);
															v618 = lda_u8(add64(a3, cat_w(add_r(v612, R(core::array::from_fn(|r| vshlq_u32(v613.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v608);
															v620 = bsl_r(v608, sub_r(v595, splat(1u32 as u32)), v595);
															v622 = lda_u32(add64(a1, splat64(56u64 as u64)), v608);
															sta_u8(add64(a5, cat_w(add_r(add_r(v622, splat(24u32 as u32)), v620), R([vdupq_n_u32(0); 1]))), v608, v618);
															v631 = bsl_w(v608, orr_r(v596, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v618, R([vdupq_n_u32(0); 1]))), splat(63)))), v596);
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
																	v659 = add64(a5, cat_w(add_r(add_r(v655, splat(24u32 as u32)), v641), R([vdupq_n_u32(0); 1])));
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

/// `ord_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ee1ceb9629f4c25(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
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
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i42c22817a610bfe6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v71, a0, v81, v20);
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ef5e4d1a1887f19(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: i64;
	let mut v80: i64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i64;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: i32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v135: i32;
	let mut v132: i32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v153: i64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v160: i64;
	'b3: {
		v1 = k;
		v24 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (a1 & 255u32);
		v35 = (a1.wrapping_shr(16u32 as u32) & 255u32);
		if ((((a1.wrapping_shr(8u32 as u32) & 255u32)) == 253u32)) {
			v40 = 4u32.wrapping_add(v33);
			v42 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v42.wrapping_mul(v28).wrapping_add(v40))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = (((v24.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v49)) as u64))) as u64)) as *const u64).read_unaligned();
			v55 = (v54 as i64);
			v80 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = v26.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v65 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(v28).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v66 = i96beabfc806dc572(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v30, v65, v33);
				v70 = (((v30.wrapping_add(((v66.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v71 = ie1467d4ba78b96b0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v70);
				v74 = v30.wrapping_add(((v66.wrapping_add(12u32) as u64)));
				v75 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((((v75.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v83 = ib1a0a8a1cff596ed(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, a0.wrapping_add(208u64), v71);
					v86 = v83;
					break 'b6;
				} else {
					v86 = 4294967295u32;
					break 'b6;
				}
			}
			if ((v86 != 4294967295u32)) {
				v89 = a0.wrapping_add(208u64);
				v90 = (cx.fp as u64).wrapping_add(17920);
				core::ptr::copy((v89 as u64) as *const u8, (v90 as u64) as *mut u8, 56);
				v92 = (((v90 as u64)) as *const u64).read_unaligned();
				v93 = (cx.fp as u64).wrapping_add(17952);
				v94 = (((v93 as u64)) as *const u32).read_unaligned();
				v99 = (((v92.wrapping_add((((v94.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1, a0, v99);
				v101 = 4u32.wrapping_add(v33);
				v102 = (((v57 as u64)) as *const u32).read_unaligned();
				v109 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v28).wrapping_add(v101))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v100, v109, v35);
				v80 = v110;
				break 'b3;
			} else {
				'b13: {
					v112 = (((v57 as u64)) as *const u32).read_unaligned();
					v119 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v112.wrapping_mul(v28).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v119 as i32);
					v121 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((((v121.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v126 = (((v74 as u64)) as *const u32).read_unaligned();
						if ((((v126.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							v132 = v120.wrapping_neg();
							v135 = v132;
							break 'b13;
						} else {
							v135 = v120;
							break 'b13;
						}
					} else {
						v135 = v120;
						break 'b13;
					}
				}
				'b18: {
					v136 = 4u32.wrapping_add(v33);
					v137 = (((v57 as u64)) as *const u32).read_unaligned();
					v144 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v137.wrapping_mul(v28).wrapping_add(v136))) as u64))) as u64)) as *const u32).read_unaligned();
					v145 = a0.wrapping_add(208u64);
					v146 = i855849d81d1b32c2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v145, v71);
					if ((((v144 & 2147483648u32)) != 0u32)) {
						if ((v146 != 4294967295u32)) {
							v153 = i5b820eab90902914(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v145, v146, v144, v35);
							v80 = v153;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v156 = (((v74 as u64)) as *const u32).read_unaligned();
				v159 = i384c09c5a3bda961(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v71, ((v156.wrapping_shr(8u32 as u32) & 255u32)), v135);
				v160 = id83eb18189a6f22b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v32, v71, v159, v144, v35);
				v80 = v160;
				break 'b3;
			}
		}
	}
	return v80;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f459d8a82fcc109(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i06384c6d80f73bdf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v54 = v46.wrapping_mul(v44);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f5c43e74505b178(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v17, v46);
								v63 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v62);
								v65 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v58, 80);
								v67 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, v63, v46, splat(2u32 as u32));
								v68 = eq64(v67, a3);
								v69 = v68;
								v70 = and_r(v58, v69);
								v71 = any(&v70);
								if v71 {
									v74 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v17, v46);
									ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v70, 80);
									v77 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, v63, v46, splat(3u32 as u32));
									v79 = bsl_r(v70, eq64(v77, a4), v68);
									v82 = v79;
									break 'b12;
								} else {
									v82 = v68;
									break 'b12;
								}
							}
							'b15: {
								v83 = v82;
								v84 = and_r(v58, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v17, v46);
									ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v63, v46, splat(4u32 as u32));
									v92 = bsl_r(v84, eq64(v90, splat64(a5 as u64)), v82);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v82;
									break 'b15;
								}
							}
							'b18: {
								v96 = v95;
								v97 = and_r(v58, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i210345fb0079933c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v17, v46);
									ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v100);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v97, 80);
									v103 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, v63, v46, splat(5u32 as u32));
									v105 = bsl_r(v97, (lo::<1, 2>(v103)), v47);
									v106 = orr_r(v48, v97);
									(v109, v110) = (v106, v105);
									break 'b18;
								} else {
									(v109, v110) = (v48, v47);
									break 'b18;
								}
							}
							v111 = bic_r(v58, v109);
							v112 = any(&v111);
							if v112 {
								v114 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v111, v21);
								(v45, v46, v47, v48) = (v111, v114, v110, v109);
								continue 'l4;
							} else {
								(v51, v52) = (v109, v110);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f5d08e0a1b694f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v123: u64;
	let mut v124: R<1>;
	let mut v130: u32;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v139: i64;
	let mut v142: i32;
	let mut v146: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			i100ab5ef4cb30618(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v97, v33);
			if v62 {
				'b20: {
					v112 = iac875c67b829b288(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v97, v33);
					break 'b15;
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
	'b21: {
		v104 = fla((cx.fp as u64).wrapping_add(10496), 248);
		i5e87be317ec743a4(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, a0, a1);
		v106 = fla((cx.fp as u64).wrapping_add(36864), 248);
		cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(36864), &v6, 248);
		ie9f46e43b9e29b18(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v33, v104, a3, a4, a5, a6);
		ie3bd897ea09303d4(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = i19e84b3ac04fcbe5(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v97, a8, 1u32, v110, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned((words1(v124)[last(&v97)] as u32));
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v130 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v130 == 4294967295u32)) {
		return ;
	} else {
		v134 = i19e84b3ac04fcbe5(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v33, a1, v130, a4, a5, a6);
		if v98 {
			v136 = v91.wrapping_add(216u32);
			v139 = (((v136 & ((!0u32)))) as i64);
			v142 = (((a1.wrapping_add(((v136 as u64))) as u64)) as *const i32).read_unaligned();
			v146 = (v139.wrapping_add((((v142 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			ie980564791373f69(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v97, a1, v146.wrapping_add(8u32.wrapping_mul(a3)), splat(v130 as u32), v110, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fc3346da2c033b7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = i5c1d47763806c5bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fc3a454598b545a(cx: Cx) {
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
	i6639e4aacc353dfe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fdd5096abb6bd3a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(splat(v35 as u32), v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = i0f7e21ef9d62801b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v47, a0, a1, splat(v35 as u32));
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = ib179d0c6e5b5bf04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i900ebd2b889fef66(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v174: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v184: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v178: i64;
	let mut v181: u64;
	let mut v182: bool;
	let mut v187: i64;
	let mut v190: i32;
	let mut v194: u32;
	let mut v196: u32;
	let mut v338: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v201: u32;
	let mut v209: u32;
	let mut v217: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v213: u8;
	let mut v218: bool;
	let mut v349: R<1>;
	let mut v351: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v340: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v224: u64;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v372: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v222: bool;
	let mut v248: u32;
	let mut v251: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v237: u32;
	let mut v262: bool;
	let mut v260: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v268: u8;
	let mut v270: bool;
	let mut v273: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v295: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v257: u32;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v305: u32;
	let mut v306: i32;
	let mut v307: bool;
	let mut v310: bool;
	let mut v258: u32;
	let mut v277: bool;
	let mut v292: u32;
	let mut v283: u8;
	let mut v285: bool;
	let mut v288: bool;
	let mut v293: u32;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v324: u32;
	let mut v325: i32;
	let mut v326: bool;
	let mut v329: bool;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v28 = a0.wrapping_add(184u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b36: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b36;
								} else {
									v114 = v102;
									break 'b36;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b29: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b29;
				} else {
					v134 = v88;
					break 'b29;
				}
			}
			'b49: {
				if v134 {
					v118 = v87;
					'l48: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b79: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b79;
								} else {
									v150 = v138;
									break 'b79;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l48;
							} else {
								v122 = v119;
								break 'b49;
							}
						} else {
							v122 = v119;
							break 'b49;
						}
					}
				} else {
					v122 = v87;
					break 'b49;
				}
			}
			'b70: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b70;
				} else {
					v157 = 0u32;
					break 'b70;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v176, v177) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v178 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v177);
							v181 = ((v176 ^ ((v178 as u64)))).wrapping_mul(15485907386658061715u64);
							v182 = any(&v6);
							if v182 {
								v201 = v177.wrapping_add(1u32);
								if v182 {
									if ((v201 < v75)) {
										(v176, v177) = (v181, v201);
										continue 'l24;
									} else {
										v184 = v181;
										break 'b25;
									}
								} else {
									v184 = v181;
									break 'b25;
								}
							} else {
								v184 = v181;
								break 'b25;
							}
						}
					} else {
						v184 = 2685821657736338717u64;
						break 'b25;
					}
				}
				'b42: {
					v187 = (((v76 & ((!0u32)))) as i64);
					v190 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
					v194 = (v187.wrapping_add((((v190 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v196 = (v184.wrapping_shr(56u64 as u32) as u32);
					if ((v73 < v72)) {
						v209 = v73;
						'l41: loop {
							'b63: {
								v213 = (((v29.wrapping_add(((v194.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v213 as u32)) == v196)) {
									v224 = (((v28 as u64)) as *const u64).read_unaligned();
									v225 = (((v45 as u64)) as *const u32).read_unaligned();
									v230 = (((v224.wrapping_add(((v225.wrapping_add(4u32.wrapping_mul(v209)) as u64))) as u64)) as *const u32).read_unaligned();
									v231 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v230, v75);
									if ((v231 == (0i64 as i32))) {
										v217 = v209;
										break 'b42;
									} else {
										break 'b63;
									}
								} else {
									break 'b63;
								}
							}
							v222 = any(&v6);
							if v222 {
								v237 = v209.wrapping_add(1u32);
								if v222 {
									if ((v237 < v72)) {
										v209 = v237;
										continue 'l41;
									} else {
										v217 = v72;
										break 'b42;
									}
								} else {
									v217 = v72;
									break 'b42;
								}
							} else {
								v217 = v72;
								break 'b42;
							}
						}
					} else {
						v217 = v72;
						break 'b42;
					}
				}
				v218 = any(&v6);
				if v218 {
					'b75: {
						if ((v217 < v72)) {
							'b86: {
								v248 = v217.wrapping_add(1u32);
								if v218 {
									'b92: {
										v262 = (v248 < v72);
										if v262 {
											v268 = (((v29.wrapping_add(((v194.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
											v270 = (((v268 as u32)) == v196);
											v273 = v270;
											break 'b92;
										} else {
											v273 = v262;
											break 'b92;
										}
									}
									if v273 {
										v257 = v248;
										'l101: loop {
											v258 = v257.wrapping_add(1u32);
											if v218 {
												'b110: {
													v277 = (v258 < v72);
													if v277 {
														v283 = (((v29.wrapping_add(((v194.wrapping_add(v258) as u64))) as u64)) as *const u8).read_unaligned();
														v285 = (((v283 as u32)) == v196);
														v288 = v285;
														break 'b110;
													} else {
														v288 = v277;
														break 'b110;
													}
												}
												if v288 {
													v257 = v258;
													continue 'l101;
												} else {
													v260 = v258;
													break 'b86;
												}
											} else {
												v260 = v258;
												break 'b86;
											}
										}
									} else {
										v260 = v248;
										break 'b86;
									}
								} else {
									v260 = v248;
									break 'b86;
								}
							}
							if v218 {
								'b102: {
									v295 = (v260 > v248);
									if v295 {
										v298 = v260.wrapping_sub(1u32);
										v299 = (((v28 as u64)) as *const u64).read_unaligned();
										v300 = (((v45 as u64)) as *const u32).read_unaligned();
										v305 = (((v299.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *const u32).read_unaligned();
										v306 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v305, v75);
										v307 = (v306 != (0i64 as i32));
										v310 = v307;
										break 'b102;
									} else {
										v310 = v295;
										break 'b102;
									}
								}
								if v310 {
									v292 = v260;
									'l109: loop {
										v293 = v292.wrapping_sub(1u32);
										if v218 {
											'b117: {
												v314 = (v293 > v248);
												if v314 {
													v317 = v293.wrapping_sub(1u32);
													v318 = (((v28 as u64)) as *const u64).read_unaligned();
													v319 = (((v45 as u64)) as *const u32).read_unaligned();
													v324 = (((v318.wrapping_add(((v319.wrapping_add(4u32.wrapping_mul(v317)) as u64))) as u64)) as *const u32).read_unaligned();
													v325 = iff3577c804cb50b5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v324, v75);
													v326 = (v325 != (0i64 as i32));
													v329 = v326;
													break 'b117;
												} else {
													v329 = v314;
													break 'b117;
												}
											}
											if v329 {
												v292 = v293;
												continue 'l109;
											} else {
												v251 = v293;
												break 'b75;
											}
										} else {
											v251 = v293;
											break 'b75;
										}
									}
								} else {
									v251 = v260;
									break 'b75;
								}
							} else {
								v251 = v260;
								break 'b75;
							}
						} else {
							v251 = v217;
							break 'b75;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v217);
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v251);
					(v172, v173) = (v12, v6);
					break 'b13;
				} else {
					(v172, v173) = (v6, v12);
					break 'b13;
				}
			} else {
				(v172, v173) = (v6, v12);
				break 'b13;
			}
		} else {
			(v172, v173) = (v6, v12);
			break 'b13;
		}
	}
	v174 = any(&v172);
	if v174 {
		(v335, v336, v337) = (v172, splat(v73 as u32), splat(v72 as u32));
		'l26: loop {
			'b45: {
				v338 = any(&v335);
				if v338 {
					v343 = clt_r(v336, v337);
					v344 = and_r(v335, v343);
					v345 = any(&v344);
					if v345 {
						v349 = R(core::array::from_fn(|r| vshlq_u32(add_r(v336, v337).0[r], vdupq_n_s32(-1))));
						v351 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v28 as u64)) as *const u64).read_unaligned();
						v353 = (((v45 as u64)) as *const u32).read_unaligned();
						v355 = add_r(splat(v353 as u32), mul_r(splat(4u32 as u32), v349));
						v358 = ld_u32((0u64.wrapping_add((v352 as u64))) as *const u8, ix_on(v344, v355), 1);
						v359 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v344, splat64(a0 as u64), splat64(v28 as u64), v358, splat(v351 as u32));
						v361 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v362 = and_r(v344, v361);
						v363 = bic_r(v344, v361);
						v365 = bsl_r(v362, add_r(v349, splat(1u32 as u32)), v336);
						v366 = bsl_r(v363, v349, v337);
						v367 = bic_r(v344, v173);
						(v335, v336, v337) = (v367, v365, v366);
						continue 'l26;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			v340 = bic_r(v172, v173);
			(v370, v371) = (v340, v336);
			'l56: loop {
				'b78: {
					v372 = any(&v370);
					if v372 {
						'b87: {
							v379 = clt_r(v371, splat(v39 as u32));
							v380 = v379;
							v381 = and_r(v370, v380);
							v382 = any(&v381);
							if v382 {
								v386 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v387 = (((v28 as u64)) as *const u64).read_unaligned();
								v388 = (((v45 as u64)) as *const u32).read_unaligned();
								v390 = add_r(splat(v388 as u32), mul_r(splat(4u32 as u32), v371));
								v393 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v381, v390), 1);
								v394 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v381, splat64(a0 as u64), splat64(v28 as u64), v393, splat(v386 as u32));
								v396 = bsl_r(v381, ceq_r(v394, splat((0i64 as i32) as u32)), v379);
								v399 = v396;
								break 'b87;
							} else {
								v399 = v379;
								break 'b87;
							}
						}
						v400 = v399;
						v401 = and_r(v370, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v371, splat(1u32 as u32)), v371);
							v406 = bic_r(v401, v173);
							(v370, v371) = (v406, v405);
							continue 'l56;
						} else {
							break 'b78;
						}
					} else {
						break 'b78;
					}
				}
				if any(&v340) { (((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v336)[last(&v340)] as u32)); }
				if any(&v340) { (((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v371)[last(&v340)] as u32)); }
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90ae1411609ce249(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90b1dbacfac953bf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(37120), 368);
	v8 = fla((cx.fp as u64).wrapping_add(48896), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
	v10 = fla((cx.fp as u64).wrapping_add(90624), 368);
	cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
	v13 = fla((cx.fp as u64).wrapping_add(37424), 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(37400), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(37384), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(60928), 368);
	cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v25 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v6);
	return v25;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90cf8c651967c395(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90df6f23b224d40f(cx: Cx) {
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
	if5924a8344c6f3e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90e282520988ad74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i06384c6d80f73bdf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44).wrapping_mul(v46);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i912634f18e25d4a2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v62: i64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v77: u64;
	let mut v78: i64;
	let mut v79: R<2>;
	let mut v80: i64;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v75: R<1>;
	let mut v105: u32;
	let mut v95: R<1>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: u32;
	let mut v167: bool;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v182: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v175: R<2>;
	let mut v179: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i2a2498295c1a19b6(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, splat64(a1 as u64));
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = if38d0e3c1305f22d(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v42, a1, v36, a2);
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v68 = cge_r(v36, v24);
									v69 = v68;
									v70 = bic_r(v32, v69);
									v71 = any(&v70);
									if v71 {
										v77 = a0.wrapping_add(24u64);
										v78 = (((v77 as u64)) as *const i64).read_unaligned();
										v79 = sub64(v51, splat64(v78 as u64));
										v80 = (((v77 as u64)) as *const i64).read_unaligned();
										v81 = ge64s(v51, splat64(v80 as u64));
										v83 = and_r(v81, ge64s(v79, splat64((0i64 as i64) as u64)));
										v86 = and_r(v83, lt64s(v79, splat64((4096i64 as i64) as u64)));
										v87 = bic_r(v70, v86);
										v91 = bsl_r(v70, cne_r(bsl_r(v87, splat(4294967295u32 as u32), (lo::<1, 2>(v79))), splat(4294967295u32 as u32)), v68);
										v94 = v91;
										break 'b20;
									} else {
										v94 = v68;
										break 'b20;
									}
								}
								v95 = bsl_r(v32, v94, splat(if v55 { u32::MAX } else { 0 }));
								v74 = v95;
								break 'b18;
							} else {
								v74 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v75 = bsl_r(v32, v74, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v75;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = iea0e521bc70ab09d(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v62 = (a5 as i64);
					v64 = ceq_r(a3, splat(0u32 as u32));
					v65 = and_r(v32, v64);
					v66 = any(&v65);
					if v66 {
						((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v105 = ((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					if ((v105 != 0u32)) {
						'b27: {
							if v44 {
								v113 = i42c81d183e838b6c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v42, a0, v51);
								v116 = v113;
								break 'b27;
							} else {
								v116 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v117 = bsl_w(v43, splat64(0u64 as u64), v116);
						v120 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, (lo::<1, 2>(and_r(v117, splat64(65535u64 as u64)))), a3, a4, a5);
						v123 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, (lo::<1, 2>(shr64(v117, (16u64 as u32) % 64))), a3, a4, a5);
						v125 = eq64(v117, splat64(1u64 as u64));
						v126 = bic_r(v32, v125);
						v128 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v66 {
							v130 = sub_r(v24, splat(v27 as u32));
							v132 = clt_r(v130, splat(a4 as u32));
							v133 = bic_r(v65, v132);
							v135 = cat_w(bsl_r(v133, splat(a4 as u32), v130), R([vdupq_n_u32(0); 1]));
							v136 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v136 as u64), v135))[last(&v65)] as u64));
							if ((v39 == 1u32)) {
								v142 = a0.wrapping_add(40u64);
								v143 = (v120 as u64);
								v146 = v143.wrapping_add((((v123 as u64)).wrapping_shl(16u64 as u32)));
								v147 = (((v142 as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v147.wrapping_add(v146));
								v150 = a0.wrapping_add(32u64);
								v151 = (v128 as u64);
								v152 = (((v150 as u64)) as *const u64).read_unaligned();
								(((v150 as u64)) as *mut u64).write_unaligned(v152.wrapping_add(v151));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v66 {
							v159 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v160 = bic_r(v65, v159);
							v162 = bsl_r(v160, splat(v27.wrapping_add(a4) as u32), v24);
							(v165, v166) = (v65, v27);
							'l28: loop {
								v167 = any(&v165);
								if v167 {
									v170 = clt_r(splat(v166 as u32), v162);
									v171 = and_r(v165, v170);
									v172 = any(&v171);
									if v172 {
										v175 = i3f052216b71e7179(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v171, a1, v166, a2);
										i27f030b431e3a01a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v171, a0, v175, 1u64);
										if v172 {
											v179 = v166.wrapping_add(1u32);
											(v165, v166) = (v171, v179);
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
				}
				if v33 {
					v182 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v182);
					continue 'l1;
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

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9136e0b9ec5ed93e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v28: R<2>;
	let mut v34: R<1>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i916605a68375418b(cx: Cx) {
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
	ic9ef215155731919(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91a2f8498f4d4b99(cx: Cx) {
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
	idb44b04d1f8f53dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, splat64(v5 as u64), v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

