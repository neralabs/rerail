//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `pl_fold`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3474f8a93d843663(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v10: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: u64;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v164: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v183: R<2>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v219: R<2>;
	let mut v323: bool;
	let mut v235: bool;
	let mut v223: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v237: R<1>;
	let mut v318: R<1>;
	let mut v338: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v353: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v285: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v299: R<1>;
	let mut v302: R<2>;
	let mut v305: R<1>;
	let mut v309: R<2>;
	let mut v313: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<1>;
	let mut v282: R<1>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v383: bool;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v468: R<1>;
	let mut v409: bool;
	let mut v473: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v411: R<1>;
	let mut v500: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v530: R<2>;
	let mut v531: u32;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v542: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v445: R<1>;
	let mut v446: u32;
	let mut v447: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v592: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v603: R<2>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v457: R<1>;
	let mut v609: R<1>;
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
		v73 = lda_u32(add64(a1, cat_w(add_r(v68, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v10);
		v76 = add64(a3, cat_w(add_r(v66, splat(416u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v76, v10, splat(0u32 as u32));
		v81 = lda_u32(add64(a1, cat_w(add_r(v73, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v85 = lda_u32(add64(a1, cat_w(add_r(v73, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v89 = lda_u32(add64(a1, cat_w(add_r(v73, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v93 = lda_u32(add64(a1, cat_w(add_r(v73, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
		v94 = ceq_r(v85, splat(0u32 as u32));
		v95 = v94;
		v96 = bic_r(v10, v95);
		v102 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v89)), splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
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
					ief40c81cef7e2e66(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v107, a0, a1, a2, a3, a4, v73);
					v137 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v107, 64);
					break 'b7;
				} else {
					i7dc7f62417ab835b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v107, v114, v118, v123, v128, a4, v73);
					v141 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v107, 64);
					break 'b7;
				}
			}
			cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v107, 64);
			v145 = add_r(v66, splat(424u32 as u32));
			v149 = lda_u32(add64(a3, cat_w(add_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
			v151 = ne64(cat_w(v149, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
			v155 = lda_u32(add64(a3, cat_w(add_r(v145, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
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
								v181 = lda_u32(add64(a3, cat_w(add_r(v145, v177), R([vdupq_n_u32(0); 1]))), v175);
								v183 = bsl_w(v176, splat64(0u64 as u64), cat_w(v181, R([vdupq_n_u32(0); 1])));
								v188 = lda_u32(add64(a3, cat_w(add_r(add_r(v66, splat(680u32 as u32)), v177), R([vdupq_n_u32(0); 1]))), v170);
								v189 = cat_w(v188, R([vdupq_n_u32(0); 1]));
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
									v208 = lda_u32(add64(a1, cat_w(add_r(v161, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v192);
									v210 = sx64(v208);
									v214 = lda_u32(add64(a1, cat_w(add_r(v161, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v192);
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
														v258 = i03d07e7231effe0c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v250, a0, v255, v257, v233);
														v259 = add64(a0, splat64(180u64 as u64));
														v260 = lda_u32(v259, v250);
														v261 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v250, a0, v260, v258, splat(2u32 as u32));
														v262 = eq64(v261, v210);
														v263 = v262;
														v264 = and_r(v250, v263);
														v265 = any(&v264);
														if v265 {
															v268 = lda_u32(v259, v264);
															v269 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v264, a0, v268, v258, splat(3u32 as u32));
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
											v289 = add64(a3, cat_w(add_r(v285, mul_r(splat(8u32 as u32), v237)), R([vdupq_n_u32(0); 1])));
											v290 = add_r(v159, splat(1u32 as u32));
											v292 = clt_r(v290, splat(64u32 as u32));
											v293 = and_r(v241, v292);
											v294 = bic_r(v241, v292);
											v299 = lda_u32(add64(a3, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v290)), R([vdupq_n_u32(0); 1]))), v293);
											v302 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v241, bsl_w(v294, splat64(0u64 as u64), cat_w(v299, R([vdupq_n_u32(0); 1]))), 65536u64);
											sta_u64(v289, v241, bsl_w(v241, { let w0 = l64(v302); let w1 = l64(v183); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
											v305 = add_r(v66, splat(1448u32 as u32));
											v309 = add64(a3, cat_w(add_r(v305, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 1])));
											v313 = lda_u32(add64(a1, cat_w(add_r(v161, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v241);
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
							v223 = lda_u32(add64(a1, cat_w(add_r(v161, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v170);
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
								sta_u32(add64(a3, cat_w(add_r(v145, v338), R([vdupq_n_u32(0); 1]))), v334, splat(0u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(add_r(v66, splat(680u32 as u32)), v338), R([vdupq_n_u32(0); 1]))), v334, splat(0u32 as u32));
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
							sta_u32(add64(a3, cat_w(add_r(v66, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v326, v155);
							sta_u64(add64(a3, cat_w(add_r(v66, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v326, v164);
							break 'b39;
						} else {
							break 'b39;
						}
					}
					'b47: {
						v369 = lda_u32(add64(a3, cat_w(add_r(v66, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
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
									v387 = i09ee20f8e32a922f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v378, a0, v112, v81, v385, v386);
									v388 = cne_r(v387, splat(4294967295u32 as u32));
									v389 = v388;
									v390 = and_r(v378, v389);
									v391 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(8 * r))));
									v393 = and_r(v388, cne_r(v391, splat(4294967295u32 as u32)));
									v394 = v393;
									v395 = and_r(v378, v394);
									v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(8 * r))));
									v397 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
									v400 = bsl_r(v378, and_r(v393, cne_r(v396, v397)), splat(if false { u32::MAX } else { 0 }));
									v403 = v400;
									break 'b48;
								} else {
									v403 = splat(if false { u32::MAX } else { 0 });
									break 'b48;
								}
							}
							v404 = fla(cx.fp as u64 + 15360, 4);
							{ let i = words1(iota(0)); stj_u32(v372, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v407, v408) = (v372, v403);
							'l51: loop {
								'b62: {
									v409 = any(&v407);
									if v409 {
										v417 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
										v418 = fla(cx.fp as u64 + 9524, 64);
										v419 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v420 = clt_r(v417, v419);
										v423 = and_r(v420, ceq_r(v408, R([vdupq_n_u32(0); 1])));
										v424 = and_r(v407, v423);
										v425 = any(&v424);
										if v425 {
											'b70: {
												v428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
												v429 = cne_r(v428, v81);
												v430 = v429;
												v431 = and_r(v424, v430);
												v432 = any(&v431);
												if v432 {
													v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
													v436 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v431, a0, v112, v435);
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
													v445 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
													v446 = (((cx.fp as u64 + 15360).wrapping_add(first(&v442) as u64 * 4)) as *const u32).read_unaligned();
													v447 = i1b67c67646063a98(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v442, a0, v112, v446);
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
												v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stj_u32(v454, add_r(v457, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
								v473 = lda_u64(add64(a3, cat_w(add_r(v66, splat(408u32 as u32)), R([vdupq_n_u32(0); 1]))), v464);
								v477 = lda_u64(add64(a3, cat_w(add_r(v66, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v464);
								v478 = v477;
								v482 = lda_u32(add64(a3, cat_w(add_r(v66, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v464);
								v483 = cat_w(v482, R([vdupq_n_u32(0); 1]));
								v484 = v478;
								v486 = lt64(splat64(1u64 as u64), v483);
								v487 = bic_r(v464, v486);
								v489 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v464, v484, bsl_w(v487, splat64(1u64 as u64), v483));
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
													v515 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v511, a0, v112, v497);
													v517 = ceq_r(v515, R([vdupq_n_u32(0); 1]));
													v518 = and_r(v511, v517);
													v519 = bic_r(v511, v518);
													v520 = bic_r(v519, v106);
													v521 = any(&v520);
													if v521 {
														'b83: {
															v524 = add_r(v66, splat(152u32 as u32));
															v529 = lda_u32(add64(a3, cat_w(add_r(v524, mul_r(splat(4u32 as u32), v497)), R([vdupq_n_u32(0); 1]))), v520);
															v530 = cat_w(v529, R([vdupq_n_u32(0); 1]));
															v531 = (words1(v497)[first(&v520)] as u32);
															v532 = i1b67c67646063a98(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v520, a0, v112, v531);
															v533 = lt64(splat64(0u64 as u64), v530);
															v536 = and_r(v533, lt64(v530, v532));
															v537 = and_r(v520, v536);
															v538 = any(&v537);
															if v538 {
																v546 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v537, v498, v532);
																v548 = bsl_w(v537, bsl_w(v537, { let w0 = l64(v546); let w1 = l64(v530); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v498);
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
														v559 = lda_u8(add64(a3, cat_w(add_r(add_r(v66, splat(88u32 as u32)), v497), R([vdupq_n_u32(0); 1]))), v554);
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
														v603 = i40def9c6e6698b67(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v588, 8u64, v489);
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
		ic11cb1c97567070c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v44, v48, v53, v58, a4);
		return ;
	}
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i348070b2884b218d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v126: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 38912);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v111 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
			v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v114 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
			v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v118 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
			(v121, v122, v123) = (v97, splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v124 = any(&v121);
					if v124 {
						v135 = clt_r(v122, splat(v116 as u32));
						v136 = and_r(v121, v135);
						v137 = any(&v136);
						if v137 {
							'b19: {
								v142 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v122)), splat(416u32 as u32));
								v145 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v136, v142), 1);
								v147 = cne_r(v145, splat(0u32 as u32));
								v148 = and_r(v136, v147);
								v149 = any(&v148);
								if v149 {
									v153 = add_r(splat(v118 as u32), mul_r(splat(4u32 as u32), v123));
									{ let i = words1(v153); stj_u32(v148, v122, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v158 = bsl_r(v148, add_r(v123, splat(1u32 as u32)), v123);
									v161 = v158;
									break 'b19;
								} else {
									v161 = v123;
									break 'b19;
								}
							}
							v162 = bic_r(v136, v96);
							v163 = any(&v162);
							if v163 {
								v166 = bsl_r(v162, add_r(v122, splat(1u32 as u32)), v122);
								(v121, v122, v123) = (v162, v166, v161);
								continue 'l11;
							} else {
								v126 = v161;
								break 'b16;
							}
						} else {
							v126 = v123;
							break 'b16;
						}
					} else {
						v126 = v123;
						break 'b16;
					}
				}
				(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v126)[last(&v97)] as u32));
				(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34809cae58e15b2f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v68: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v304: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v276: bool;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v30 = 0i64;
	v31 = (((a3 as u64)) as *const u64).read_unaligned();
	v33 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v34 = a4.wrapping_add(324u64);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	v39 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v35 as u32), a5), splat(0u32 as u32))));
	v42 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v39), 1);
	v44 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v42));
	v49 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v46), 1);
	v50 = add_r(v49, splat(24u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = fla(cx.fp as u64 + 8704, 280);
	v55 = fla(cx.fp as u64 + 17664, 280);
	i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, a0, a1, a2, a4, a5, a3);
	v57 = fla(cx.fp as u64 + 46592, 280);
	cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
	cpy(at((cx.fp as u64 + 8704), iota(0), 280), at((cx.fp as u64 + 17664), iota(0), 280), &v5, 280);
	(v61, v62, v63, v64, v65) = (v5, splat(0u32 as u32), v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v66 = any(&v61);
			if v66 {
				v72 = clt_r(v62, v53);
				v73 = and_r(v61, v72);
				v74 = any(&v73);
				if v74 {
					'b11: {
						v77 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v73, splat64(a1 as u64), v42, v62);
						v79 = add64(splat64(a1 as u64), cat_w(v77, R([vdupq_n_u32(0); 1])));
						v80 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v73, v77), 1);
						v81 = ceq_r(v80, splat(6u32 as u32));
						v84 = orr_r(v81, ceq_r(v80, splat(8u32 as u32)));
						v85 = and_r(v73, v84);
						v86 = orr_r(v63, v85);
						v87 = bic_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v91 = add_r(v77, splat(24u32 as u32));
								v93 = add64(splat64(a1 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
								v94 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v87, v91), 1);
								v95 = ceq_r(v94, splat(4294967295u32 as u32));
								v96 = v95;
								v97 = bic_r(v87, v96);
								v98 = any(&v97);
								if v98 {
									v104 = add_r(v77, splat(12u32 as u32));
									v107 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v97, v104), 1);
									v110 = bsl_r(v97, cne_r(and_r(v107, splat(255u32 as u32)), splat(255u32 as u32)), v95);
									v113 = v110;
									break 'b12;
								} else {
									v113 = v95;
									break 'b12;
								}
							}
							'b17: {
								v114 = v113;
								v115 = bic_r(v87, v114);
								v116 = any(&v115);
								if v116 {
									v118 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v77), 1);
									v120 = bsl_r(v115, ceq_r(v118, splat(7u32 as u32)), v113);
									v123 = v120;
									break 'b17;
								} else {
									v123 = v113;
									break 'b17;
								}
							}
							v124 = v123;
							v125 = and_r(v87, v124);
							v126 = bic_r(v87, v125);
							v127 = any(&v126);
							if v127 {
								'b22: {
									v129 = add_r(v77, splat(4u32 as u32));
									v132 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v129), 1);
									v133 = i6b8ec8c2ae574416(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v126, splat64(a2 as u64), v132);
									v134 = ceq_r(v133, splat(4294967295u32 as u32));
									v135 = v134;
									v136 = bic_r(v126, v135);
									v137 = any(&v136);
									if v137 {
										v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v133), splat(4u32 as u32))));
										v146 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v136, v143), 1);
										v148 = bsl_r(v136, ceq_r(v146, splat(4294967295u32 as u32)), v134);
										v151 = v148;
										break 'b22;
									} else {
										v151 = v134;
										break 'b22;
									}
								}
								'b25: {
									v152 = v151;
									v153 = bic_r(v126, v152);
									v154 = any(&v153);
									if v154 {
										v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v133), splat(4u32 as u32))));
										v162 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v153, v159), 1);
										v164 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v167 = add_r(add_r(splat(v164 as u32), mul_r(splat(128u32 as u32), v162)), splat(8u32 as u32));
										v170 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v153, v167), 1);
										v173 = bsl_r(v153, ceq_r(cne_r(v170, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v151);
										v176 = v173;
										break 'b25;
									} else {
										v176 = v151;
										break 'b25;
									}
								}
								v177 = v176;
								v178 = and_r(v126, v177);
								v179 = orr_r(v125, v178);
								v180 = bic_r(v126, v86);
								v181 = bic_r(v180, v179);
								v182 = any(&v181);
								if v182 {
									'b30: {
										v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v91), 1);
										v185 = add_r(splat(4u32 as u32), v184);
										v186 = (((v34 as u64)) as *const u32).read_unaligned();
										v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), a5), v185)));
										v193 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v181, v190), 1);
										v194 = add_r(v77, splat(12u32 as u32));
										v196 = add64(splat64(a1 as u64), cat_w(v194, R([vdupq_n_u32(0); 1])));
										v197 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v194), 1);
										v201 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v197.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
										v202 = and_r(v181, v201);
										v203 = bic_r(v181, v201);
										v204 = any(&v202);
										if v204 {
											v207 = ia0e9106bc339e06e(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v202, splat64(a2 as u64), splat64(a3 as u64), v133);
											v210 = v207;
											break 'b30;
										} else {
											v210 = splat(v17 as u32);
											break 'b30;
										}
									}
									'b33: {
										v211 = bsl_r(v203, splat(4294967295u32 as u32), v210);
										v212 = ceq_r(v211, splat(4294967295u32 as u32));
										v215 = and_r(v212, cne_r(and_r(v193, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v216 = v215;
										v217 = and_r(v181, v216);
										v218 = any(&v217);
										if v218 {
											v220 = i6ac9c18fc89a700a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v217, splat64(a2 as u64), splat64(a3 as u64), v133);
											v222 = bsl_r(v217, cne_r(v220, splat(4294967295u32 as u32)), v215);
											v225 = v222;
											break 'b33;
										} else {
											v225 = v215;
											break 'b33;
										}
									}
									'b36: {
										v226 = v225;
										v227 = and_r(v181, v226);
										v228 = bic_r(v181, v226);
										v229 = any(&v227);
										if v229 {
											v231 = i6ac9c18fc89a700a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v227, splat64(a2 as u64), splat64(a3 as u64), v133);
											v232 = i6ac9c18fc89a700a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v227, splat64(a2 as u64), splat64(a3 as u64), v133);
											v233 = add_r(splat(v33 as u32), v232);
											v237 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v227, v233), 4);
											v238 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, a0, v237);
											v240 = lda_u32(add64(v238, splat64(344u64 as u64)), v227);
											v242 = ia8ec64c0e5ff0367(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v227, a0, a3, v231, v193, sub_r(v240, splat(1u32 as u32)));
											v243 = bsl_w(v227, v242, v64);
											v246 = v243;
											break 'b36;
										} else {
											v246 = v64;
											break 'b36;
										}
									}
									'b41: {
										v247 = any(&v228);
										if v247 {
											'b42: {
												v250 = cne_r(v211, splat(4294967295u32 as u32));
												v251 = and_r(v228, v250);
												v252 = bic_r(v228, v250);
												v253 = any(&v251);
												if v253 {
													v262 = add_r(splat(v33 as u32), v211);
													v266 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v251, v262), 4);
													v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v251, a0, v266);
													v269 = lda_u32(add64(v267, splat64(344u64 as u64)), v251);
													v271 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v251, v267, v193, sub_r(v269, splat(1u32 as u32)));
													v272 = bsl_w(v251, v271, v246);
													v275 = v272;
													break 'b42;
												} else {
													v275 = v246;
													break 'b42;
												}
											}
											v276 = any(&v252);
											if v276 {
												v278 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v194), 1);
												v280 = and_r(R(core::array::from_fn(|r| vshlq_u32(v278.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
												v281 = (((v34 as u64)) as *const u32).read_unaligned();
												v285 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v281 as u32), a5), splat(2u32 as u32))));
												v288 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v252, v285), 1);
												v290 = i9c37ce229ae3294f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v252, v54, v133, v280, v288);
												v294 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v133), splat(1u32 as u32))));
												v297 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v252, v294), 1);
												v299 = iab75c14131cc0640(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v252, a0, v290, v193, sub_r(v297, splat(1u32 as u32)));
												v300 = bsl_w(v252, v299, v275);
												v256 = v300;
												break 'b41;
											} else {
												v256 = v275;
												break 'b41;
											}
										} else {
											v256 = v246;
											break 'b41;
										}
									}
									v258 = lt64s(v65, v256);
									v259 = and_r(v181, v258);
									v260 = bsl_w(v259, v256, v65);
									(v101, v102) = (v256, v260);
									break 'b11;
								} else {
									(v101, v102) = (v64, v65);
									break 'b11;
								}
							} else {
								(v101, v102) = (v64, v65);
								break 'b11;
							}
						} else {
							(v101, v102) = (v64, v65);
							break 'b11;
						}
					}
					if v88 {
						v304 = bsl_r(v87, add_r(v62, splat(1u32 as u32)), v62);
						(v61, v62, v63, v64, v65) = (v87, v304, v86, v101, v102);
						continue 'l1;
					} else {
						v68 = v102;
						break 'b6;
					}
				} else {
					v68 = v65;
					break 'b6;
				}
			} else {
				v68 = v65;
				break 'b6;
			}
		}
		return add64(v68, splat64((1i64 as i64) as u64));
	}
}

