//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_search`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36750a22de58529(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v19: bool;
	let mut v29: u64;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v145: bool;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v128: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v228: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v582: R<1>;
	let mut v587: R<2>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v261: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v263: R<1>;
	let mut v579: R<1>;
	let mut v602: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v604: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v308: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v310: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v632: bool;
	let mut v302: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v634: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v382: bool;
	let mut v671: R<1>;
	let mut v673: R<1>;
	let mut v676: u32;
	let mut v677: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v370: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v678: u64;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v686: R<1>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v691: R<1>;
	let mut v695: R<2>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v704: u32;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v575: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: u64;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: u64;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v471: R<2>;
	let mut v475: R<2>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v568: R<2>;
	'b4: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v29 = 0u64;
		v33 = (l64(a0)[first(&v6)] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v6, v35);
		v37 = (l64(a1)[first(&v6)] as u64);
		v39 = eq64(a1, splat64(v37 as u64));
		v40 = bic_r(v6, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a3)[first(&v6)] as u64);
		v44 = eq64(a3, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a5)[first(&v6)] as u64);
		v49 = eq64(a5, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			(v59, v60, v61, v62, v63) = (v6, splat(0u32 as u32), v13, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v64 = any(&v59);
					if v64 {
						v73 = lda_u32(add64(a1, splat64(52u64 as u64)), v59);
						v75 = clt_r(v60, v73);
						v76 = and_r(v59, v75);
						v77 = any(&v76);
						if v77 {
							'b14: {
								v83 = ne64(and_r(shrv64(a2, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v84 = v83;
								v85 = bic_r(v76, v84);
								v86 = any(&v85);
								if v86 {
									v89 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v85, a0, a1, v60);
									v91 = bsl_r(v85, ceq_r(v89, R([vdupq_n_u32(0); 1])), v83);
									v94 = v91;
									break 'b14;
								} else {
									v94 = v83;
									break 'b14;
								}
							}
							'b22: {
								v95 = v94;
								v96 = and_r(v76, v95);
								v97 = bic_r(v76, v96);
								v98 = bic_r(v97, v61);
								v99 = any(&v98);
								if v99 {
									v102 = ceq_r(v62, splat(12u32 as u32));
									v103 = and_r(v98, v102);
									v104 = bsl_r(v103, splat(if false { u32::MAX } else { 0 }), v63);
									v105 = orr_r(v61, v103);
									v106 = bic_r(v98, v96);
									v107 = bic_r(v106, v105);
									v108 = any(&v107);
									if v108 {
										v120 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v62), R([vdupq_n_u32(0); 1])));
										sta_u8(v120, v107, and_r(v60, splat(0xff)));
										v124 = bsl_r(v107, add_r(v62, splat(1u32 as u32)), v62);
										(v111, v112, v113) = (v105, v124, v104);
										break 'b22;
									} else {
										(v111, v112, v113) = (v105, v62, v104);
										break 'b22;
									}
								} else {
									(v111, v112, v113) = (v61, v62, v63);
									break 'b22;
								}
							}
							v114 = bic_r(v76, v111);
							v115 = any(&v114);
							if v115 {
								v128 = bsl_r(v114, add_r(v60, splat(1u32 as u32)), v60);
								(v59, v60, v61, v62, v63) = (v114, v128, v111, v112, v113);
								continue 'l3;
							} else {
								(v66, v67, v68) = (v111, v112, v113);
								break 'b9;
							}
						} else {
							(v66, v67, v68) = (v61, v62, v63);
							break 'b9;
						}
					} else {
						(v66, v67, v68) = (v61, v62, v63);
						break 'b9;
					}
				}
				v69 = bic_r(v6, v66);
				v70 = any(&v69);
				if v70 {
					v132 = clt_r(v67, splat(2u32 as u32));
					v133 = and_r(v69, v132);
					v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v68);
					v135 = orr_r(v66, v133);
					v136 = bic_r(v69, v135);
					v137 = any(&v136);
					if v137 {
						v140 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v67.0[r], vdupq_n_u32(31))))));
						(v143, v144) = (v136, splat(0u32 as u32));
						'l19: loop {
							'b29: {
								v145 = any(&v143);
								if v145 {
									v163 = clt_r(v144, v140);
									v164 = and_r(v143, v163);
									v165 = any(&v164);
									if v165 {
										sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v144)), R([vdupq_n_u32(0); 1]))), v164, splat64(18446744073709551615u64 as u64));
										v173 = bic_r(v164, v135);
										v174 = any(&v173);
										if v174 {
											v178 = bsl_r(v173, add_r(v144, splat(1u32 as u32)), v144);
											(v143, v144) = (v173, v178);
											continue 'l19;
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
							v147 = fla(cx.fp as u64 + 10496, 8);
							{ let i = words1(iota(0)); stj_u64(v136, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v149 = fla(cx.fp as u64 + 10752, 8);
							{ let i = words1(iota(0)); stj_u64(v136, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v151 = fla(cx.fp as u64 + 11008, 8);
							{ let i = words1(iota(0)); stj_u64(v136, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v153 = if185cbc16e14865c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v136, a0, a1, v147, v149, v151);
							v155 = ceq_r(v153, R([vdupq_n_u32(0); 1]));
							v156 = and_r(v136, v155);
							v157 = bsl_r(v156, splat(if false { u32::MAX } else { 0 }), v134);
							v158 = orr_r(v135, v156);
							v159 = bic_r(v136, v158);
							v160 = any(&v159);
							if v160 {
								v181 = ld64n((cx.fp as u64 + 10496) as u64);
								v182 = ia8356ccf1305eeca(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v159, a3, a4, v67, v181);
								v184 = add_r(a4, mul_r(splat(24u32 as u32), v182));
								v186 = add64(a3, cat_w(v184, R([vdupq_n_u32(0); 1])));
								v187 = ld64n((cx.fp as u64 + 10752) as u64);
								sta_u64(v186, v159, v187);
								v191 = add64(a3, cat_w(add_r(v184, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v192 = ld64n((cx.fp as u64 + 11008) as u64);
								sta_u64(v191, v159, v192);
								v196 = add64(a3, cat_w(add_r(v184, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v197 = ld64n((cx.fp as u64 + 10496) as u64);
								sta_u64(v196, v159, v197);
								v199 = add_r(a4, splat(98304u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v182)), R([vdupq_n_u32(0); 1]))), v159, splat(4294967295u32 as u32));
								(v207, v208, v209, v210, v211, v212, v213) = (v159, v182, v158, v157, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64));
								'l34: loop {
									'b39: {
										v214 = any(&v207);
										if v214 {
											v222 = clt_r(v208, v140);
											v223 = and_r(v207, v222);
											v224 = any(&v223);
											if v224 {
												'b45: {
													v228 = add_r(a4, mul_r(splat(24u32 as u32), v208));
													v231 = lda_u64(add64(a3, cat_w(v228, R([vdupq_n_u32(0); 1]))), v223);
													v233 = eq64(v231, splat64(18446744073709551615u64 as u64));
													v234 = and_r(v223, v233);
													v235 = bic_r(v223, v234);
													v236 = bic_r(v235, v209);
													v237 = any(&v236);
													if v237 {
														v243 = lda_u64(add64(a3, cat_w(add_r(v228, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
														v247 = lda_u64(add64(a3, cat_w(add_r(v228, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
														(v258, v259, v260) = (v236, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l44: loop {
															'b55: {
																v261 = any(&v258);
																if v261 {
																	v266 = clt_r(v259, v67);
																	v267 = and_r(v258, v266);
																	v268 = any(&v267);
																	if v268 {
																		'b64: {
																			v275 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v259), R([vdupq_n_u32(0); 1]))), v267);
																			v276 = v275;
																			v279 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v259.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v284 = and_r(v279, eq64(and_r(shrv64(v247, and_r(lo::<1, 2>(cat_w(v275, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v285 = v284;
																			v286 = and_r(v267, v285);
																			v287 = any(&v286);
																			if v287 {
																				v290 = i895f13009ab90995(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v286, a0, a1, v276, v247);
																				v291 = bsl_r(v286, v290, v284);
																				v294 = v291;
																				break 'b64;
																			} else {
																				v294 = v284;
																				break 'b64;
																			}
																		}
																		v295 = v294;
																		v296 = and_r(v267, v295);
																		v297 = bsl_r(v296, splat(if true { u32::MAX } else { 0 }), v260);
																		v298 = bic_r(v267, v209);
																		v299 = any(&v298);
																		if v299 {
																			v302 = bsl_r(v298, add_r(v259, splat(1u32 as u32)), v259);
																			(v258, v259, v260) = (v298, v302, v297);
																			continue 'l44;
																		} else {
																			v263 = v297;
																			break 'b55;
																		}
																	} else {
																		v263 = v260;
																		break 'b55;
																	}
																} else {
																	v263 = v260;
																	break 'b55;
																}
															}
															(v305, v306, v307) = (v236, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
															'l60: loop {
																'b74: {
																	v308 = any(&v305);
																	if v308 {
																		v313 = clt_r(v306, v67);
																		v314 = and_r(v305, v313);
																		v315 = any(&v314);
																		if v315 {
																			'b86: {
																				v322 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v306), R([vdupq_n_u32(0); 1]))), v314);
																				v323 = v322;
																				v326 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v306.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v332 = orr_r(v326, ne64(and_r(shrv64(v247, and_r(lo::<1, 2>(cat_w(v322, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v333 = and_r(v314, v332);
																				v334 = bic_r(v314, v333);
																				v335 = bic_r(v334, v209);
																				v336 = any(&v335);
																				if v336 {
																					'b92: {
																						v339 = v263;
																						v340 = and_r(v335, v339);
																						v341 = any(&v340);
																						if v341 {
																							v348 = i895f13009ab90995(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v340, a0, a1, v323, v247);
																							v350 = bsl_r(v340, ceq_r(v348, R([vdupq_n_u32(0); 1])), v263);
																							v353 = v350;
																							break 'b92;
																						} else {
																							v353 = v263;
																							break 'b92;
																						}
																					}
																					v354 = v353;
																					v355 = and_r(v335, v354);
																					v356 = orr_r(v333, v355);
																					v357 = bic_r(v335, v356);
																					v358 = bic_r(v357, v209);
																					v359 = any(&v358);
																					if v359 {
																						v361 = fla(cx.fp as u64 + 13824, 4);
																						v362 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v358, a0, a1, v323, v247, v361);
																						v364 = cne_r(v362, splat(0u32 as u32));
																						v365 = and_r(v358, v364);
																						v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v307);
																						v344 = v366;
																						break 'b86;
																					} else {
																						v344 = v307;
																						break 'b86;
																					}
																				} else {
																					v344 = v307;
																					break 'b86;
																				}
																			}
																			v345 = bic_r(v314, v209);
																			v346 = any(&v345);
																			if v346 {
																				v370 = bsl_r(v345, add_r(v306, splat(1u32 as u32)), v306);
																				(v305, v306, v307) = (v345, v370, v344);
																				continue 'l60;
																			} else {
																				v310 = v344;
																				break 'b74;
																			}
																		} else {
																			v310 = v307;
																			break 'b74;
																		}
																	} else {
																		v310 = v307;
																		break 'b74;
																	}
																}
																if v237 {
																	(v375, v376, v377, v378, v379, v380, v381) = (v236, splat(0u32 as u32), v209, v210, v211, v212, v213);
																	'l87: loop {
																		v382 = any(&v375);
																		if v382 {
																			v385 = clt_r(v376, v67);
																			v386 = and_r(v375, v385);
																			v387 = any(&v386);
																			if v387 {
																				'b110: {
																					v394 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v376), R([vdupq_n_u32(0); 1]))), v386);
																					v395 = v394;
																					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v376.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v399 = cat_w(v394, R([vdupq_n_u32(0); 1]));
																					v404 = orr_r(v398, ne64(and_r(shrv64(v247, and_r(lo::<1, 2>(v399), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v405 = and_r(v386, v404);
																					v406 = bic_r(v386, v405);
																					v407 = bic_r(v406, v377);
																					v408 = any(&v407);
																					if v408 {
																						'b113: {
																							v411 = v263;
																							v412 = and_r(v407, v411);
																							v413 = any(&v412);
																							if v413 {
																								v424 = i895f13009ab90995(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v412, a0, a1, v395, v247);
																								v426 = bsl_r(v412, ceq_r(v424, R([vdupq_n_u32(0); 1])), v263);
																								v429 = v426;
																								break 'b113;
																							} else {
																								v429 = v263;
																								break 'b113;
																							}
																						}
																						v430 = v429;
																						v431 = and_r(v407, v430);
																						v432 = orr_r(v405, v431);
																						v433 = bic_r(v407, v432);
																						v434 = bic_r(v433, v377);
																						v435 = any(&v434);
																						if v435 {
																							'b124: {
																								v437 = v310;
																								v438 = and_r(v434, v437);
																								v439 = any(&v438);
																								if v439 {
																									v442 = fla(cx.fp as u64 + 13824, 4);
																									v443 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v438, a0, a1, v395, v247, v442);
																									v445 = bsl_r(v438, ceq_r(v443, splat(0u32 as u32)), v310);
																									v448 = v445;
																									break 'b124;
																								} else {
																									v448 = v310;
																									break 'b124;
																								}
																							}
																							v449 = v448;
																							v450 = and_r(v434, v449);
																							v451 = orr_r(v432, v450);
																							v452 = bic_r(v434, v451);
																							v453 = bic_r(v452, v377);
																							v454 = any(&v453);
																							if v454 {
																								'b129: {
																									v456 = fla(cx.fp as u64 + 14080, 48);
																									v457 = fla(cx.fp as u64 + 15616, 48);
																									v458 = (l64(a0)[first(&v453)] as u64);
																									v460 = eq64(a0, splat64(v458 as u64));
																									v461 = bic_r(v453, v460);
																									v462 = (l64(a1)[first(&v453)] as u64);
																									v464 = eq64(a1, splat64(v462 as u64));
																									v465 = bic_r(v453, v464);
																									v466 = orr_r(v461, v465);
																									v467 = any(&v466);
																									if v467 {
																										i3ad8af7df260b477(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v453, a0, a1, v395, v247);
																										v471 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v453, 48);
																										break 'b129;
																									} else {
																										ia85bd76b85080ab2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v453, v458, v462, v395, v247);
																										v475 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v453, 48);
																										break 'b129;
																									}
																								}
																								cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v453, 48);
																								v479 = fla(cx.fp as u64 + 14124, 48);
																								v480 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																								v482 = ceq_r(v480, splat(0u32 as u32));
																								v483 = and_r(v453, v482);
																								v484 = bsl_r(v483, splat(if false { u32::MAX } else { 0 }), v378);
																								v485 = orr_r(v377, v483);
																								v486 = bic_r(v453, v451);
																								v487 = bic_r(v486, v485);
																								v488 = any(&v487);
																								if v488 {
																									'b134: {
																										v490 = fla(cx.fp as u64 + 17152, 8);
																										v491 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v487, v456, v231, v243);
																										{ let i = words1(iota(0)); stj_u64(v487, v491, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																										v493 = fla(cx.fp as u64 + 17408, 8);
																										v494 = fla(cx.fp as u64 + 14088, 48);
																										v495 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																										v496 = ge64(splat64(4294967295u64 as u64), v243);
																										v499 = and_r(v496, ge64(splat64(4294967295u64 as u64), v495));
																										v500 = and_r(v487, v499);
																										v503 = bsl_w(v500, shr64(mul64(v243, v495), (16u64 as u32) % 64), v379);
																										v504 = bic_r(v487, v451);
																										v505 = bic_r(v504, v500);
																										v506 = any(&v505);
																										if v506 {
																											v510 = ge64(v243, v495);
																											v511 = and_r(v505, v510);
																											v512 = bic_r(v505, v510);
																											v514 = bsl_w(v512, v495, bsl_w(v511, v243, v380));
																											v516 = bsl_w(v512, v243, bsl_w(v511, v495, v381));
																											v518 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v505, shr64(v514, (16u64 as u32) % 64), v516);
																											v519 = bsl_w(v505, v518, v503);
																											(v522, v523, v524) = (v519, v514, v516);
																											break 'b134;
																										} else {
																											(v522, v523, v524) = (v503, v380, v381);
																											break 'b134;
																										}
																									}
																									{ let i = words1(iota(0)); stj_u64(v487, v522, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v526 = fla(cx.fp as u64 + 17664, 8);
																									{ let i = words1(iota(0)); stj_u64(v487, orr_r(v247, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v399), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v530 = if185cbc16e14865c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v487, a0, a1, v526, v490, v493);
																									v532 = ceq_r(v530, R([vdupq_n_u32(0); 1]));
																									v533 = and_r(v487, v532);
																									v534 = bsl_r(v533, splat(if false { u32::MAX } else { 0 }), v484);
																									v535 = orr_r(v485, v533);
																									v536 = bic_r(v504, v535);
																									v537 = any(&v536);
																									if v537 {
																										v539 = ld64n((cx.fp as u64 + 17664) as u64);
																										v540 = ia8356ccf1305eeca(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v536, a3, a4, v67, v539);
																										v542 = add_r(a4, mul_r(splat(24u32 as u32), v540));
																										v543 = ld64n((cx.fp as u64 + 17152) as u64);
																										v545 = add64(a3, cat_w(v542, R([vdupq_n_u32(0); 1])));
																										v546 = lda_u64(v545, v536);
																										v548 = lt64(v543, v546);
																										v549 = and_r(v536, v548);
																										v550 = any(&v549);
																										if v550 {
																											v553 = ld64n((cx.fp as u64 + 17152) as u64);
																											sta_u64(v545, v549, v553);
																											v557 = add64(a3, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v558 = ld64n((cx.fp as u64 + 17408) as u64);
																											sta_u64(v557, v549, v558);
																											v562 = add64(a3, cat_w(add_r(v542, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v563 = ld64n((cx.fp as u64 + 17664) as u64);
																											sta_u64(v562, v549, v563);
																											v568 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v540)), R([vdupq_n_u32(0); 1])));
																											sta_u32(v568, v549, orr_r(v208, R(core::array::from_fn(|r| vshlq_u32(v376.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																											(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																											break 'b110;
																										} else {
																											(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																											break 'b110;
																										}
																									} else {
																										(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																										break 'b110;
																									}
																								} else {
																									(v416, v417, v418, v419, v420) = (v485, v484, v379, v380, v381);
																									break 'b110;
																								}
																							} else {
																								(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																								break 'b110;
																							}
																						} else {
																							(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																							break 'b110;
																						}
																					} else {
																						(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																						break 'b110;
																					}
																				}
																				v421 = bic_r(v386, v416);
																				v422 = any(&v421);
																				if v422 {
																					v575 = bsl_r(v421, add_r(v376, splat(1u32 as u32)), v376);
																					(v375, v376, v377, v378, v379, v380, v381) = (v421, v575, v416, v417, v418, v419, v420);
																					continue 'l87;
																				} else {
																					(v250, v251, v252, v253, v254) = (v416, v417, v418, v419, v420);
																					break 'b45;
																				}
																			} else {
																				(v250, v251, v252, v253, v254) = (v377, v378, v379, v380, v381);
																				break 'b45;
																			}
																		} else {
																			(v250, v251, v252, v253, v254) = (v377, v378, v379, v380, v381);
																			break 'b45;
																		}
																	}
																} else {
																	(v250, v251, v252, v253, v254) = (v209, v210, v211, v212, v213);
																	break 'b45;
																}
															}
														}
													} else {
														(v250, v251, v252, v253, v254) = (v209, v210, v211, v212, v213);
														break 'b45;
													}
												}
												v255 = bic_r(v223, v250);
												v256 = any(&v255);
												if v256 {
													v579 = bsl_r(v255, add_r(v208, splat(1u32 as u32)), v208);
													(v207, v208, v209, v210, v211, v212, v213) = (v255, v579, v250, v251, v252, v253, v254);
													continue 'l34;
												} else {
													(v216, v217) = (v250, v251);
													break 'b39;
												}
											} else {
												(v216, v217) = (v209, v210);
												break 'b39;
											}
										} else {
											(v216, v217) = (v209, v210);
											break 'b39;
										}
									}
									v218 = bic_r(v159, v216);
									v219 = any(&v218);
									if v219 {
										v582 = sub_r(v140, splat(1u32 as u32));
										v587 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v582)), R([vdupq_n_u32(0); 1]))), v218);
										v589 = eq64(v587, splat64(18446744073709551615u64 as u64));
										v590 = and_r(v218, v589);
										v591 = bsl_r(v590, splat(if false { u32::MAX } else { 0 }), v217);
										v592 = orr_r(v216, v590);
										v593 = bic_r(v218, v592);
										v594 = any(&v593);
										if v594 {
											(v599, v600, v601) = (v593, v582, splat(0u32 as u32));
											'l52: loop {
												'b63: {
													v602 = any(&v599);
													if v602 {
														v609 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v600)), R([vdupq_n_u32(0); 1])));
														v610 = lda_u32(v609, v599);
														v612 = cne_r(v610, splat(4294967295u32 as u32));
														v613 = and_r(v599, v612);
														v614 = any(&v613);
														if v614 {
															v618 = bsl_r(v613, add_r(v601, splat(1u32 as u32)), v601);
															v619 = bic_r(v613, v592);
															v620 = any(&v619);
															if v620 {
																v623 = lda_u32(v609, v619);
																v625 = bsl_r(v619, and_r(v623, splat(65535u32 as u32)), v600);
																(v599, v600, v601) = (v619, v625, v618);
																continue 'l52;
															} else {
																v604 = v618;
																break 'b63;
															}
														} else {
															v604 = v601;
															break 'b63;
														}
													} else {
														v604 = v601;
														break 'b63;
													}
												}
												(v628, v629, v630, v631) = (v593, v582, v604, splat64(0u64 as u64));
												'l69: loop {
													'b83: {
														v632 = any(&v628);
														if v632 {
															v639 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v629)), R([vdupq_n_u32(0); 1])));
															v640 = lda_u32(v639, v628);
															v642 = cne_r(v640, splat(4294967295u32 as u32));
															v643 = and_r(v628, v642);
															v644 = any(&v643);
															if v644 {
																v647 = add_r(a4, splat(114688u32 as u32));
																v648 = lda_u32(v639, v643);
																v653 = lda_u8(add64(a3, cat_w(add_r(v647, R(core::array::from_fn(|r| vshlq_u32(v648.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v643);
																v655 = bsl_r(v643, sub_r(v630, splat(1u32 as u32)), v630);
																v657 = lda_u32(add64(a1, splat64(56u64 as u64)), v643);
																sta_u8(add64(a5, cat_w(add_r(add_r(v657, splat(24u32 as u32)), v655), R([vdupq_n_u32(0); 1]))), v643, v653);
																v666 = bsl_w(v643, orr_r(v631, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v653, R([vdupq_n_u32(0); 1]))), splat(63)))), v631);
																v667 = bic_r(v643, v592);
																v668 = any(&v667);
																if v668 {
																	v671 = lda_u32(v639, v667);
																	v673 = bsl_r(v667, and_r(v671, splat(65535u32 as u32)), v629);
																	(v628, v629, v630, v631) = (v667, v673, v655, v666);
																	continue 'l69;
																} else {
																	v634 = v666;
																	break 'b83;
																}
															} else {
																v634 = v631;
																break 'b83;
															}
														} else {
															v634 = v631;
															break 'b83;
														}
													}
													'b98: {
														if v594 {
															(v676, v677) = (0u32, v604);
															'l97: loop {
																'b107: {
																	v678 = (v676 as u64);
																	v682 = eq64(and_r(shr64(v634, (v678 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v683 = and_r(v593, v682);
																	v684 = any(&v683);
																	if v684 {
																		v691 = lda_u32(add64(a1, splat64(56u64 as u64)), v683);
																		v695 = add64(a5, cat_w(add_r(add_r(v691, splat(24u32 as u32)), v677), R([vdupq_n_u32(0); 1])));
																		sta_u8(v695, v683, splat(((v676 as u8)) as u32));
																		v699 = bsl_r(v683, add_r(v677, splat(1u32 as u32)), v677);
																		v702 = v699;
																		break 'b107;
																	} else {
																		v702 = v677;
																		break 'b107;
																	}
																}
																if v594 {
																	v704 = v676.wrapping_add(1u32);
																	if v594 {
																		if ((v704 < 64u32)) {
																			(v676, v677) = (v704, v702);
																			continue 'l97;
																		} else {
																			break 'b98;
																		}
																	} else {
																		break 'b98;
																	}
																} else {
																	break 'b98;
																}
															}
														} else {
															break 'b98;
														}
													}
													v686 = bsl_r(v593, splat(if true { u32::MAX } else { 0 }), v591);
													v57 = v686;
													break 'b4;
												}
											}
										} else {
											v57 = v591;
											break 'b4;
										}
									} else {
										v57 = v217;
										break 'b4;
									}
								}
							} else {
								v57 = v157;
								break 'b4;
							}
						}
					} else {
						v57 = v134;
						break 'b4;
					}
				} else {
					v57 = v68;
					break 'b4;
				}
			}
		} else {
			v55 = i59f3d71eb4298603(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v33, v37, a2, v42, a4, v47);
			v57 = v55;
			break 'b4;
		}
	}
	return v57;
}

