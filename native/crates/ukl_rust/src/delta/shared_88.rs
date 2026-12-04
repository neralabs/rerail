//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `pl_fold`, called.
pub(super) unsafe fn if2d3b5705ffdf0c6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v10: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<4>;
	let mut v141: R<4>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v164: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v183: R<4>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<4>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v219: R<4>;
	let mut v323: bool;
	let mut v235: bool;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v237: R<2>;
	let mut v318: R<2>;
	let mut v338: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v353: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v285: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v299: R<2>;
	let mut v302: R<4>;
	let mut v305: R<2>;
	let mut v309: R<4>;
	let mut v313: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v282: R<2>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v383: bool;
	let mut v404: R<4>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v468: R<2>;
	let mut v409: bool;
	let mut v473: R<4>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<4>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v411: R<2>;
	let mut v500: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v524: R<2>;
	let mut v529: R<2>;
	let mut v530: R<4>;
	let mut v531: u32;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<4>;
	let mut v542: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v445: R<2>;
	let mut v446: u32;
	let mut v447: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v546: R<4>;
	let mut v548: R<4>;
	let mut v551: R<4>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v592: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v603: R<4>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v457: R<2>;
	let mut v609: R<2>;
	v10 = k;
	v44 = (l64(a0)[first(&v10)] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v10, v46);
	v48 = (l64(a1)[first(&v10)] as u64);
	v50 = eq64(a1, splat64(v48 as u64));
	v51 = bic_r(v10, v50);
	v52 = orr_r(v47, v51);
	v53 = (l64(a2)[first(&v10)] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v10, v55);
	v57 = orr_r(v52, v56);
	v58 = (l64(a3)[first(&v10)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v10, v60);
	v62 = orr_r(v57, v61);
	v63 = any(&v62);
	if v63 {
		v66 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
		v68 = lda_u32(add64(a1, splat64(488u64 as u64)), v10);
		v73 = lda_u32(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v10);
		v76 = add64(a3, cat_w(add_r(v66, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v76, v10, splat(0u32 as u32));
		v81 = lda_u32(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v85 = lda_u32(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v89 = lda_u32(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v93 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v94 = ceq_r(v85, splat(0u32 as u32));
		v95 = v94;
		v96 = bic_r(v10, v95);
		v102 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v89)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
		v105 = orr_r(v94, cne_r(v102, splat(0u32 as u32)));
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			'b7: {
				v112 = fla(cx.fp as u64 + 9472, 64);
				v113 = fla(cx.fp as u64 + 11520, 64);
				v114 = (l64(a0)[first(&v107)] as u64);
				v116 = eq64(a0, splat64(v114 as u64));
				v117 = bic_r(v107, v116);
				v118 = (l64(a1)[first(&v107)] as u64);
				v120 = eq64(a1, splat64(v118 as u64));
				v121 = bic_r(v107, v120);
				v122 = orr_r(v117, v121);
				v123 = (l64(a2)[first(&v107)] as u64);
				v125 = eq64(a2, splat64(v123 as u64));
				v126 = bic_r(v107, v125);
				v127 = orr_r(v122, v126);
				v128 = (l64(a3)[first(&v107)] as u64);
				v130 = eq64(a3, splat64(v128 as u64));
				v131 = bic_r(v107, v130);
				v132 = orr_r(v127, v131);
				v133 = any(&v132);
				if v133 {
					ia582ef43574a4d28(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v107, a0, a1, a2, a3, a4, v73);
					v137 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v107, 64);
					break 'b7;
				} else {
					i19d074a6ada28055(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v107, v114, v118, v123, v128, a4, v73);
					v141 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v107, 64);
					break 'b7;
				}
			}
			cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v107, 64);
			v145 = add_r(v66, splat(424u32 as u32));
			v149 = lda_u32(add64(a3, cat_w(add_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
			v151 = ne64(cat_w(v149, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
			v155 = lda_u32(add64(a3, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
			v156 = add_r(v73, splat(48u32 as u32));
			(v158, v159, v160, v161) = (v107, splat(0u32 as u32), splat64(0u64 as u64), v156);
			'l8: loop {
				'b13: {
					v162 = any(&v158);
					if v162 {
						v166 = clt_r(v159, v93);
						v167 = clt_r(v159, splat(64u32 as u32));
						v169 = and_r(v166, v167);
						v170 = and_r(v158, v169);
						v171 = any(&v170);
						if v171 {
							'b18: {
								v174 = v167;
								v175 = and_r(v170, v174);
								v176 = bic_r(v170, v174);
								v177 = mul_r(splat(4u32 as u32), v159);
								v181 = lda_u32(add64(a3, cat_w(add_r(v145, v177), R([vdupq_n_u32(0); 2]))), v175);
								v183 = bsl_w(v176, splat64(0u64 as u64), cat_w(v181, R([vdupq_n_u32(0); 2])));
								v188 = lda_u32(add64(a3, cat_w(add_r(add_r(v66, splat(680u32 as u32)), v177), R([vdupq_n_u32(0); 2]))), v170);
								v189 = cat_w(v188, R([vdupq_n_u32(0); 2]));
								v191 = lt64(splat64(0u64 as u64), v183);
								v192 = and_r(v170, v191);
								v193 = any(&v192);
								if v193 {
									v196 = add64(v183, v189);
									v198 = v160;
									v199 = add64(v198, v196);
									v201 = lt64(v199, v198);
									v202 = bic_r(v192, v201);
									v204 = bsl_w(v192, bsl_w(v202, v199, splat64(18446744073709551615u64 as u64)), v160);
									v208 = lda_u32(add64(a1, cat_w(add_r(v161, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v192);
									v210 = sx64(v208);
									v214 = lda_u32(add64(a1, cat_w(add_r(v161, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v192);
									v216 = sx64(v214);
									(v232, v233, v234) = (v192, splat(0u32 as u32), splat(4294967295u32 as u32));
									'l17: loop {
										'b30: {
											v235 = any(&v232);
											if v235 {
												v244 = fla(cx.fp as u64 + 9524, 64);
												v245 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
												v246 = clt_r(v233, v245);
												v249 = and_r(v246, ceq_r(v234, splat(4294967295u32 as u32)));
												v250 = and_r(v232, v249);
												v251 = any(&v250);
												if v251 {
													'b40: {
														v254 = fla(cx.fp as u64 + 9496, 64);
														v255 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 64);
														v256 = fla(cx.fp as u64 + 9504, 64);
														v257 = ld_u64(((cx.fp as u64 + 9504)) as *const u8, iota(0), 64);
														v258 = ia990621782bcb1c7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v250, a0, v255, v257, v233);
														v259 = add64(a0, splat64(180u64 as u64));
														v260 = lda_u32(v259, v250);
														v261 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v250, a0, v260, v258, splat(2u32 as u32));
														v262 = eq64(v261, v210);
														v263 = v262;
														v264 = and_r(v250, v263);
														v265 = any(&v264);
														if v265 {
															v268 = lda_u32(v259, v264);
															v269 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v264, a0, v268, v258, splat(3u32 as u32));
															v271 = bsl_r(v264, eq64(v269, v216), v262);
															v274 = v271;
															break 'b40;
														} else {
															v274 = v262;
															break 'b40;
														}
													}
													v275 = v274;
													v276 = and_r(v250, v275);
													v277 = bsl_r(v276, v233, v234);
													v278 = bic_r(v250, v106);
													v279 = any(&v278);
													if v279 {
														v282 = bsl_r(v278, add_r(v233, splat(1u32 as u32)), v233);
														(v232, v233, v234) = (v278, v282, v277);
														continue 'l17;
													} else {
														v237 = v277;
														break 'b30;
													}
												} else {
													v237 = v234;
													break 'b30;
												}
											} else {
												v237 = v234;
												break 'b30;
											}
										}
										v238 = bic_r(v192, v106);
										v240 = cne_r(v237, splat(4294967295u32 as u32));
										v241 = and_r(v238, v240);
										v242 = any(&v241);
										if v242 {
											v285 = add_r(v66, splat(936u32 as u32));
											v289 = add64(a3, cat_w(add_r(v285, mul_r(splat(8u32 as u32), v237)), R([vdupq_n_u32(0); 2])));
											v290 = add_r(v159, splat(1u32 as u32));
											v292 = clt_r(v290, splat(64u32 as u32));
											v293 = and_r(v241, v292);
											v294 = bic_r(v241, v292);
											v299 = lda_u32(add64(a3, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v290)), R([vdupq_n_u32(0); 2]))), v293);
											v302 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v241, bsl_w(v294, splat64(0u64 as u64), cat_w(v299, R([vdupq_n_u32(0); 2]))), 65536u64);
											sta_u64(v289, v241, bsl_w(v241, { let w0 = l64(v302); let w1 = l64(v183); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
											v305 = add_r(v66, splat(1448u32 as u32));
											v309 = add64(a3, cat_w(add_r(v305, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 2])));
											v313 = lda_u32(add64(a1, cat_w(add_r(v161, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v241);
											sta_u32(v309, v241, v313);
											v219 = v204;
											break 'b18;
										} else {
											v219 = v204;
											break 'b18;
										}
									}
								} else {
									v219 = v160;
									break 'b18;
								}
							}
							v223 = lda_u32(add64(a1, cat_w(add_r(v161, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v170);
							v228 = bsl_r(v170, add_r(v161, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v223)))), v161);
							v229 = bic_r(v170, v106);
							v230 = any(&v229);
							if v230 {
								v318 = bsl_r(v229, add_r(v159, splat(1u32 as u32)), v159);
								(v158, v159, v160, v161) = (v229, v318, v219, v228);
								continue 'l8;
							} else {
								v164 = v219;
								break 'b13;
							}
						} else {
							v164 = v160;
							break 'b13;
						}
					} else {
						v164 = v160;
						break 'b13;
					}
				}
				(v321, v322) = (v107, splat(0u32 as u32));
				'l16: loop {
					'b27: {
						v323 = any(&v321);
						if v323 {
							v330 = clt_r(v322, add_r(v93, splat(1u32 as u32)));
							v333 = and_r(v330, clt_r(v322, splat(64u32 as u32)));
							v334 = and_r(v321, v333);
							v335 = any(&v334);
							if v335 {
								v338 = mul_r(splat(4u32 as u32), v322);
								sta_u32(add64(a3, cat_w(add_r(v145, v338), R([vdupq_n_u32(0); 2]))), v334, splat(0u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(add_r(v66, splat(680u32 as u32)), v338), R([vdupq_n_u32(0); 2]))), v334, splat(0u32 as u32));
								v348 = bic_r(v334, v106);
								v349 = any(&v348);
								if v349 {
									v353 = bsl_r(v348, add_r(v322, splat(1u32 as u32)), v322);
									(v321, v322) = (v348, v353);
									continue 'l16;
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
					'b39: {
						v325 = v151;
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							sta_u32(add64(a3, cat_w(add_r(v66, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v326, v155);
							sta_u64(add64(a3, cat_w(add_r(v66, splat(408u32 as u32)), R([vdupq_n_u32(0); 2]))), v326, v164);
							break 'b39;
						} else {
							break 'b39;
						}
					}
					'b47: {
						v369 = lda_u32(add64(a3, cat_w(add_r(v66, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
						v371 = ceq_r(v369, splat(0u32 as u32));
						v372 = and_r(v107, v371);
						v373 = bic_r(v107, v371);
						v374 = any(&v372);
						if v374 {
							'b48: {
								v377 = cne_r(v81, splat(4294967295u32 as u32));
								v378 = and_r(v372, v377);
								v379 = any(&v378);
								if v379 {
									v385 = fla(cx.fp as u64 + 15360, 4);
									v386 = fla(cx.fp as u64 + 15616, 4);
									v387 = i27d00fd113d80dd4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v378, a0, v112, v81, v385, v386);
									v388 = cne_r(v387, splat(4294967295u32 as u32));
									v389 = v388;
									v390 = and_r(v378, v389);
									v391 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(4 * r))));
									v393 = and_r(v388, cne_r(v391, splat(4294967295u32 as u32)));
									v394 = v393;
									v395 = and_r(v378, v394);
									v396 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(4 * r))));
									v397 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
									v400 = bsl_r(v378, and_r(v393, cne_r(v396, v397)), splat(if false { u32::MAX } else { 0 }));
									v403 = v400;
									break 'b48;
								} else {
									v403 = splat(if false { u32::MAX } else { 0 });
									break 'b48;
								}
							}
							v404 = fla(cx.fp as u64 + 15360, 4);
							{ let i = words2(iota(0)); stj_u32(v372, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v407, v408) = (v372, v403);
							'l51: loop {
								'b62: {
									v409 = any(&v407);
									if v409 {
										v417 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
										v418 = fla(cx.fp as u64 + 9524, 64);
										v419 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v420 = clt_r(v417, v419);
										v423 = and_r(v420, ceq_r(v408, R([vdupq_n_u32(0); 2])));
										v424 = and_r(v407, v423);
										v425 = any(&v424);
										if v425 {
											'b70: {
												v428 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
												v429 = cne_r(v428, v81);
												v430 = v429;
												v431 = and_r(v424, v430);
												v432 = any(&v431);
												if v432 {
													v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
													v436 = ica1416406ede50d4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v431, a0, v112, v435);
													v437 = bsl_r(v431, v436, v429);
													v440 = v437;
													break 'b70;
												} else {
													v440 = v429;
													break 'b70;
												}
											}
											'b82: {
												v441 = v440;
												v442 = and_r(v424, v441);
												v443 = any(&v442);
												if v443 {
													v445 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
													v446 = (((cx.fp as u64 + 15360).wrapping_add(first(&v442) as u64 * 4)) as *const u32).read_unaligned();
													v447 = i73b6b848b8790e27(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v442, a0, v112, v446);
													v449 = bsl_r(v442, lt64(splat64(0u64 as u64), v447), v440);
													v452 = v449;
													break 'b82;
												} else {
													v452 = v440;
													break 'b82;
												}
											}
											v453 = bsl_r(v424, v452, v408);
											v454 = bic_r(v424, v106);
											v455 = any(&v454);
											if v455 {
												v457 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stj_u32(v454, add_r(v457, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v407, v408) = (v454, v453);
												continue 'l51;
											} else {
												v411 = v453;
												break 'b62;
											}
										} else {
											v411 = v408;
											break 'b62;
										}
									} else {
										v411 = v408;
										break 'b62;
									}
								}
								v412 = bic_r(v372, v106);
								v413 = v411;
								v414 = and_r(v412, v413);
								v415 = bsl_r(v414, splat(1u32 as u32), splat(0u32 as u32));
								v382 = v415;
								break 'b47;
							}
						} else {
							v382 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b54: {
						v383 = any(&v373);
						if v383 {
							v463 = cne_r(v369, splat(4u32 as u32));
							v464 = and_r(v373, v463);
							v465 = any(&v464);
							if v465 {
								v473 = lda_u64(add64(a3, cat_w(add_r(v66, splat(408u32 as u32)), R([vdupq_n_u32(0); 2]))), v464);
								v477 = lda_u64(add64(a3, cat_w(add_r(v66, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v464);
								v478 = v477;
								v482 = lda_u32(add64(a3, cat_w(add_r(v66, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v464);
								v483 = cat_w(v482, R([vdupq_n_u32(0); 2]));
								v484 = v478;
								v486 = lt64(splat64(1u64 as u64), v483);
								v487 = bic_r(v464, v486);
								v489 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v464, v484, bsl_w(v487, splat64(1u64 as u64), v483));
								v491 = lt64(splat64(1u64 as u64), v473);
								v492 = bic_r(v464, v491);
								v493 = bsl_w(v492, splat64(1u64 as u64), v473);
								(v496, v497, v498, v499) = (v464, splat(0u32 as u32), v493, splat(if false { u32::MAX } else { 0 }));
								'l57: loop {
									'b69: {
										v500 = any(&v496);
										if v500 {
											v507 = fla(cx.fp as u64 + 9524, 64);
											v508 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
											v510 = clt_r(v497, v508);
											v511 = and_r(v496, v510);
											v512 = any(&v511);
											if v512 {
												'b79: {
													v515 = ica1416406ede50d4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v511, a0, v112, v497);
													v517 = ceq_r(v515, R([vdupq_n_u32(0); 2]));
													v518 = and_r(v511, v517);
													v519 = bic_r(v511, v518);
													v520 = bic_r(v519, v106);
													v521 = any(&v520);
													if v521 {
														'b83: {
															v524 = add_r(v66, splat(152u32 as u32));
															v529 = lda_u32(add64(a3, cat_w(add_r(v524, mul_r(splat(4u32 as u32), v497)), R([vdupq_n_u32(0); 2]))), v520);
															v530 = cat_w(v529, R([vdupq_n_u32(0); 2]));
															v531 = (words2(v497)[first(&v520)] as u32);
															v532 = i73b6b848b8790e27(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v520, a0, v112, v531);
															v533 = lt64(splat64(0u64 as u64), v530);
															v536 = and_r(v533, lt64(v530, v532));
															v537 = and_r(v520, v536);
															v538 = any(&v537);
															if v538 {
																v546 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v537, v498, v532);
																v548 = bsl_w(v537, bsl_w(v537, { let w0 = l64(v546); let w1 = l64(v530); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v498);
																v551 = v548;
																break 'b83;
															} else {
																v551 = v498;
																break 'b83;
															}
														}
														v552 = eq64(v473, splat64(0u64 as u64));
														v553 = v552;
														v554 = and_r(v520, v553);
														v559 = lda_u8(add64(a3, cat_w(add_r(add_r(v66, splat(88u32 as u32)), v497), R([vdupq_n_u32(0); 2]))), v554);
														v562 = and_r(v552, cne_r(v559, splat(0u32 as u32)));
														v563 = v562;
														v564 = and_r(v520, v563);
														v566 = lt64(splat64(1u64 as u64), v530);
														v567 = bic_r(v564, v566);
														v572 = and_r(v562, ge64(v532, mul64(splat64(2u64 as u64), bsl_w(v567, splat64(1u64 as u64), v530))));
														v573 = and_r(v520, v572);
														v574 = bsl_r(v573, splat(if true { u32::MAX } else { 0 }), v499);
														(v541, v542) = (v551, v574);
														break 'b79;
													} else {
														(v541, v542) = (v498, v499);
														break 'b79;
													}
												}
												v543 = bic_r(v511, v106);
												v544 = any(&v543);
												if v544 {
													v577 = bsl_r(v543, add_r(v497, splat(1u32 as u32)), v497);
													(v496, v497, v498, v499) = (v543, v577, v541, v542);
													continue 'l57;
												} else {
													(v502, v503) = (v541, v542);
													break 'b69;
												}
											} else {
												(v502, v503) = (v498, v499);
												break 'b69;
											}
										} else {
											(v502, v503) = (v498, v499);
											break 'b69;
										}
									}
									v504 = bic_r(v464, v106);
									v505 = any(&v504);
									if v505 {
										'b88: {
											v580 = and_r(v504, v325);
											v581 = any(&v580);
											if v581 {
												'b91: {
													v584 = lt64(v489, splat64(250u64 as u64));
													v586 = and_r(v584, ge64(v473, splat64(250u64 as u64)));
													v587 = v586;
													v588 = bic_r(v580, v587);
													v589 = any(&v588);
													if v589 {
														v603 = i2dd8b019febc47f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v588, 8u64, v489);
														v605 = bsl_r(v588, lt64(v603, v473), v586);
														v608 = v605;
														break 'b91;
													} else {
														v608 = v586;
														break 'b91;
													}
												}
												v609 = bsl_r(v580, v608, v151);
												v592 = v609;
												break 'b88;
											} else {
												v592 = v151;
												break 'b88;
											}
										}
										v593 = v592;
										v594 = and_r(v504, v593);
										v595 = bic_r(v504, v593);
										v596 = bsl_r(v594, splat(2u32 as u32), v382);
										v599 = orr_r(ge64(v502, splat64(250u64 as u64)), v503);
										v600 = and_r(v595, v599);
										v601 = bsl_r(v600, splat(1u32 as u32), v596);
										v468 = v601;
										break 'b54;
									} else {
										v468 = v382;
										break 'b54;
									}
								}
							} else {
								v468 = v382;
								break 'b54;
							}
						} else {
							v468 = v382;
							break 'b54;
						}
					}
					if v108 {
						sta_u32(v76, v107, v468);
						return ;
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	} else {
		i8f4fdd11cbdc4f44(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v44, v48, v53, v58, a4);
		return ;
	}
}

/// `ch_first2`, called.
pub(super) unsafe fn if2ea73bae4295908(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v19: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 368);
			v12 = fla(cx.fp as u64 + 18176, 368);
			i319c141416f04b43(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 61440, 368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v17 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

/// `docs_of_docs_of_items`'s chunk of every lane.
pub(super) unsafe fn if30fdb8ccb66609c(cx: Cx) {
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
	ibd28434a22e0257e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enc`'s chunk of every lane.
pub(super) unsafe fn if3156bfac6ded2a4(cx: Cx) {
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
	ia268377cc48cfa31(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_get`, called.
pub(super) unsafe fn if338e60b710b9b91(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_add_shared`, called.
pub(super) unsafe fn if345c9e908fe28dd(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			icb4a413ca2f6c61a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn if370a47d911948c8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1)] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = id4ee6c8c10c5afc0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v28 = lo::<2, 4>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<2, 4>(v26);
			v30 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<2, 4>(v30);
			(v37, v38, v39) = (v1, splat(1u32 as u32), v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(v38, v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = id2c73e84fb64e231(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, v28, v38, 1u32, 2u32, add_r(sub_r(a3, v29), v38));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v56 = bsl_r(v44, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v44, v56, v52);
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
			v33 = i9013746354073038(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `runs_set`, called.
pub(super) unsafe fn if3928362ccaefdd4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
pub(super) unsafe fn if39a7c4ccac07f8e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ibbd7e986aa2d97c9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `reach`, called.
pub(super) unsafe fn if3c3f1fec38a7e9d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `k0_args`, called.
pub(super) unsafe fn if3fd51807ed80602(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: i64;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = (l64(a0)[first(&v0)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0)] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = i93ca359610bdce31(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v16 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 2]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, splat64(v74 as u64), v77, cat_w(v44, R([vdupq_n_u32(0); 2])));
									v80 = i6a470913fb897c11(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = i415537d63ae19d04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `merge_xpasses_more`, called.
pub(super) unsafe fn if4228883f3f316ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	'b3: {
		v6 = k;
		v15 = fla(cx.fp as u64 + 7424, 216);
		v16 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, false);
		v18 = fla(cx.fp as u64 + 60416, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v6, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v6, 216);
		v21 = fla(cx.fp as u64 + 21248, 64);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v23);
		v25 = fla(cx.fp as u64 + 7636, 216);
		v26 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v27 = fla(cx.fp as u64 + 23296, 64);
		v29 = splat(if ((v24 == v24)) { u32::MAX } else { 0 });
		v30 = bic_r(v6, v29);
		v31 = any(&v30);
		if v31 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, splat64(v24 as u64), v26);
			v34 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v24, v26);
			v38 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v6, 64);
		v42 = (((v22 as u64)) as *const u32).read_unaligned();
		v43 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v42);
		v44 = fla(cx.fp as u64 + 40448, 64);
		cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v6, 64);
		v46 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
		v48 = lda_u32(add64(v46, splat64(8u64 as u64)), v6);
		v50 = cne_r(v48, splat(0u32 as u32));
		v51 = and_r(v6, v50);
		v52 = bic_r(v6, v51);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v55 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v52, 64);
				v57 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v52);
				v60 = add64(v55, splat64(24u64 as u64));
				v61 = lda_u32(v60, v52);
				v63 = cge_r(v61, v59);
				v64 = and_r(v52, v63);
				v65 = bic_r(v52, v64);
				v66 = any(&v65);
				if v66 {
					v71 = mul_r(splat(16u32 as u32), v61);
					sta_u32(v60, v65, v71);
					v73 = add64(v55, splat64(28u64 as u64));
					v74 = lda_u32(v73, v65);
					sta_u32(v73, v65, eor_r(v74, splat(1u32 as u32)));
					v78 = bsl_r(v65, clt_r(v71, v59), splat(if false { u32::MAX } else { 0 }));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			'b12: {
				v82 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v83 = fla(cx.fp as u64 + 26112, 216);
				v84 = (l64(v15)[first(&v52)] as u64);
				v86 = eq64(v15, splat64(v84 as u64));
				v87 = bic_r(v52, v86);
				v88 = any(&v87);
				if v88 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v15);
					v91 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b12;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v84);
					v95 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b12;
				}
			}
			'b15: {
				v98 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
				v99 = fla(cx.fp as u64 + 33024, 216);
				if v88 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v15);
					v102 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b15;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v52, v84);
					v106 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v52, 216);
					break 'b15;
				}
			}
			'b18: {
				v110 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v52, 64);
				v113 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v52);
				v116 = mul_r(v111, v115);
				v117 = add64(v82, splat64(32u64 as u64));
				v118 = lda_u32(v117, v52);
				v120 = cge_r(v118, v116);
				v121 = and_r(v52, v120);
				v122 = bic_r(v52, v121);
				v123 = any(&v122);
				if v123 {
					v125 = mul_r(splat(16u32 as u32), v118);
					sta_u32(v117, v122, v125);
					v127 = add64(v82, splat64(36u64 as u64));
					v128 = lda_u32(v127, v122);
					sta_u32(v127, v122, eor_r(v128, splat(1u32 as u32)));
					v132 = bsl_r(v122, clt_r(v125, v116), splat(if false { u32::MAX } else { 0 }));
					v135 = v132;
					break 'b18;
				} else {
					v135 = splat(if false { u32::MAX } else { 0 });
					break 'b18;
				}
			}
			v137 = bsl_r(v52, orr_r(v81, v135), splat(if false { u32::MAX } else { 0 }));
			v69 = v137;
			break 'b8;
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v69;
}

/// `ch_arg`, called.
pub(super) unsafe fn if43665da264da2ad(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: R<4>, a4: R<4>, a5: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = (cx.fp as u64 + 19968);
			id4c4d36638eb6c39(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64 + 63488);
			{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v23 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), [(v23 as u64); 8], &v0, 368);
			v28 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, splat64(((a5 as i64)) as u64)), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `merge_passes`'s chunk of every lane.
pub(super) unsafe fn if4f432c19e3d292f(cx: Cx) {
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
	i3875315cbf1a137e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rows_init`, called.
pub(super) unsafe fn if502ee94800d42ca(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v66: u32;
	v0 = k;
	v19 = (l64(a3)[first(&v0)] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b6: {
			if ((0u32 < a4)) {
				v29 = 0u32;
				'l5: loop {
					v30 = v29.wrapping_mul(776u32);
					v31 = add_r(a2, splat(v30 as u32));
					v32 = add_r(v31, splat(0u32 as u32));
					v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
					v37 = add64(a3, splat64((((v29 as u64)).wrapping_mul(4u64)) as u64));
					v38 = lda_u32(v37, v0);
					{ let i = words2(v32); stj_u32(v0, and_r(v38, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v41 = add_r(v31, splat(4u32 as u32));
					v43 = add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
					v44 = lda_u32(v37, v0);
					v46 = ceq_r(v44, splat(65540u32 as u32));
					v47 = bic_r(v0, v46);
					{ let i = words2(v41); stj_u32(v0, bsl_r(v47, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v51 = any(&v0);
					if v51 {
						v66 = v29.wrapping_add(1u32);
						if v51 {
							if ((v66 < a4)) {
								v29 = v66;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v53 = add_r(a1, splat(8u32 as u32));
		{ let i = words2(v53); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v57 = add_r(a1, splat(20u32 as u32));
		{ let i = words2(v57); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
		return ;
	} else {
		i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, a2, v19, a4, a5);
		return ;
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe fn if56df3674ff24be6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
			v35 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v28, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v36 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v35);
			v38 = ceq_r(v36, splat(0u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a0, v35, splat(a4 as u32));
				v50 = lda_u32(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
				v51 = ife10b38941e68c64(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a1, v50);
				v52 = bsl_r(v39, v51, splat(4294967295u32 as u32));
				v44 = v52;
				break 'b5;
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = ibdc67ad7f2c23a37(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3, a4);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `consolidate_rowsout_items_inner`, called.
pub(super) unsafe fn if57024f76e35ea1b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ia49f4b80ec9d80ea(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `i128_max`, called.
pub(super) unsafe fn if5bf256f8c7cb0e6(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64 + 3328);
		if v15 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v8;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64 + 3336);
		if v15 {
			v29 = v7;
			break 'b11;
		} else {
			v29 = v5;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 4096);
	{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v31 as u64) as *mut u8, 16); }
	v33 = (cx.fp as u64 + 1024);
	{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v33 as u64) as *mut u8, 16); }
	v35 = (cx.fp as u64 + 1536);
	{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 16); }
	return ;
}

/// `text_ascii`, called.
pub(super) unsafe fn if5d5023b332e41d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v57: R<2>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = ibd56e14355c61bad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `k0_item`, called.
pub(super) unsafe fn if5e5a831196c8cc5(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: R<4>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v166: R<2>;
	'b5: {
		v11 = k;
		v35 = (l64(a0)[first(&v11)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v11, v37);
		v39 = (l64(a4)[first(&v11)] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v11, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v11)] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v11, v46);
		v48 = orr_r(v43, v47);
		v49 = any(&v48);
		if v49 {
			'b6: {
				v52 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v53 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, splat(v52 as u32));
				v54 = (((a2 as u64)) as *const u64).read_unaligned();
				v56 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, splat(((v54 as u32)) as u32));
				v58 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v59 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, splat(v58 as u32));
				v61 = lda_u64(add64(v56, splat64(328u64 as u64)), v11);
				v62 = lo::<2, 4>(v61);
				v65 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v62, splat(1u32 as u32))));
				v69 = add64(v53, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v62)), R([vdupq_n_u32(0); 2])));
				v70 = lda_u32(v69, v11);
				v72 = add_r(v65, mul_r(splat(36u32 as u32), v70));
				v73 = mul_r(splat(2u32 as u32), a3);
				v79 = lda_u32(add64(v53, cat_w(add_r(v72, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v11);
				sta_u32(a5, v11, v79);
				v81 = lda_u32(a5, v11);
				v82 = fla(cx.fp as u64 + 7936, 168);
				v83 = (l64(v56)[first(&v11)] as u64);
				v85 = eq64(v56, splat64(v83 as u64));
				v86 = bic_r(v11, v85);
				v87 = orr_r(v38, v86);
				v88 = (l64(v59)[first(&v11)] as u64);
				v90 = eq64(v59, splat64(v88 as u64));
				v91 = bic_r(v11, v90);
				v92 = orr_r(v87, v91);
				v93 = any(&v92);
				if v93 {
					i12724ed529e2ad50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v56, v59, v81);
					v100 = fla(cx.fp as u64 + 25600, 168);
					cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
					break 'b6;
				} else {
					i8c87ee9334799c7f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, v35, v83, v88, v81);
					v104 = fla(cx.fp as u64 + 25600, 168);
					cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
					break 'b6;
				}
			}
			cpy(l64(a4), at((cx.fp as u64 + 7936), iota(0), 168), &v11, 168);
			v108 = add64(a4, splat64(168u64 as u64));
			v109 = lda_u32(a5, v11);
			v116 = lda_u64(add64(v56, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v109), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v11);
			sta_u64(v108, v11, v116);
			v119 = add64(a4, splat64(176u64 as u64));
			v121 = lda_u32(add64(v53, splat64(388u64 as u64)), v11);
			sta_u64(v119, v11, cat_w(v121, R([vdupq_n_u32(0); 2])));
			v124 = add64(a4, splat64(184u64 as u64));
			v126 = lda_u32(add64(v53, splat64(392u64 as u64)), v11);
			sta_u64(v124, v11, cat_w(v126, R([vdupq_n_u32(0); 2])));
			v129 = add64(a4, splat64(192u64 as u64));
			v131 = lda_u32(add64(v53, splat64(396u64 as u64)), v11);
			sta_u64(v129, v11, cat_w(v131, R([vdupq_n_u32(0); 2])));
			v134 = add64(a4, splat64(200u64 as u64));
			v136 = lda_u32(add64(v53, splat64(400u64 as u64)), v11);
			sta_u64(v134, v11, cat_w(v136, R([vdupq_n_u32(0); 2])));
			v139 = add64(a4, splat64(208u64 as u64));
			v141 = lda_u32(add64(v53, splat64(404u64 as u64)), v11);
			sta_u64(v139, v11, cat_w(v141, R([vdupq_n_u32(0); 2])));
			v144 = add64(a4, splat64(216u64 as u64));
			v146 = lda_u32(add64(v53, splat64(408u64 as u64)), v11);
			sta_u64(v144, v11, cat_w(v146, R([vdupq_n_u32(0); 2])));
			sta_u64(add64(a4, splat64(224u64 as u64)), v11, v53);
			sta_u32(add64(a4, splat64(232u64 as u64)), v11, v62);
			sta_u32(add64(a4, splat64(236u64 as u64)), v11, a3);
			v155 = add64(a4, splat64(240u64 as u64));
			v156 = lda_u32(a5, v11);
			sta_u32(v155, v11, v156);
			v158 = lda_u32(v69, v11);
			v160 = add_r(v65, mul_r(splat(36u32 as u32), v158));
			v166 = lda_u32(add64(v53, cat_w(add_r(v160, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v11);
			v97 = v166;
			break 'b5;
		} else {
			v95 = if7ed186285ce10f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v35, a1, a2, a3, v39, v44);
			v97 = v95;
			break 'b5;
		}
	}
	return v97;
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe fn if60724d887615bf5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ia71d1fc95383b66e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `enc_sampled`, called.
pub(super) unsafe fn if627d1aab616d47f(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `wv_end`, called.
pub(super) unsafe fn if6c7e012aff26ea9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v19: u32;
	let mut v25: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v40: bool;
	let mut v49: u32;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v78: bool;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v135: u32;
	let mut v133: u32;
	let mut v147: u32;
	let mut v138: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = a0.wrapping_add(((v33 as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v37 = (v36 == 6u32);
		if v37 {
			v42 = v37;
			break 'b3;
		} else {
			v40 = (v36 == 8u32);
			v42 = v40;
			break 'b3;
		}
	}
	'b6: {
		if ((!v42)) {
			v49 = 4294967295u32;
			break 'b6;
		} else {
			v46 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v46 == 8u32)) {
				v49 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v52 = ia8d5a36cddb32a8e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32);
					if ((v52 == 0u32)) {
						v56 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
						v65 = (((a0.wrapping_add(((v61.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v74, v75, v76, v77) = (v2, v65, v19, 4294967295u32);
						break 'b11;
					} else {
						v70 = (((a0.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = i434e77a1a391f423(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v70);
						if ((v71 == 4294967295u32)) {
							(v74, v75, v76, v77) = (v10, v19, 4294967293u32, v71);
							break 'b11;
						} else {
							v86 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v71).wrapping_add(4u32))) as u64)));
							v87 = (((v86 as u64)) as *const u32).read_unaligned();
							if ((v87 == 4294967295u32)) {
								(v74, v75, v76, v77) = (v10, v19, 4294967293u32, v71);
								break 'b11;
							} else {
								v91 = (((v86 as u64)) as *const u32).read_unaligned();
								(v74, v75, v76, v77) = (v2, v91, v19, v71);
								break 'b11;
							}
						}
					}
				}
				v78 = any(&v74);
				if v78 {
					'b20: {
						if ((v75 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v75.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v78 {
									'b29: {
										if ((v77 != 4294967295u32)) {
											v110 = (((a0.wrapping_add(((v33.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v110 & 16777216u32)) != 0u32)) {
												'b34: {
													v121 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v77).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v121 == 4294967295u32)) {
														v135 = 4294967295u32;
														break 'b34;
													} else {
														v133 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v121).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v135 = v133;
														break 'b34;
													}
												}
												'b37: {
													if ((v135 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v135.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v138 = if any(&v74) { 4294967292u32 } else { v76 };
												v49 = v138;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v78 {
										v147 = if any(&v74) { v75.checked_rem(8u32).unwrap_or(0) } else { v76 };
										v49 = v147;
										break 'b6;
									} else {
										v49 = v76;
										break 'b6;
									}
								} else {
									v49 = v76;
									break 'b6;
								}
							}
						}
					}
					v96 = if any(&v74) { 4294967295u32 } else { v76 };
					v49 = v96;
					break 'b6;
				} else {
					v49 = v76;
					break 'b6;
				}
			}
		}
	}
	return v49;
}

/// `po_line`, called.
pub(super) unsafe fn if6e5fea50723e320(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v16: R<2>;
	let mut v31: u32;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v205: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v332: bool;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v334: R<2>;
	let mut v250: u32;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v251: bool;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v379: R<2>;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	v8 = k;
	v16 = R([vdupq_n_u32(0); 2]);
	v31 = 0u32;
	v41 = (l64(a0)[first(&v8)] as u64);
	v43 = eq64(a0, splat64(v41 as u64));
	v44 = bic_r(v8, v43);
	v45 = (l64(a1)[first(&v8)] as u64);
	v47 = eq64(a1, splat64(v45 as u64));
	v48 = bic_r(v8, v47);
	v49 = orr_r(v44, v48);
	v50 = (l64(a2)[first(&v8)] as u64);
	v52 = eq64(a2, splat64(v50 as u64));
	v53 = bic_r(v8, v52);
	v54 = orr_r(v49, v53);
	v55 = (l64(a3)[first(&v8)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v8, v57);
	v59 = orr_r(v54, v58);
	v60 = (l64(a4)[first(&v8)] as u64);
	v62 = eq64(a4, splat64(v60 as u64));
	v63 = bic_r(v8, v62);
	v64 = orr_r(v59, v63);
	v65 = any(&v64);
	if v65 {
		'b5: {
			v68 = lda_u32(add64(a1, splat64(488u64 as u64)), v8);
			v73 = lda_u32(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v8);
			v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
			v79 = lda_u32(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v83 = lda_u32(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v87 = lda_u32(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v91 = lda_u32(add64(a1, cat_w(add_r(v73, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v94 = add64(a2, cat_w(add_r(v75, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
			v95 = lda_u32(v94, v8);
			sta_u32(v94, v8, splat(0u32 as u32));
			v97 = ceq_r(v83, splat(0u32 as u32));
			v98 = v97;
			v99 = bic_r(v8, v98);
			v105 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v87)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
			v108 = orr_r(v97, cne_r(v105, splat(0u32 as u32)));
			v109 = and_r(v8, v108);
			v110 = any(&v109);
			if v110 {
				sta_u32(add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v109, splat(0u32 as u32));
				v120 = v109;
				break 'b5;
			} else {
				v120 = v16;
				break 'b5;
			}
		}
		v121 = bic_r(v8, v120);
		v122 = any(&v121);
		if v122 {
			'b10: {
				v124 = fla(cx.fp as u64 + 10240, 64);
				v125 = fla(cx.fp as u64 + 12288, 64);
				v126 = (l64(a0)[first(&v121)] as u64);
				v128 = eq64(a0, splat64(v126 as u64));
				v129 = bic_r(v121, v128);
				v130 = (l64(a1)[first(&v121)] as u64);
				v132 = eq64(a1, splat64(v130 as u64));
				v133 = bic_r(v121, v132);
				v134 = orr_r(v129, v133);
				v135 = (l64(a3)[first(&v121)] as u64);
				v137 = eq64(a3, splat64(v135 as u64));
				v138 = bic_r(v121, v137);
				v139 = orr_r(v134, v138);
				v140 = (l64(a2)[first(&v121)] as u64);
				v142 = eq64(a2, splat64(v140 as u64));
				v143 = bic_r(v121, v142);
				v144 = orr_r(v139, v143);
				v145 = any(&v144);
				if v145 {
					ia582ef43574a4d28(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a1, a3, a2, a5, v73);
					v149 = fla(cx.fp as u64 + 31232, 64);
					cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v121, 64);
					break 'b10;
				} else {
					i19d074a6ada28055(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, v126, v130, v135, v140, a5, v73);
					v153 = fla(cx.fp as u64 + 31232, 64);
					cpy(at((cx.fp as u64 + 12288), iota(0), 64), at((cx.fp as u64 + 31232), iota(0), 64), &v121, 64);
					break 'b10;
				}
			}
			'b13: {
				cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 12288), iota(0), 64), &v121, 64);
				v158 = ceq_r(v79, splat(4294967295u32 as u32));
				v159 = bic_r(v121, v158);
				v162 = bsl_w(v159, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v79, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
				v166 = lda_u32(add64(a2, cat_w(add_r(v75, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
				v167 = cat_w(v166, R([vdupq_n_u32(0); 2]));
				v169 = eq64(v167, splat64(0u64 as u64));
				v170 = and_r(v121, v169);
				v171 = bsl_w(v170, splat64(1u64 as u64), v167);
				v172 = fla(cx.fp as u64 + 14848, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v174 = fla(cx.fp as u64 + 15104, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v176 = fla(cx.fp as u64 + 15360, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v178 = fla(cx.fp as u64 + 15616, 8);
				{ let i = words2(iota(0)); stj_u64(v121, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v180 = fla(cx.fp as u64 + 16128, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v182 = fla(cx.fp as u64 + 16384, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v184 = fla(cx.fp as u64 + 16640, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v186 = fla(cx.fp as u64 + 16896, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v188 = fla(cx.fp as u64 + 17152, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 17408, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v192 = fla(cx.fp as u64 + 17664, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v194 = fla(cx.fp as u64 + 17920, 4);
				{ let i = words2(iota(0)); stj_u32(v121, splat(0u32 as u32), |j| (((cx.fp as u64 + 17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if ((a6 != 0u64)) {
					ia5d9fc0d3bf74d45(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a2, v75, a6, a5);
					v205 = splat(4u32 as u32);
					break 'b13;
				} else {
					'b17: {
						v200 = ib23d809e192e5235(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, v124, v162, splat(0u32 as u32), v174, v188, a2, false, v182);
						v201 = v200;
						v202 = and_r(v121, v201);
						v203 = any(&v202);
						if v203 {
							v233 = ib23d809e192e5235(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v202, a0, v124, v162, splat(1u32 as u32), v176, v190, a2, false, v184);
							v234 = bsl_r(v202, v233, v200);
							v237 = v234;
							break 'b17;
						} else {
							v237 = v200;
							break 'b17;
						}
					}
					'b25: {
						v238 = ceq_r(v200, R([vdupq_n_u32(0); 2]));
						v241 = orr_r(v238, ceq_r(v237, R([vdupq_n_u32(0); 2])));
						v242 = and_r(v121, v241);
						v243 = bic_r(v121, v241);
						v244 = any(&v242);
						if v244 {
							i5c0f648ba45e0263(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v242, a2, v75);
							{ let i = words2(iota(0)); stj_u64(v242, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v250 = 3u32;
							break 'b25;
						} else {
							v250 = v31;
							break 'b25;
						}
					}
					v251 = any(&v243);
					if v251 {
						'b35: {
							v253 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(4 * r))));
							v254 = ld64n((cx.fp as u64 + 15360) as u64);
							v255 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(4 * r))));
							v256 = ld64n((cx.fp as u64 + 15104) as u64);
							v257 = clt_r(v253, v255);
							v258 = ceq_r(v253, v255);
							v262 = orr_r(v257, and_r(v258, lt64(v254, v256)));
							v263 = bic_r(v243, v262);
							v264 = bsl_r(v263, splat(0u32 as u32), splat(1u32 as u32));
							v265 = and_r(v243, v262);
							v266 = ld64n((cx.fp as u64 + 15360) as u64);
							v267 = ld64n((cx.fp as u64 + 15104) as u64);
							v268 = bsl_w(v263, v267, v266);
							v269 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17408)) as *const u32).add(4 * r))));
							v270 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17152)) as *const u32).add(4 * r))));
							v271 = bsl_r(v263, v270, v269);
							v273 = bsl_r(v243, bsl_r(v263, splat(1u32 as u32), splat(2u32 as u32)), splat(v250 as u32));
							v274 = ceq_r(v95, splat(2u32 as u32));
							v275 = v274;
							v276 = bic_r(v243, v275);
							v277 = any(&v276);
							if v277 {
								v280 = ld64n((cx.fp as u64 + 15360) as u64);
								v282 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v276, shr64(v280, (16u64 as u32) % 64), v171);
								v284 = bsl_r(v276, ge64(v282, splat64(250u64 as u64)), v274);
								v287 = v284;
								break 'b35;
							} else {
								v287 = v274;
								break 'b35;
							}
						}
						'b38: {
							v288 = v287;
							v289 = and_r(v243, v288);
							v290 = any(&v289);
							if v290 {
								v294 = id5c132be31e28716(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v124, v162, a4, add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), a2);
								v295 = bsl_r(v289, v294, v287);
								v298 = v295;
								break 'b38;
							} else {
								v298 = v287;
								break 'b38;
							}
						}
						'b41: {
							v299 = v298;
							v300 = and_r(v243, v299);
							v301 = any(&v300);
							if v301 {
								v303 = ib23d809e192e5235(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, a0, v124, v162, splat(2u32 as u32), v178, v192, a2, false, v186);
								v304 = bsl_r(v300, v303, v298);
								v307 = v304;
								break 'b41;
							} else {
								v307 = v298;
								break 'b41;
							}
						}
						'b44: {
							v308 = v307;
							v309 = and_r(v243, v308);
							v310 = any(&v309);
							if v310 {
								v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 17664)) as *const u32).add(4 * r))));
								v313 = ld64n((cx.fp as u64 + 15616) as u64);
								v314 = clt_r(v312, v271);
								v315 = ceq_r(v312, v271);
								v319 = bsl_r(v309, orr_r(v314, and_r(v315, lt64(v313, v268))), v307);
								v322 = v319;
								break 'b44;
							} else {
								v322 = v307;
								break 'b44;
							}
						}
						v323 = v322;
						v324 = and_r(v243, v323);
						v325 = bsl_r(v324, splat(2u32 as u32), v264);
						v326 = bsl_r(v324, splat(5u32 as u32), v273);
						v327 = ib23d809e192e5235(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v243, a0, v124, v162, v325, v172, v194, a2, true, v180);
						v205 = v326;
						break 'b13;
					} else {
						v205 = splat(v250 as u32);
						break 'b13;
					}
				}
			}
			v208 = add64(a2, cat_w(add_r(v75, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
			v209 = ld64n((cx.fp as u64 + 14848) as u64);
			sta_u64(v208, v121, shr64(v209, (16u64 as u32) % 64));
			v214 = add64(a2, cat_w(add_r(v75, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v215 = ld64n((cx.fp as u64 + 15104) as u64);
			sta_u64(v214, v121, shr64(v215, (16u64 as u32) % 64));
			v220 = add64(a2, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u32(v220, v121, v205);
			v224 = add64(a2, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
			v225 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 16128)) as *const u32).add(4 * r))));
			sta_u32(v224, v121, v225);
			v229 = add64(a1, cat_w(add_r(v73, splat(44u32 as u32)), R([vdupq_n_u32(0); 2])));
			v230 = lda_u32(v229, v121);
			v231 = add_r(v73, splat(48u32 as u32));
			(v329, v330, v331) = (v121, splat(0u32 as u32), v231);
			'l16: loop {
				'b24: {
					v332 = any(&v329);
					if v332 {
						v350 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v329);
						v352 = clt_r(v330, v350);
						v353 = and_r(v329, v352);
						v354 = any(&v353);
						if v354 {
							v360 = lda_u32(add64(a1, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v353);
							v365 = bsl_r(v353, add_r(v331, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v360)))), v331);
							v366 = bic_r(v353, v120);
							v367 = any(&v366);
							if v367 {
								v371 = bsl_r(v366, add_r(v330, splat(1u32 as u32)), v330);
								(v329, v330, v331) = (v366, v371, v365);
								continue 'l16;
							} else {
								v334 = v365;
								break 'b24;
							}
						} else {
							v334 = v331;
							break 'b24;
						}
					} else {
						v334 = v331;
						break 'b24;
					}
				}
				'b32: {
					v337 = add64(a1, cat_w(add_r(v334, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
					v338 = lda_u32(v337, v121);
					v339 = and_r(v338, splat(16777216u32 as u32));
					v340 = add_r(v75, splat(24u32 as u32));
					v341 = i4f910d3f70d60a92(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a1, v87, v91, v73, a2, v340, true);
					v343 = cne_r(v341, splat(0u32 as u32));
					v344 = and_r(v121, v343);
					v345 = any(&v344);
					if v345 {
						v374 = i4f910d3f70d60a92(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v344, a0, a1, v87, v91, v73, a2, v340, false);
						sta_u32(v220, v344, splat(3u32 as u32));
						break 'b32;
					} else {
						break 'b32;
					}
				}
				sta_u32(v229, v121, v230);
				v379 = lda_u32(v337, v121);
				sta_u32(v337, v121, orr_r(v379, v339));
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3965cc3c5c81a485(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v41, v45, v50, v55, v60, a5, a6);
		return ;
	}
}

/// `runs_net`, called.
pub(super) unsafe fn if738a6cd61657acd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v1);
			v19 = i448849481e07b5be(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