/// `k0_index_for`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34998fc7a8e75290(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `row_blob`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i349b6d060f6889fc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: bool;
	let mut v24: u32;
	let mut v22: R<1>;
	v0 = k;
	v12 = 0u32;
	'l1: loop {
		'b6: {
			v13 = fla(cx.fp as u64 + 6912, 32);
			v15 = ((v12 as u64)).wrapping_mul(8u64);
			v16 = add64(v13, splat64(v15 as u64));
			v18 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a2 as u64), a3, splat(a4.wrapping_add(v12) as u32));
			{ let i = words1(iota(0)); stj_u64(v0, v18, |j| (((cx.fp as u64 + 6912).wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v20 = any(&v0);
			if v20 {
				v24 = v12.wrapping_add(1u32);
				if v20 {
					if ((v24 < 4u32)) {
						v12 = v24;
						continue 'l1;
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
		v22 = i10c3fe55207c5acb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a0 as u64), splat(a1 as u32), v13, splat64(a5 as u64));
		return v22;
	}
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34cd1250426facc6(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 768, 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla(cx.fp as u64 + 1024, 4);
						v35 = i1e6568adbd46ef59(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = idbf3e85682892b29(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34cfba2b964a0ef6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
							(v49, v50, v51, v52) = (v37, splat(0u32 as u32), v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(v50, v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, mul_r(splat(4u32 as u32), v50));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 1]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 1]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 1]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v123 = bsl_r(v94, add_r(v50, splat(1u32 as u32)), v50);
												(v49, v50, v51, v52) = (v94, v123, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = id053be7395c81d06(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34eb94a7566d7fc3(cx: Cx) {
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
	i047dda197da9243b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `by_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3502769e8a05b7bb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v62: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 0, 104);
			cpy(at((cx.fp as u64 + 0), iota(0), 104), l64(a0), &v0, 104);
			(v23, v24, v25, v26) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v23);
					if v27 {
						v35 = fla(cx.fp as u64 + 96, 104);
						v36 = ld_u32(((cx.fp as u64 + 96)) as *const u8, iota(0), 104);
						v38 = clt_r(v24, v36);
						v39 = and_r(v23, v38);
						v40 = any(&v39);
						if v40 {
							v43 = add64(v16, splat64(80u64 as u64));
							v46 = add64(v43, mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v47 = lda_u32(v46, v39);
							v48 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a1, v47);
							v49 = lda_u32(v46, v39);
							v50 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a2, v49);
							v52 = ne64(v48, v50);
							v53 = and_r(v39, v52);
							v55 = bsl_r(v53, lt64s(v48, v50), v25);
							v56 = orr_r(v26, v53);
							v57 = bic_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v29, v30) = (v56, v55);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v0, v29);
				v33 = bsl_r(v31, clt_r(a1, a2), v30);
				v21 = v33;
				break 'b4;
			}
		} else {
			v19 = i4df9810d5c93f8d9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35049404544be243(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = i6a5eab62460b3608(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3518c399d4ce101d(cx: Cx) {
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
	ib0067cdcee5b34fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i351b9bfe48293279(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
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
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v95: R<1>;
	v3 = k;
	v17 = (l64(a0)[first(&v3)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v3, v19);
	v21 = (l64(a1)[first(&v3)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v3, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v3)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v3, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(220u64 as u64));
		v34 = lda_u32(v33, v3);
		v35 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = add64(a0, splat64(184u64 as u64));
		v37 = lda_u64(v36, v3);
		v38 = i3ff617d9c05fe47c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v37, v35);
		v39 = lda_u32(v33, v3);
		v42 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v39, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v46, v47) = (v3, splat(1u32 as u32));
		'l3: loop {
			'b8: {
				v48 = any(&v46);
				if v48 {
					v71 = clt_r(v47, v42);
					v72 = and_r(v46, v71);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, mul_r(v47, splat(2u32 as u32)), v47);
						(v46, v47) = (v72, v77);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v50 = add64(a2, splat64(232u64 as u64));
				v51 = lda_u64(v36, v3);
				v52 = lda_u32(v33, v3);
				v54 = if08a624a297e5497(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v50, v51, v38, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v52); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
				v55 = if56775f03da66d59(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, 0u32, v54);
				v56 = lda_u64(v36, v3);
				v57 = mul_r(v35, v47);
				v59 = lo::<1, 2>(shr64(v54, (32u64 as u32) % 64));
				v63 = i6ddf24de39a535d5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v56, v47, add_r(v57, and_r(v59, sub_r(v47, splat(1u32 as u32)))));
				v64 = lo::<1, 2>(v55);
				v66 = cne_r(v64, splat(0u32 as u32));
				v67 = and_r(v3, v66);
				v68 = any(&v67);
				if v68 {
					{ let a = l64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1])))); let xs = words1(v64); let ys = [0; 8]; let b = bits(&v67); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b11;
				} else {
					break 'b11;
				}
			}
			v86 = lo::<1, 2>(shr64(v55, (32u64 as u32) % 64));
			v88 = cne_r(v86, splat(0u32 as u32));
			v89 = and_r(v3, v88);
			v90 = any(&v89);
			if v90 {
				{ let a = l64(add64(add64(a1, cat_w(v63, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v86); let ys = [0; 8]; let b = bits(&v89); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	} else {
		i2caa48f756c0bc95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, v21, v26, a3);
		return ;
	}
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i356d0e1a0053e036(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i357aef6ba57f9226(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v40: u32;
	let mut v44: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v185: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v190: u32;
	let mut v194: bool;
	let mut v200: u32;
	let mut v201: u32;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v208: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v273: R<2>;
	let mut v278: R<1>;
	let mut v279: u32;
	let mut v276: R<2>;
	let mut v312: R<1>;
	let mut v313: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v271: R<1>;
	let mut v294: R<1>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v303: R<2>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: bool;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v432: u32;
	let mut v434: u32;
	let mut v435: R<1>;
	let mut v440: R<1>;
	let mut v444: u32;
	let mut v446: u32;
	let mut v447: R<1>;
	let mut v452: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v461: u32;
	let mut v462: u32;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v358: R<1>;
	let mut v359: u32;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v413: u32;
	let mut v388: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v397: R<2>;
	let mut v401: u32;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v404: u32;
	let mut v405: u32;
	let mut v408: u64;
	let mut v409: u32;
	let mut v411: u32;
	let mut v424: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v55 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v95 = (cx.fp as u64 + 60416);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v98);
			v106 = v13.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v14.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v16.wrapping_add(v115);
			v117 = v17.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v44.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v165 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v165);
				v167 = (cx.fp as u64 + 43520);
				{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v167 as u64) as *mut u8, 176); }
				v169 = (((v109 as u64)) as *const u64).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v11, v167, ((v169 as u32)));
				v173 = (((v106.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v173);
				v176 = (((v171.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v181 = v166.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v177)) as u64)));
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v185 = 420u32.wrapping_add(4u32.wrapping_mul(v177.wrapping_add(1u32)));
				if ((v182 > 0u32)) {
					v190 = v182;
					break 'b28;
				} else {
					v190 = 1u32;
					break 'b28;
				}
			}
			v194 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v117, 2u32, ((v185.wrapping_add(44u32.wrapping_mul(v190)) as u64)));
			if ((!v194)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v118)) {
						(v200, v201) = (0u32, 0u32);
						'l33: loop {
							v206 = (((v166.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v200)) as u64))) as u64)) as *const u32).read_unaligned();
							v207 = v201.wrapping_add(v206);
							v208 = v200.wrapping_add(1u32);
							if ((v208 < v118)) {
								(v200, v201) = (v208, v207);
								continue 'l33;
							} else {
								v211 = v207;
								break 'b34;
							}
						}
					} else {
						v211 = 0u32;
						break 'b34;
					}
				}
				v212 = fla(cx.fp as u64 + 30720, 168);
				v213 = fla(cx.fp as u64 + 36096, 168);
				i080f571df81951bf(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v171, v174, v118);
				v215 = fla(cx.fp as u64 + 55296, 168);
				cpy(at((cx.fp as u64 + 36096), iota(0), 168), at((cx.fp as u64 + 55296), iota(0), 168), &v11, 168);
				cpy(at((cx.fp as u64 + 30720), iota(0), 168), at((cx.fp as u64 + 36096), iota(0), 168), &v11, 168);
				v218 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v171, v118);
				if ((0u32 < v218)) {
					(v225, v226) = (0u32, v211);
					'l39: loop {
						'b44: {
							v227 = add_r(splat(v225 as u32), v90);
							v228 = clt_r(v227, splat(v218 as u32));
							v229 = v228;
							v230 = any(&v229);
							if v230 {
								'b45: {
									v234 = cne_r(v227, splat(0u32 as u32));
									v235 = v234;
									v236 = and_r(v229, v235);
									v237 = any(&v236);
									if v237 {
										v250 = add64(v212, splat64(8u64 as u64));
										v251 = ld_u64(((cx.fp as u64 + 30720).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v252 = (((cx.fp as u64 + 30720).wrapping_add(8u64).wrapping_add(first(&v236) as u64 * 168)) as *const u64).read_unaligned();
										v253 = add64(v212, splat64(32u64 as u64));
										v254 = ld_u64(((cx.fp as u64 + 30720).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v255 = (((cx.fp as u64 + 30720).wrapping_add(8u64).wrapping_add(first(&v236) as u64 * 168)) as *const u64).read_unaligned();
										v256 = i0d1c81eb96489b4e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v236, splat64(v252 as u64), v253, splat64(v255 as u64), v227);
										v258 = bsl_r(v236, ceq_r(v256, splat(0u32 as u32)), v234);
										v261 = v258;
										break 'b45;
									} else {
										v261 = v234;
										break 'b45;
									}
								}
								'b52: {
									v262 = v261;
									v263 = and_r(v229, v262);
									v264 = any(&v263);
									if v264 {
										v266 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v263, v212, v227);
										v267 = bsl_r(v263, v266, v261);
										v270 = v267;
										break 'b52;
									} else {
										v270 = v261;
										break 'b52;
									}
								}
								v271 = bsl_r(v229, v270, v228);
								v240 = v271;
								break 'b44;
							} else {
								v240 = v228;
								break 'b44;
							}
						}
						'b57: {
							v241 = fla(cx.fp as u64 + 42496, 8);
							v242 = v240;
							v243 = bic_r(v11, v242);
							v244 = bsl_r(v243, splat(0u32 as u32), splat(1u32 as u32));
							v245 = and_r(v90, splat(7));
							v246 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
							v247 = v91.checked_div(8u32).unwrap_or(0);
							if ((v247 <= 1u32)) {
								v273 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
								(v278, v279) = (v244, 1u32);
								'l50: loop {
									v280 = { let v = words1(v278); let l = words1(splat(v279 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v281 = iota(cx.lid0 % 32);
									v283 = cge_r(v281, splat(v279 as u32));
									v284 = bic_r(v11, v283);
									v285 = bsl_r(v284, v278, v280);
									v287 = cge_r(v245, splat(v279 as u32));
									v289 = bsl_r(v287, add_r(v278, v285), v278);
									v290 = v279.wrapping_shl(1u32 as u32);
									if ((v290 < 8u32)) {
										(v278, v279) = (v289, v290);
										continue 'l50;
									} else {
										v294 = { let v = words1(v289); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v294; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
										v296 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v289, v244), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v299 = fla(cx.fp as u64 + 45316, 8);
										v300 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v301 = (((cx.fp as u64 + 45568).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v301 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v303 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										break 'b57;
									}
								}
							} else {
								v276 = fla(cx.fp as u64 + 45568, 4);
								(v312, v313) = (v244, 1u32);
								'l51: loop {
									v314 = { let v = words1(v312); let l = words1(splat(v313 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v315 = iota(cx.lid0 % 32);
									v317 = cge_r(v315, splat(v313 as u32));
									v318 = bic_r(v11, v317);
									v319 = bsl_r(v318, v312, v314);
									v321 = cge_r(v245, splat(v313 as u32));
									v323 = bsl_r(v321, add_r(v312, v319), v312);
									v324 = v313.wrapping_shl(1u32 as u32);
									if ((v324 < 8u32)) {
										(v312, v313) = (v323, v324);
										continue 'l51;
									} else {
										'b62: {
											{ let v: R<1> = v323; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
											v330 = ceq_r(v245, splat(7u32 as u32));
											v331 = any(&v330);
											if v331 {
												v335 = add64(splat64(v44 as u64), mul64(cat_w(v246, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v336 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
												{ let i = words1(v246); stj_u32(v330, v336, |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										'b76: {
											if ((v247 <= 8u32)) {
												v344 = clt_r(v245, splat(v247 as u32));
												v345 = bic_r(v11, v344);
												v349 = ld_u32(base_on(&v344, 0u64.wrapping_add((v44 as u64))), ix_on(v344, v245), 4);
												v350 = bsl_r(v345, splat(0u32 as u32), v349);
												(v358, v359) = (v350, 1u32);
												'l68: loop {
													v360 = { let v = words1(v358); let l = words1(splat(v359 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v362 = cge_r(v315, splat(v359 as u32));
													v363 = bic_r(v11, v362);
													v364 = bsl_r(v363, v358, v360);
													v366 = cge_r(v245, splat(v359 as u32));
													v368 = bsl_r(v366, add_r(v358, v364), v358);
													v369 = v359.wrapping_shl(1u32 as u32);
													if ((v369 < 8u32)) {
														(v358, v359) = (v368, v369);
														continue 'l68;
													} else {
														v373 = fla(cx.fp as u64 + 45312, 8);
														v374 = sub_r(v368, v350);
														v376 = { let v = words1(v374); let l = words1(and_r(v246, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v377 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v376, v377), v244), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v381 = fla(cx.fp as u64 + 45316, 8);
														v382 = { let v = words1(v368); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v382, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b76;
													}
												}
											} else {
												'b75: {
													if v121 {
														'b79: {
															if v121 {
																if ((0u32 < v247)) {
																	(v404, v405) = (0u32, 0u32);
																	'l80: loop {
																		v408 = v44.wrapping_add((((v404 as u64)).wrapping_mul(4u64)));
																		v409 = (((v408 as u64)) as *const u32).read_unaligned();
																		(((v408 as u64)) as *mut u32).write_unaligned(v405);
																		v411 = v405.wrapping_add(v409);
																		if v121 {
																			v424 = v404.wrapping_add(1u32);
																			if v121 {
																				if ((v424 < v247)) {
																					(v404, v405) = (v424, v411);
																					continue 'l80;
																				} else {
																					v413 = v411;
																					break 'b79;
																				}
																			} else {
																				v413 = v411;
																				break 'b79;
																			}
																		} else {
																			v413 = v411;
																			break 'b79;
																		}
																	}
																} else {
																	v413 = 0u32;
																	break 'b79;
																}
															} else {
																v413 = 0u32;
																break 'b79;
															}
														}
														(((v44.wrapping_add((((v247 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v413);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v388 = fla(cx.fp as u64 + 45312, 8);
												v392 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, v246, 4);
												v393 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v392, v393), v244), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v397 = fla(cx.fp as u64 + 45316, 8);
												v401 = (((v44.wrapping_add((((v247 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v401 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b76;
											}
										}
										v354 = fla(cx.fp as u64 + 45312, 8);
										v355 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										break 'b57;
									}
								}
							}
						}
						'b63: {
							v306 = fla(cx.fp as u64 + 46592, 8);
							v307 = fla(cx.fp as u64 + 42752, 8);
							cpy(at((cx.fp as u64 + 42752), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
							cpy(at((cx.fp as u64 + 42496), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v11, 8);
							v310 = any(&v242);
							if v310 {
								v432 = (((v181 as u64)) as *const u32).read_unaligned();
								v434 = v185.wrapping_add(36u32.wrapping_mul(v432));
								v435 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v440 = add_r(splat(v434 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v226 as u32), v435)), splat(0u32 as u32))));
								{ let i = words1(v440); stj_u32(v242, splat(v118 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v444 = (((v181 as u64)) as *const u32).read_unaligned();
								v446 = v185.wrapping_add(36u32.wrapping_mul(v444));
								v447 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v452 = add_r(splat(v446 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v226 as u32), v447)), splat(1u32 as u32))));
								{ let i = words1(v452); stj_u32(v242, v227, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b63;
							} else {
								break 'b63;
							}
						}
						v458 = fla(cx.fp as u64 + 42500, 8);
						v459 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v460 = (((cx.fp as u64 + 42500).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
						v461 = v226.wrapping_add(v460);
						v462 = v225.wrapping_add(v91);
						if ((v462 < v218)) {
							(v225, v226) = (v462, v461);
							continue 'l39;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `wv_wave`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35d5aa60148313fb(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v12: u32;
	let mut v16: u32;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v12 = (((a0.wrapping_add(((v7.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(((v12.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35f77029ed31f28c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64 + 7936);
	v47 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64 + 47104);
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 176); }
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v46 as u64) as *mut u8, 176); }
	v52 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(8u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla(cx.fp as u64 + 19968, 144);
			v106 = fla(cx.fp as u64 + 24576, 144);
			ic3bf94733f23b89a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v93, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla(cx.fp as u64 + 20096, 144);
			v115 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
			v116 = i938172af81e7d368(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = i782668641e8b231d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla(cx.fp as u64 + 20076, 144);
			v119 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64 + 20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words1(v116)[first(&v93)] as u32);
			v122 = (words1(v117)[first(&v93)] as u32);
			v123 = (((cx.fp as u64 + 20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			if86a460cdebdf515(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