/// `wave_seed_seed_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3806efb97e775b8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	v3 = k;
	v10 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v10);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v13);
	v16 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v16);
	v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v19);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v23 = i7270e103039ec035(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, v11, v14, v17, v20, v22);
	return v23;
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3acc5dffcde70ad(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = (cx.fp as u64 + 7424);
			{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 32); }
			v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v24 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, splat(v23 as u32));
			v25 = (cx.fp as u64 + 7440);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v30 = lda_u32(add64(add64(v24, splat64(((v26 as u64)) as u64)), splat64(24u64 as u64)), v1);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i91d7ada4b81e5101(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3c75215204eee4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v150: u32;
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
								v150 = ia3806efb97e775b8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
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

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia40d695ef8e57a18(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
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
			v30 = i0b22a6ab8b08746c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `same_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4246deb846629c4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(splat64(a1 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i675b1baf383be816(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a3, v36);
					v38 = i675b1baf383be816(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia42ec79e2ec83f43(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25600, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32768, 64);
				cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28928, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
					break 'b12;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
			cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla(cx.fp as u64 + 25680, 104);
				v105 = ld_u32(((cx.fp as u64 + 25680)) as *const u8, iota(0), 104);
				v106 = fla(cx.fp as u64 + 25688, 104);
				v107 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
				v109 = cgt_r(v107, splat(1u32 as u32));
				v110 = and_r(v101, v109);
				v111 = bic_r(v101, v109);
				v112 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
				v115 = bsl_r(v101, mul_r(v105, bsl_r(v111, splat(1u32 as u32), v112)), splat(0u32 as u32));
				v30 = v115;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i482269f16a09143f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4685d04ded7ce06(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i4791899804c61859(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia46af7f5ed467543(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	v2 = k;
	v17 = (l64(a0)[first(&v2)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a1)[first(&v2)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v2)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(228u64 as u64));
		v34 = lda_u32(v33, v2);
		v35 = add_r(v34, splat(1u32 as u32));
		v36 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v37 = lda_u32(v33, v2);
		v38 = add_r(v37, splat(1u32 as u32));
		v39 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v40 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v2, a0, a2, v36);
		v41 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v2, a0, a2, v36);
		v45 = lda_u32(add64(a0, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = bic_r(v2, v48);
		v50 = any(&v49);
		if v50 {
			v54 = add64(a2, splat64(220u64 as u64));
			v55 = lda_u32(v54, v49);
			(v58, v59, v60) = (v49, splat(0u32 as u32), v55);
			'l5: loop {
				'b10: {
					v61 = any(&v58);
					if v61 {
						v81 = clt_r(v59, v60);
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							v87 = R(core::array::from_fn(|r| vshlq_u32(add_r(v59, v60).0[r], vdupq_n_s32(-1))));
							v88 = lda_u64(a1, v82);
							v89 = lda_u32(v54, v82);
							v96 = lda_u32(add64(v88, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v36, v89), v87))), R([vdupq_n_u32(0); 1]))), v82);
							v97 = lda_u64(a1, v82);
							v99 = lda_u32(add64(a1, splat64(20u64 as u64)), v82);
							v104 = lda_u64(add64(v97, cat_w(add_r(v99, mul_r(splat(8u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v82);
							v105 = lo::<1, 2>(v104);
							v106 = lda_u32(v33, v82);
							v110 = clt_r(and_r(v105, sub_r(v106, splat(1u32 as u32))), v39);
							v111 = and_r(v82, v110);
							v112 = bic_r(v82, v110);
							v114 = bsl_r(v111, add_r(v87, splat(1u32 as u32)), v59);
							v115 = bsl_r(v112, v87, v60);
							v116 = bic_r(v82, v48);
							(v58, v59, v60) = (v116, v114, v115);
							continue 'l5;
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				v63 = add_r(v40, splat(32u32 as u32));
				v66 = cat_w(and_r(v63, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v69 = lda_u32(add64(a0, cat_w(v63, R([vdupq_n_u32(0); 1]))), v49);
				v73 = lo::<1, 2>(add64(v66, mul64(sx64(v69), splat64((4i64 as i64) as u64))));
				sta_u32(add64(a0, cat_w(add_r(v73, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v49, v59);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5e67759a68b4b3df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3, a4);
		return ;
	}
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia474086ddcad27ba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4b690ff85069dbb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v150 = i0738ced982e5567e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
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

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia518a0285d4b0323(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v39: u32;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v182: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v202: R<1>;
	let mut v206: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (l64(a3)[first(&v9)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v9, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 52224);
		{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v9, v67);
		v69 = bic_r(v9, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words1(v65)[first(&v69)] as u32);
				v75 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(16u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				'b13: {
					v133 = fla(cx.fp as u64 + 28160, 4);
					{ let i = words1(iota(0)); stj_u32(v130, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v135 = fla(cx.fp as u64 + 19968, 248);
					v136 = fla(cx.fp as u64 + 27904, 4);
					v137 = (l64(v82)[first(&v130)] as u64);
					v138 = (l64(v88)[first(&v130)] as u64);
					v139 = i8b6527ecc83c3366(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, splat64(v59 as u64), v137, v138, v101, v135, v136);
					v141 = lda_u32(add64(v82, splat64(8u64 as u64)), v130);
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v59, v141);
					v143 = fla(cx.fp as u64 + 35328, 176);
					cpy(at((cx.fp as u64 + 35328), iota(0), 176), [(v59 as u64); 16], &v130, 176);
					v145 = lda_u64(v88, v130);
					v147 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v130, v143, (lo::<1, 2>(v145)));
					v149 = lda_u32(add64(v82, splat64(56u64 as u64)), v130);
					v150 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v59, v149);
					v152 = lda_u64(add64(v147, splat64(328u64 as u64)), v130);
					v153 = lo::<1, 2>(v152);
					v154 = fla(cx.fp as u64 + 29696, 152);
					zro(at((cx.fp as u64 + 29696), iota(0), 152), &v130, 152);
					zro(at((cx.fp as u64 + 29696), iota(0), 152), &v130, 36);
					{ let i = words1(iota(0)); stj_u32(v130, splat(0u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v158 = fla(cx.fp as u64 + 29732, 152);
					zro(at((cx.fp as u64 + 29732), iota(0), 152), &v130, 36);
					{ let i = words1(iota(0)); stj_u32(v130, splat(0u32 as u32), |j| (((cx.fp as u64 + 29732)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v161 = fla(cx.fp as u64 + 29768, 152);
					zro(at((cx.fp as u64 + 29768), iota(0), 152), &v130, 72);
					{ let i = words1(iota(0)); stj_u64(v130, splat64(0u64 as u64), |j| (((cx.fp as u64 + 29768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v164 = fla(cx.fp as u64 + 29840, 152);
					{ let i = words1(iota(0)); stj_u8(v130, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 29840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					v166 = fla(cx.fp as u64 + 29844, 152);
					v168 = lda_u64(add64(v88, splat64(8u64 as u64)), v130);
					{ let i = words1(iota(0)); stj_u32(v130, (lo::<1, 2>(v168)), |j| (((cx.fp as u64 + 29844)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
					if v131 {
						(v173, v174) = (0u32, splat(v39 as u32));
						'l12: loop {
							v175 = add64(v154, splat64(36u64 as u64));
							v176 = (v173 as u64);
							v177 = v176.wrapping_mul(4u64);
							v178 = add64(v175, splat64(v177 as u64));
							v182 = bsl_r(v130, add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v153, splat(1u32 as u32)))), v174);
							v189 = lda_u32(add64(v142, cat_w(add_r(v182, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v101), splat(v173 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
							{ let i = words1(iota(0)); stj_u32(v130, v189, |j| (((cx.fp as u64 + 29696).wrapping_add(36u64).wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v191 = add64(v154, splat64(72u64 as u64));
							v192 = v176.wrapping_mul(8u64);
							v193 = add64(v191, splat64(v192 as u64));
							v198 = lda_u32(add64(v82, splat64((((4u32.wrapping_add(v173) as u64)).wrapping_mul(4u64)) as u64)), v130);
							v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v59, v198);
							{ let i = words1(iota(0)); stj_u64(v130, v199, |j| (((cx.fp as u64 + 29696).wrapping_add(72u64).wrapping_add((v192 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							if v131 {
								v206 = v173.wrapping_add(1u32);
								if v131 {
									if ((v206 < 9u32)) {
										(v173, v174) = (v206, v182);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v202 = i18e4a69b8ffb368a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v130, v135, v154, v139, v133);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ic08a4dbb5a60fc71(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59ff324ed219979(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v150 = ib51cc2a72fe138f7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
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

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5d06483bc4379af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: i32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v37: u64;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v27: R<1>;
	let mut v63: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = 0i32;
	(v17, v18, v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v14 as u32), splat(v14 as u32), v8);
	'l1: loop {
		'b6: {
			v23 = any(&v17);
			if v23 {
				v31 = clt_r(v18, a3);
				v32 = and_r(v17, v31);
				v33 = any(&v32);
				if v33 {
					v37 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v43 = bsl_r(v32, and_r((lo::<1, 2>(shrv64(splat64(v37 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v18), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v19);
					v44 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a1, a2, v43);
					v45 = (words1(v18)[first(&v32)] as u32);
					v46 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, splat64(a0 as u64), v45);
					v48 = ne64(v44, v46);
					v49 = and_r(v32, v48);
					v51 = lt64s(v44, v46);
					v52 = and_r(v49, v51);
					v53 = bic_r(v49, v51);
					v55 = bsl_r(v53, splat((1i64 as i32) as u32), bsl_r(v52, splat((-1i64 as i32) as u32), v20));
					v56 = bsl_r(v49, v55, v21);
					v57 = orr_r(v22, v49);
					v58 = bic_r(v32, v57);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20, v21, v22) = (v58, v63, v43, v55, v56, v57);
						continue 'l1;
					} else {
						(v25, v26) = (v57, v56);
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

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5e6d6289cf72f2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	v5 = k;
	v46 = (l64(a3)[first(&v5)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v5, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37888);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v5, v60);
		v62 = bic_r(v5, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v81 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v83 = bsl_w(v62, add64(splat64(a4 as u64), v81), splat64(a4 as u64));
				v85 = bsl_w(v62, add64(splat64(a5 as u64), v81), splat64(a5 as u64));
				v88 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v89 = lda_u32(a3, v62);
				v94 = lda_u32(add64(v83, mul64(cat_w(add_r(splat(0u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v95 = cge_r(v88, v94);
				v96 = v95;
				v97 = bic_r(v62, v96);
				v98 = any(&v97);
				if v98 {
					v102 = lda_u32(add64(v85, splat64(360u64 as u64)), v97);
					v103 = cne_r(v102, splat(0u32 as u32));
					v104 = v103;
					v105 = bic_r(v97, v104);
					v107 = lda_u32(add64(v85, splat64(364u64 as u64)), v105);
					v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
					v113 = v110;
					break 'b7;
				} else {
					v113 = v95;
					break 'b7;
				}
			}
			v114 = v113;
			v115 = and_r(v62, v114);
			v116 = orr_r(v61, v115);
			v117 = bic_r(v62, v116);
			v118 = any(&v117);
			if v118 {
				v121 = lda_u32(add64(v75, splat64(4u64 as u64)), v117);
				v122 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v117, v52, v121);
				v123 = mul_r(splat(8u32 as u32), v88);
				v129 = lda_u32(add64(v122, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v123, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v117);
				v131 = ceq_r(v129, splat(1u32 as u32));
				v132 = and_r(v117, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add64(v122, splat64(372u64 as u64));
					v142 = lda_u32(add64(v122, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v123, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v132);
					{ let a = l64(v136); let xs = words1(sub_r(splat(4294967295u32 as u32), v142)); let ys = [0; 16]; let b = bits(&v132); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
		i492d019e9bcc7ae2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6208c586bd24646(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v38: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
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
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	v7 = k;
	v38 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v159 = mul_r(v90, v158);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v163 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v142, 176);
									v166 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v142, v159), 4);
									v167 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v142, v163, v166);
									v169 = lda_u32(add64(v167, splat64(320u64 as u64)), v142);
									v170 = bsl_r(v142, v169, v92);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v92;
									break 'b23;
								}
							}
							v174 = bsl_r(v155, splat(0u32 as u32), v173);
							v175 = (l64(v111)[first(&v101)] as u64);
							v176 = (words1(v174)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v175, a3, v176);
							v178 = bic_r(v101, v59);
							v179 = any(&v178);
							if v179 {
								v182 = bsl_r(v178, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v178, v182, v140, v174);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ied1bd9295630d49a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6406e5665d88e06(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v51: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: R<2>;
	let mut v187: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u64;
	let mut v203: bool;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v260: R<1>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: u32;
	let mut v279: u64;
	v11 = k;
	v51 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 43520);
	{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v11, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v11, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v11, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v11, v109);
		v111 = bic_r(v11, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v111, v64, v127);
			v130 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v134 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v130 as u32), v92), splat(3u32 as u32))));
			v137 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v134), 1);
			v138 = (((v81 as u64)) as *const u32).read_unaligned();
			v141 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v137.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v142 = and_r(v111, v141);
			v143 = orr_r(v110, v142);
			v144 = bic_r(v111, v143);
			v145 = any(&v144);
			if v145 {
				v148 = v78.wrapping_add(20u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v144, v64, v149);
				v151 = i073fc0a6411cee88(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v144, splat64(v125 as u64), splat64(v150 as u64), splat64(v128 as u64), v92, v138, 1u32);
				v153 = ceq_r(v151, splat(4294967295u32 as u32));
				v154 = and_r(v144, v153);
				v155 = orr_r(v143, v154);
				v156 = bic_r(v144, v155);
				v157 = any(&v156);
				if v157 {
					'b17: {
						v160 = fla(cx.fp as u64 + 21248, 48);
						v161 = v78.wrapping_add(24u64);
						v162 = (((v161 as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v162);
						v165 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v165);
						v168 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v170 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v171 = fla(cx.fp as u64 + 22784, 48);
						v173 = splat(if ((v163 == v163)) { u32::MAX } else { 0 });
						v174 = bic_r(v156, v173);
						v176 = splat(if ((v166 == v166)) { u32::MAX } else { 0 });
						v177 = bic_r(v156, v176);
						v178 = orr_r(v174, v177);
						v179 = any(&v178);
						if v179 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v78, splat64(v163 as u64), splat64(v166 as u64), 8u32, v168, v170);
							v183 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v156, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v78, v163, v166, 8u32, v168, v170);
							v187 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v187 as u64); 16], &v156, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v156, 48);
						v191 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, splat64(v125 as u64), splat64(v128 as u64), v92, v138);
						v192 = v191;
						v193 = and_r(v156, v192);
						v194 = bic_r(v156, v192);
						v195 = any(&v193);
						if v195 {
							v198 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v193, v64, v198);
							v202 = v199;
							break 'b20;
						} else {
							v202 = v51;
							break 'b20;
						}
					}
					'b23: {
						v203 = any(&v194);
						if v203 {
							v206 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v194, v64, v206);
							v208 = bsl_w(v194, splat64(v207 as u64), splat64(v202 as u64));
							v211 = v208;
							break 'b23;
						} else {
							v211 = splat64(v202 as u64);
							break 'b23;
						}
					}
					v212 = and_r(v137, splat(268435455u32 as u32));
					v213 = v78.wrapping_add(8u64);
					v214 = (((v213 as u64)) as *const u32).read_unaligned();
					v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v214);
					v216 = v78.wrapping_add(12u64);
					v217 = (((v216 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v217);
					v219 = (((v148 as u64)) as *const u32).read_unaligned();
					v220 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v219);
					v221 = (((v161 as u64)) as *const u32).read_unaligned();
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v221);
					v223 = ib62cb3a2c986248f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, splat64(v64 as u64), splat64(v125 as u64), splat64(v215 as u64), splat64(v218 as u64), splat64(v220 as u64), splat64(v222 as u64), v160, splat64(v128 as u64), v92, v151, 1u32);
					v224 = (((v213 as u64)) as *const u32).read_unaligned();
					v225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v224);
					v226 = (((v216 as u64)) as *const u32).read_unaligned();
					v227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v226);
					v228 = (((v148 as u64)) as *const u32).read_unaligned();
					v229 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v228);
					v230 = (((v161 as u64)) as *const u32).read_unaligned();
					v231 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, v64, v230);
					v232 = ib62fb91702f8a1b4(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v156, splat64(v64 as u64), splat64(v125 as u64), splat64(v225 as u64), splat64(v227 as u64), splat64(v229 as u64), splat64(v231 as u64), v160, splat64(v128 as u64), v92, v151, 1u32, v211, v212);
					v233 = add_r(v212, v232);
					(v235, v236) = (v156, v233);
					'l24: loop {
						'b29: {
							v237 = any(&v235);
							if v237 {
								v249 = clt_r(v236, add_r(v212, v223));
								v250 = and_r(v235, v249);
								v251 = any(&v250);
								if v251 {
									i0011a02b495842f2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v250, v211, v236);
									v255 = bic_r(v250, v155);
									v256 = any(&v255);
									if v256 {
										v260 = bsl_r(v255, add_r(v236, splat(1u32 as u32)), v236);
										(v235, v236) = (v255, v260);
										continue 'l24;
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
						'b34: {
							v240 = and_r(splat(if true { u32::MAX } else { 0 }), ceq_r(v191, R([vdupq_n_u32(0); 1])));
							v242 = and_r(v240, cne_r(v232, splat(0u32 as u32)));
							v243 = v242;
							v244 = and_r(v156, v243);
							v245 = any(&v244);
							if v245 {
								v263 = (((v161 as u64)) as *const u32).read_unaligned();
								v264 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v244, v64, v263);
								i522c2d4bd58ebaa1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v244, splat64(v264 as u64), 328u32, v232);
								break 'b34;
							} else {
								break 'b34;
							}
						}
						'b37: {
							if v245 {
								v269 = ib1f8866f22af3ae0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v244, splat64(v125 as u64), v151);
								v270 = bsl_r(v244, v269, v242);
								v273 = v270;
								break 'b37;
							} else {
								v273 = v242;
								break 'b37;
							}
						}
						v274 = v273;
						v275 = and_r(v156, v274);
						v276 = any(&v275);
						if v276 {
							v278 = (((v161 as u64)) as *const u32).read_unaligned();
							v279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v275, v64, v278);
							i522c2d4bd58ebaa1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v275, splat64(v279 as u64), 376u32, v232);
							return ;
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
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia662f2caeddb5c7a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(32u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(28u64 as u64)), v31);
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
			v34 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia67d85df26110645(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i6925c4e3e2879faa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

