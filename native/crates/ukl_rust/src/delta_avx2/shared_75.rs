//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4b5dd195ba3509f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v324: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v352: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v412: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: i64;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: u32;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v489: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = (l64(a0)[first(&v1)] as u64);
		v48 = eq64(a0, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = (l64(a1)[first(&v1)] as u64);
		v52 = eq64(a1, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a3)[first(&v1)] as u64);
		v57 = eq64(a3, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = ifeeef3cd204cee70(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
				v63 = v62;
				v64 = and_r(v1, v63);
				v65 = any(&v64);
				if v65 {
					v71 = ib1e39d516861d558(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v64, a0, a1, a2, a3);
					(v74, v75) = (v64, v71);
					break 'b6;
				} else {
					(v74, v75) = (v6, splat(v7 as u32));
					break 'b6;
				}
			}
			v76 = bic_r(v1, v74);
			v77 = any(&v76);
			if v77 {
				'b11: {
					v79 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, a0, a2);
					v82 = cne_r(and_r(v79, splat(65535u32 as u32)), splat(21u32 as u32));
					v83 = and_r(v76, v82);
					v84 = any(&v83);
					if v84 {
						sta_u32(a3, v83, a2);
						v88 = bsl_r(v83, splat(4u32 as u32), v75);
						v89 = orr_r(v74, v83);
						(v92, v93) = (v89, v88);
						break 'b11;
					} else {
						(v92, v93) = (v74, v75);
						break 'b11;
					}
				}
				v94 = bic_r(v76, v92);
				v95 = any(&v94);
				if v95 {
					v97 = add64(a0, splat64(8u64 as u64));
					v98 = lda_u64(v97, v94);
					v99 = add64(a0, splat64(32u64 as u64));
					v100 = lda_u64(v97, v94);
					v101 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v94, v98, v99, v100, a2);
					(v104, v105, v106, v107, v108, v109) = (v94, v101, splat(v7 as u32), splat(0u32 as u32), splat(v7 as u32), splat(4294967295u32 as u32));
					'l14: loop {
						'b19: {
							v110 = any(&v104);
							if v110 {
								v120 = cne_r(v105, splat(4294967295u32 as u32));
								v121 = and_r(v104, v120);
								v122 = any(&v121);
								if v122 {
									v125 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v121, a0, v105);
									v129 = bsl_r(v121, R(core::array::from_fn(|r| vshlq_u32(and_r(v125, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v106);
									v131 = ceq_r(v129, splat(26u32 as u32));
									v132 = and_r(v121, v131);
									v134 = ceq_r(v107, splat(0u32 as u32));
									v135 = and_r(v132, v134);
									v136 = bic_r(v132, v134);
									v138 = bsl_r(v136, v109, bsl_r(v135, v105, v108));
									v139 = bsl_r(v132, v138, v109);
									v141 = bsl_r(v132, add_r(v107, splat(1u32 as u32)), v107);
									v142 = bic_r(v121, v92);
									v143 = any(&v142);
									if v143 {
										v146 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v142, a0, a2, v105);
										v147 = bsl_r(v142, v146, v105);
										(v104, v105, v106, v107, v108, v109) = (v142, v147, v129, v141, v138, v139);
										continue 'l14;
									} else {
										(v112, v113) = (v141, v139);
										break 'b19;
									}
								} else {
									(v112, v113) = (v107, v109);
									break 'b19;
								}
							} else {
								(v112, v113) = (v107, v109);
								break 'b19;
							}
						}
						'b24: {
							v115 = cne_r(v112, splat(1u32 as u32));
							v116 = and_r(v94, v115);
							v117 = any(&v116);
							if v117 {
								sta_u32(a3, v116, a2);
								v151 = bsl_r(v116, splat(5u32 as u32), v93);
								v152 = orr_r(v92, v116);
								(v155, v156) = (v152, v151);
								break 'b24;
							} else {
								(v155, v156) = (v92, v93);
								break 'b24;
							}
						}
						v157 = bic_r(v94, v155);
						v158 = any(&v157);
						if v158 {
							'b29: {
								v160 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v157, a0, v113, 29u32);
								v162 = cne_r(v160, splat(4294967295u32 as u32));
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									sta_u32(a3, v163, v113);
									v168 = bsl_r(v163, splat(6u32 as u32), v156);
									v169 = orr_r(v155, v163);
									(v172, v173) = (v169, v168);
									break 'b29;
								} else {
									(v172, v173) = (v155, v156);
									break 'b29;
								}
							}
							v174 = bic_r(v157, v172);
							v175 = any(&v174);
							if v175 {
								'b34: {
									v177 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v174, a0, a2, 28u32);
									v179 = cne_r(v177, splat(4294967295u32 as u32));
									v180 = and_r(v174, v179);
									v181 = any(&v180);
									if v181 {
										sta_u32(a3, v180, a2);
										v185 = bsl_r(v180, splat(7u32 as u32), v173);
										v186 = orr_r(v172, v180);
										(v189, v190) = (v186, v185);
										break 'b34;
									} else {
										(v189, v190) = (v172, v173);
										break 'b34;
									}
								}
								v191 = bic_r(v174, v189);
								v192 = any(&v191);
								if v192 {
									v194 = fla(cx.fp as u64 + 1792, 8);
									v195 = ie537adcb54630034(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, v113, v194, a3);
									v197 = cne_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v191, v197);
									v199 = bsl_r(v198, v195, v190);
									v200 = orr_r(v189, v198);
									v201 = bic_r(v191, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = add64(a0, splat64(168u64 as u64));
											v206 = lda_u64(v205, v201);
											v207 = cat_w(a2, R([vdupq_n_u32(0); 1]));
											v208 = ld64n((cx.fp as u64 + 1792) as u64);
											i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v201, a1, 0u32, v206, v207, v208, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
											v210 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v201, a0, v113, 30u32);
											v212 = cne_r(v210, splat(4294967295u32 as u32));
											v213 = and_r(v201, v212);
											v214 = any(&v213);
											if v214 {
												v217 = i953773f9f1c7a0f4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v213, a0, a1, a2, splat((-1i64 as i32) as u32), v210, a3);
												v219 = cne_r(v217, splat(4294967295u32 as u32));
												v220 = and_r(v213, v219);
												v221 = bsl_r(v220, v217, v199);
												v222 = orr_r(v200, v220);
												(v225, v226) = (v222, v221);
												break 'b41;
											} else {
												(v225, v226) = (v200, v199);
												break 'b41;
											}
										}
										v227 = bic_r(v201, v225);
										v228 = any(&v227);
										if v228 {
											v230 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v227, a0, a2, 27u32);
											v232 = ceq_r(v230, splat(4294967295u32 as u32));
											v233 = and_r(v227, v232);
											v234 = bsl_r(v233, splat(4294967295u32 as u32), v226);
											v235 = orr_r(v225, v233);
											v236 = bic_r(v227, v235);
											v237 = any(&v236);
											if v237 {
												'b48: {
													v240 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v236, a0, v230);
													v243 = cne_r(and_r(v240, splat(65535u32 as u32)), splat(23u32 as u32));
													v244 = and_r(v236, v243);
													v245 = any(&v244);
													if v245 {
														sta_u32(a3, v244, v230);
														v249 = bsl_r(v244, splat(8u32 as u32), v234);
														v250 = orr_r(v235, v244);
														(v253, v254) = (v250, v249);
														break 'b48;
													} else {
														(v253, v254) = (v235, v234);
														break 'b48;
													}
												}
												v255 = bic_r(v236, v253);
												v256 = any(&v255);
												if v256 {
													v258 = lda_u64(v97, v255);
													v259 = lda_u64(v97, v255);
													v260 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v255, v258, v99, v259, v230);
													(v263, v264, v265, v266, v267, v268, v269, v270) = (v255, v260, v253, splat(v7 as u32), splat((0i64 as i32) as u32), v254, splat(v7 as u32), splat(v7 as u32));
													'l51: loop {
														'b56: {
															v271 = any(&v263);
															if v271 {
																v279 = cne_r(v264, splat(4294967295u32 as u32));
																v280 = and_r(v263, v279);
																v281 = any(&v280);
																if v281 {
																	'b61: {
																		v284 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v280, a0, v264);
																		v286 = ceq_r(v284, R([vdupq_n_u32(0); 1]));
																		v287 = and_r(v280, v286);
																		v288 = bic_r(v280, v287);
																		v289 = bic_r(v288, v265);
																		v290 = any(&v289);
																		if v290 {
																			'b62: {
																				v293 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v289, a0, v264);
																				v295 = bsl_r(v289, and_r(v293, splat(65535u32 as u32)), v266);
																				v297 = ceq_r(v295, splat(25u32 as u32));
																				v298 = and_r(v289, v297);
																				v299 = bic_r(v289, v297);
																				v300 = any(&v298);
																				if v300 {
																					v313 = lda_u64(add64(a0, splat64(176u64 as u64)), v298);
																					v314 = if9d9cf35161434ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v298, a0, a1, a2, v267, v313, v264, a3);
																					v316 = cne_r(v314, splat(4294967295u32 as u32));
																					v317 = and_r(v298, v316);
																					v318 = bsl_r(v317, v314, v268);
																					v319 = orr_r(v265, v317);
																					(v322, v323) = (v318, v319);
																					break 'b62;
																				} else {
																					(v322, v323) = (v268, v265);
																					break 'b62;
																				}
																			}
																			'b69: {
																				v324 = any(&v299);
																				if v324 {
																					'b72: {
																						v327 = ceq_r(v295, splat(26u32 as u32));
																						v328 = and_r(v299, v327);
																						v329 = bic_r(v299, v327);
																						v330 = any(&v328);
																						if v330 {
																							'b73: {
																								v342 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v328, a0, v264, 33u32);
																								v344 = ceq_r(v342, splat(4294967295u32 as u32));
																								v345 = and_r(v328, v344);
																								v346 = any(&v345);
																								if v346 {
																									sta_u32(a3, v345, v264);
																									v355 = bsl_r(v345, splat(9u32 as u32), v322);
																									v356 = orr_r(v323, v345);
																									(v359, v360) = (v356, v355);
																									break 'b73;
																								} else {
																									(v359, v360) = (v323, v322);
																									break 'b73;
																								}
																							}
																							v361 = bic_r(v328, v287);
																							v362 = bic_r(v361, v359);
																							v363 = any(&v362);
																							if v363 {
																								'b85: {
																									v365 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v362, a0, v342);
																									v367 = bsl_r(v362, and_r(v365, splat(65535u32 as u32)), v269);
																									v369 = cne_r(v367, splat(25u32 as u32));
																									v370 = and_r(v362, v369);
																									v371 = any(&v370);
																									if v371 {
																										sta_u32(a3, v370, v342);
																										v375 = bsl_r(v370, splat(10u32 as u32), v360);
																										v376 = orr_r(v359, v370);
																										(v379, v380) = (v376, v375);
																										break 'b85;
																									} else {
																										(v379, v380) = (v359, v360);
																										break 'b85;
																									}
																								}
																								v381 = bic_r(v362, v287);
																								v382 = bic_r(v381, v379);
																								v383 = any(&v382);
																								if v383 {
																									v386 = lda_u64(add64(a0, splat64(184u64 as u64)), v382);
																									v387 = if9d9cf35161434ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v382, a0, a1, a2, v267, v386, v342, a3);
																									v389 = cne_r(v387, splat(4294967295u32 as u32));
																									v390 = and_r(v382, v389);
																									v391 = bsl_r(v390, v387, v380);
																									v392 = orr_r(v379, v390);
																									(v349, v350, v351) = (v391, v392, v367);
																									break 'b72;
																								} else {
																									(v349, v350, v351) = (v380, v379, v367);
																									break 'b72;
																								}
																							} else {
																								(v349, v350, v351) = (v360, v359, v269);
																								break 'b72;
																							}
																						} else {
																							(v349, v350, v351) = (v322, v323, v269);
																							break 'b72;
																						}
																					}
																					v352 = any(&v329);
																					if v352 {
																						'b84: {
																							v396 = ceq_r(v295, splat(27u32 as u32));
																							v397 = and_r(v329, v396);
																							v398 = bic_r(v329, v396);
																							v399 = any(&v397);
																							if v399 {
																								'b86: {
																									v402 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v397, a0, v264, 35u32);
																									v404 = ceq_r(v402, splat(4294967295u32 as u32));
																									v405 = and_r(v397, v404);
																									v406 = any(&v405);
																									if v406 {
																										sta_u32(a3, v405, v264);
																										v415 = bsl_r(v405, splat(11u32 as u32), v349);
																										v416 = orr_r(v350, v405);
																										(v419, v420) = (v416, v415);
																										break 'b86;
																									} else {
																										(v419, v420) = (v350, v349);
																										break 'b86;
																									}
																								}
																								v421 = bic_r(v397, v287);
																								v422 = bic_r(v421, v419);
																								v423 = any(&v422);
																								if v423 {
																									v425 = lda_u64(v205, v422);
																									v426 = sx64(v267);
																									v427 = ((-1i64 as i32) as i64);
																									v429 = lda_u64(add64(a0, splat64(192u64 as u64)), v422);
																									v430 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v422, a0, v402);
																									i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v422, a1, 1u32, v425, v207, v426, splat64(v427 as u64), v429, v430);
																									(v434, v435, v436, v437, v438) = (v422, splat(0u32 as u32), v270, v420, v419);
																									'l93: loop {
																										v439 = any(&v434);
																										if v439 {
																											v442 = clt_r(v435, splat(2u32 as u32));
																											v443 = and_r(v434, v442);
																											v444 = any(&v443);
																											if v444 {
																												'b100: {
																													v448 = ceq_r(v435, splat(0u32 as u32));
																													v449 = and_r(v443, v448);
																													v450 = bic_r(v443, v448);
																													v452 = bsl_r(v450, splat(36u32 as u32), bsl_r(v449, splat(34u32 as u32), v436));
																													v453 = (words1(v452)[first(&v443)] as u32);
																													v454 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v443, a0, v264, v453);
																													v456 = ceq_r(v454, splat(4294967295u32 as u32));
																													v457 = and_r(v443, v456);
																													v458 = any(&v457);
																													if v458 {
																														sta_u32(a3, v457, v264);
																														v462 = bsl_r(v457, splat(12u32 as u32), v437);
																														v463 = orr_r(v438, v457);
																														(v466, v467) = (v463, v462);
																														break 'b100;
																													} else {
																														(v466, v467) = (v438, v437);
																														break 'b100;
																													}
																												}
																												'b103: {
																													v468 = bic_r(v443, v466);
																													v469 = any(&v468);
																													if v469 {
																														v471 = lda_u64(v205, v468);
																														v472 = cat_w(v435, R([vdupq_n_u32(0); 1]));
																														i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v468, a1, 2u32, v471, v207, v426, splat64(v427 as u64), v472, cat_w(v454, R([vdupq_n_u32(0); 1])));
																														v475 = i1356f5654020b509(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v468, a0, a1, v454, a3);
																														v477 = cne_r(v475, splat(4294967295u32 as u32));
																														v478 = and_r(v468, v477);
																														v479 = bsl_r(v478, v475, v467);
																														v480 = orr_r(v466, v478);
																														(v483, v484) = (v480, v479);
																														break 'b103;
																													} else {
																														(v483, v484) = (v466, v467);
																														break 'b103;
																													}
																												}
																												v485 = bic_r(v443, v483);
																												v486 = any(&v485);
																												if v486 {
																													v489 = bsl_r(v485, add_r(v435, splat(1u32 as u32)), v435);
																													(v434, v435, v436, v437, v438) = (v485, v489, v452, v484, v483);
																													continue 'l93;
																												} else {
																													(v409, v410, v411) = (v484, v483, v452);
																													break 'b84;
																												}
																											} else {
																												(v409, v410, v411) = (v437, v438, v436);
																												break 'b84;
																											}
																										} else {
																											(v409, v410, v411) = (v437, v438, v436);
																											break 'b84;
																										}
																									}
																								} else {
																									(v409, v410, v411) = (v420, v419, v270);
																									break 'b84;
																								}
																							} else {
																								(v409, v410, v411) = (v349, v350, v270);
																								break 'b84;
																							}
																						}
																						v412 = any(&v398);
																						if v412 {
																							sta_u32(a3, v398, v264);
																							v493 = bsl_r(v398, splat(13u32 as u32), v409);
																							v494 = orr_r(v410, v398);
																							(v333, v334, v335, v336) = (v494, v493, v351, v411);
																							break 'b69;
																						} else {
																							(v333, v334, v335, v336) = (v410, v409, v351, v411);
																							break 'b69;
																						}
																					} else {
																						(v333, v334, v335, v336) = (v350, v349, v351, v270);
																						break 'b69;
																					}
																				} else {
																					(v333, v334, v335, v336) = (v323, v322, v269, v270);
																					break 'b69;
																				}
																			}
																			v337 = bic_r(v289, v287);
																			v338 = bic_r(v337, v333);
																			v340 = bsl_r(v338, add_r(v267, splat((1i64 as i32) as u32)), v267);
																			(v303, v304, v305, v306, v307, v308) = (v333, v295, v340, v334, v335, v336);
																			break 'b61;
																		} else {
																			(v303, v304, v305, v306, v307, v308) = (v265, v266, v267, v268, v269, v270);
																			break 'b61;
																		}
																	}
																	v309 = bic_r(v280, v303);
																	v310 = any(&v309);
																	if v310 {
																		v497 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v309, a0, v230, v264);
																		v498 = bsl_r(v309, v497, v264);
																		(v263, v264, v265, v266, v267, v268, v269, v270) = (v309, v498, v303, v304, v305, v306, v307, v308);
																		continue 'l51;
																	} else {
																		(v273, v274) = (v303, v306);
																		break 'b56;
																	}
																} else {
																	(v273, v274) = (v265, v268);
																	break 'b56;
																}
															} else {
																(v273, v274) = (v265, v268);
																break 'b56;
															}
														}
														v275 = bic_r(v255, v273);
														v276 = bsl_r(v275, splat(4294967295u32 as u32), v274);
														v69 = v276;
														break 'b5;
													}
												} else {
													v69 = v254;
													break 'b5;
												}
											} else {
												v69 = v234;
												break 'b5;
											}
										} else {
											v69 = v226;
											break 'b5;
										}
									} else {
										v69 = v199;
										break 'b5;
									}
								} else {
									v69 = v190;
									break 'b5;
								}
							} else {
								v69 = v173;
								break 'b5;
							}
						} else {
							v69 = v156;
							break 'b5;
						}
					}
				} else {
					v69 = v93;
					break 'b5;
				}
			} else {
				v69 = v75;
				break 'b5;
			}
		} else {
			v67 = ic92c19f6a6d51983(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v69 = v67;
			break 'b5;
		}
	}
	return v69;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4fc18a54fce14a5(cx: Cx) {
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
	i91622e151bd4af18(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia53520c27e7a9891(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: R<2>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v7 = 0u32;
		v9 = R([vdupq_n_u32(0); 1]);
		v20 = (((a0.wrapping_add(188u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		(((a3 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v28 = i0a9a59f920572a7a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v1, a0, v20, a1, a2);
		v30 = cne_r(v28, splat(4294967295u32 as u32));
		v31 = and_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v31, a0, v20, v28, 2u32);
			(((a3 as u64)) as *mut i64).write_unaligned((l64(v34)[last(&v31)] as i64));
			(v38, v39) = (v31, 1u32);
			break 'b3;
		} else {
			(v38, v39) = (v9, v7);
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v1, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = i0a9a59f920572a7a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v40, a0, v22, a1, a2);
				v44 = bsl_r(v40, v43, v28);
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v40, v46);
				v48 = any(&v47);
				if v48 {
					v53 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v47, a0, v22, v44, 2u32);
					(((a3 as u64)) as *mut i64).write_unaligned((l64(v53)[last(&v47)] as i64));
					v55 = bsl_r(v47, splat(4u32 as u32), splat(v39 as u32));
					v56 = orr_r(v38, v47);
					(v59, v60) = (v56, v55);
					break 'b9;
				} else {
					(v59, v60) = (v38, splat(v39 as u32));
					break 'b9;
				}
			}
			v61 = bic_r(v40, v59);
			v62 = any(&v61);
			if v62 {
				'b14: {
					v64 = i0a9a59f920572a7a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v61, a0, v24, a1, a2);
					v65 = bsl_r(v61, v64, v44);
					v67 = cne_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v61, v67);
					v69 = any(&v68);
					if v69 {
						v72 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v68, a0, v24, v65, 2u32);
						(((a3 as u64)) as *mut i64).write_unaligned((l64(v72)[last(&v68)] as i64));
						v74 = bsl_r(v68, splat(5u32 as u32), v60);
						v75 = orr_r(v59, v68);
						(v78, v79) = (v75, v74);
						break 'b14;
					} else {
						(v78, v79) = (v59, v60);
						break 'b14;
					}
				}
				v80 = bic_r(v61, v78);
				v81 = any(&v80);
				if v81 {
					v83 = i0a9a59f920572a7a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v80, a0, v26, a1, a2);
					v85 = cne_r(v83, splat(4294967295u32 as u32));
					v86 = and_r(v80, v85);
					v87 = bsl_r(v86, splat(6u32 as u32), v79);
					v88 = orr_r(v78, v86);
					v89 = bic_r(v80, v88);
					v90 = bsl_r(v89, splat(0u32 as u32), v87);
					v51 = v90;
					break 'b8;
				} else {
					v51 = v79;
					break 'b8;
				}
			} else {
				v51 = v60;
				break 'b8;
			}
		} else {
			v51 = splat(v39 as u32);
			break 'b8;
		}
	}
	return v51;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia53a539db4d0c20a(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ib451894ddfd5014e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5408a4310757f2f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v48: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 1536, 40);
			v22 = fla(cx.fp as u64 + 8448, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a0), &v1, 24);
			v24 = fla(cx.fp as u64 + 8472, 40);
			v26 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v28 = fla(cx.fp as u64 + 8476, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v30 = fla(cx.fp as u64 + 8480, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v32 = fla(cx.fp as u64 + 8484, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v34 = fla(cx.fp as u64 + 9728, 40);
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v36 = fla(cx.fp as u64 + 2816, 40);
			cpy(at((cx.fp as u64 + 2816), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 1536), iota(0), 40), at((cx.fp as u64 + 2816), iota(0), 40), &v1, 40);
			v39 = fla(cx.fp as u64 + 4096, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a1), &v1, 24);
			v42 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v42, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v48 = fla(cx.fp as u64 + 5376, 40);
			cpy(at((cx.fp as u64 + 5376), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 4096), iota(0), 40), at((cx.fp as u64 + 5376), iota(0), 40), &v1, 40);
			(v56, v57, v58) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				v59 = ia8dceb3d464e1404(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v21);
				v60 = ia8dceb3d464e1404(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v39);
				v62 = cne_r(v59, v60);
				v63 = and_r(v56, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v57);
				v65 = orr_r(v58, v63);
				v66 = bic_r(v56, v65);
				v68 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v59.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v69 = and_r(v66, v68);
				v71 = bsl_r(v69, ceq_r(v59, splat((-1i64 as i32) as u32)), v64);
				v72 = orr_r(v65, v69);
				v73 = bic_r(v56, v72);
				v74 = any(&v73);
				if v74 {
					(v56, v57, v58) = (v73, v71, v72);
					continue 'l3;
				} else {
					v54 = v71;
					break 'b4;
				}
			}
		} else {
			v52 = i7759898b0e80a4f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14);
			v54 = v52;
			break 'b4;
		}
	}
	return v54;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5b383301355f423(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v150 = id654da8e66979252(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5e1d8f8817892be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = idf3982b0a86ffb31(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8078cf3ac2742428(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5ee91aa1de8333c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = ie34ee01af5388633(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = i78b0b9fafbc2ddd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

