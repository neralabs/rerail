//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_open`, called.
pub(super) unsafe fn iced0457960ad8bac(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v12: R<2>;
	let mut v41: u64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v147: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v181: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v286: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v292: bool;
	let mut v288: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v305: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v540: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v323: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v385: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v392: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v524: u32;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v424: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v432: R<2>;
	let mut v449: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v458: u64;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v468: u32;
	let mut v473: R<2>;
	let mut v479: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v484: R<2>;
	let mut v485: u32;
	let mut v486: R<4>;
	let mut v521: u32;
	let mut v487: bool;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v489: R<4>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v490: R<4>;
	let mut v497: R<2>;
	let mut v501: R<2>;
	let mut v518: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((cx.fp as u64).wrapping_add(512), 80);
		v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v12) & 7] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v12, v56);
		v58 = any(&v57);
		if v58 {
			i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
			v61 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		} else {
			i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v54, a1);
			v65 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
	v70 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v12, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v12, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v12, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v12, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v12, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(352u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v12, v112);
	v114 = bic_r(v12, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<2, 4>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v41 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(344u64 as u64));
						v172 = v159;
						sta_u64(v170, v164, mul64(shr64(add64(add64(v172, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v181 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v164, a0, 0u32);
						v194 = lda_u32(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v181, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 2])))), v164);
						sta_u32(v93, v164, v194);
						sta_u32(v95, v164, splat(0u32 as u32));
						v197 = orr_r(v163, v164);
						v131 = v197;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v200 = lda_u32(v102, v132);
				v201 = cne_r(v200, splat(0u32 as u32));
				v202 = v201;
				v203 = and_r(v132, v202);
				v204 = any(&v203);
				if v204 {
					v207 = i1c5c13df9de20d34(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v203, a0, a1);
					v209 = bsl_r(v203, ceq_r(v207, R([vdupq_n_u32(0); 2])), v201);
					v212 = v209;
					break 'b20;
				} else {
					v212 = v201;
					break 'b20;
				}
			}
			'b23: {
				v213 = v212;
				v214 = and_r(v132, v213);
				v215 = any(&v214);
				if v215 {
					v217 = lda_u32(v93, v214);
					sta_u32(v95, v214, v217);
					v219 = orr_r(v131, v214);
					v222 = v219;
					break 'b23;
				} else {
					v222 = v131;
					break 'b23;
				}
			}
			v223 = bic_r(v132, v222);
			v224 = any(&v223);
			if v224 {
				v226 = iff3313cf48cb76d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v223, a0, v52);
				v227 = v226;
				v228 = and_r(v223, v227);
				v229 = orr_r(v222, v228);
				v230 = bic_r(v223, v229);
				v231 = any(&v230);
				if v231 {
					v234 = lda_u32(v102, v230);
					v236 = ceq_r(v234, splat(0u32 as u32));
					v237 = and_r(v230, v236);
					v238 = orr_r(v229, v237);
					v239 = bic_r(v230, v238);
					v240 = any(&v239);
					if v240 {
						(v245, v246) = (v239, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v247 = any(&v245);
								if v247 {
									'b36: {
										v249 = lda_u32(v102, v245);
										v250 = clt_r(v246, v249);
										v252 = and_r(v250, clt_r(v246, v84));
										v253 = v252;
										v254 = and_r(v245, v253);
										v255 = any(&v254);
										if v255 {
											v260 = lda_u8(add64(v72, cat_w(v246, R([vdupq_n_u32(0); 2]))), v254);
											v261 = v260;
											v263 = lda_u64(add64(a0, splat64(280u64 as u64)), v254);
											v270 = bsl_r(v254, ceq_r(v261, and_r((lo::<2, 4>(shrv64(v263, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v246), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v252);
											v273 = v270;
											break 'b36;
										} else {
											v273 = v252;
											break 'b36;
										}
									}
									v274 = v273;
									v275 = and_r(v245, v274);
									v276 = any(&v275);
									if v276 {
										v279 = bsl_r(v275, add_r(v246, splat(1u32 as u32)), v246);
										v280 = bic_r(v275, v238);
										(v245, v246) = (v280, v279);
										continue 'l30;
									} else {
										(v283, v284, v285) = (v239, 0u32, v238);
										break 'b35;
									}
								} else {
									(v283, v284, v285) = (v239, 0u32, v238);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v286 = any(&v283);
									if v286 {
										'b44: {
											v292 = (v284 < 2u32);
											if v292 {
												v295 = lda_u32(v102, v283);
												v297 = bsl_r(v283, clt_r(v246, v295), splat(if v292 { u32::MAX } else { 0 }));
												v300 = v297;
												break 'b44;
											} else {
												v300 = splat(if v292 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v301 = v300;
										v302 = and_r(v283, v301);
										v303 = any(&v302);
										if v303 {
											'b54: {
												v305 = (v284 == 1u32);
												if v305 {
													v308 = lda_u32(v102, v302);
													v310 = bsl_r(v302, ceq_r(v308, splat(1u32 as u32)), splat(if v305 { u32::MAX } else { 0 }));
													v313 = v310;
													break 'b54;
												} else {
													v313 = splat(if v305 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v315 = and_r(v313, ne64(v74, splat64(0u64 as u64)));
												v318 = and_r(v315, cne_r(v76, splat(2u32 as u32)));
												v319 = and_r(v302, v318);
												v320 = any(&v319);
												if v320 {
													v323 = lda_u64(add64(a0, splat64(280u64 as u64)), v319);
													v327 = id0b7c3071b283b24(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v319, v74, and_r((lo::<2, 4>(shr64(v323, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v329 = ne64(v327, splat64(0u64 as u64));
													v330 = and_r(v319, v329);
													v331 = any(&v330);
													if v331 {
														'b69: {
															v338 = fla((cx.fp as u64).wrapping_add(6400), 8);
															v339 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, a0, 0u32);
															v340 = fla((cx.fp as u64).wrapping_add(6656), 8);
															v341 = (l64(v327)[first(&v330) & 7] as u64);
															v343 = eq64(v327, splat64(v341 as u64));
															v344 = bic_r(v330, v343);
															v345 = any(&v344);
															if v345 {
																i9068ca621a4b61de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v327, v339);
																v349 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															} else {
																iea66201b4a70aec3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v341, v339);
																v353 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v330, 8);
														sta_u32(v97, v330, splat(5u32 as u32));
														v358 = add64(a0, splat64(340u64 as u64));
														v360 = add64(v327, splat64(136u64 as u64));
														v362 = sub64(v360, v74);
														sta_u32(v358, v330, (lo::<2, 4>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
														v366 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
														sta_u32(v93, v330, v366);
														v368 = fla((cx.fp as u64).wrapping_add(6404), 8);
														v369 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
														sta_u32(v95, v330, v369);
														v371 = orr_r(v285, v330);
														v334 = v371;
														break 'b64;
													} else {
														v334 = v285;
														break 'b64;
													}
												} else {
													v334 = v285;
													break 'b64;
												}
											}
											'b71: {
												v335 = bic_r(v302, v334);
												v336 = any(&v335);
												if v336 {
													v373 = fla((cx.fp as u64).wrapping_add(8704), 80);
													cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v335, 80);
													v375 = fla((cx.fp as u64).wrapping_add(8768), 80);
													v376 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v377 = v376;
													v378 = bic_r(v335, v377);
													v379 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
													v381 = lda_u32(add64(v379, splat64(36u64 as u64)), v378);
													v382 = bsl_r(v378, v381, splat(0u32 as u32));
													(v389, v390, v391) = (v335, 0u32, v334);
													'l70: loop {
														v392 = any(&v389);
														if v392 {
															v395 = clt_r(splat(v390 as u32), v382);
															v396 = and_r(v389, v395);
															v397 = any(&v396);
															if v397 {
																'b80: {
																	v400 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v52, v390);
																	v402 = lda_u32(add64(v400, splat64(0u64 as u64)), v396);
																	v404 = lda_u32(add64(v400, splat64(4u64 as u64)), v396);
																	v405 = (v284 == 0u32);
																	if v405 {
																		v408 = ceq_r(v404, splat(2u32 as u32));
																		v409 = v408;
																		v410 = and_r(v396, v409);
																		v411 = lda_u32(v102, v410);
																		v414 = and_r(and_r(v408, cge_r(v402, v411)), splat(1));
																		v424 = v414;
																		break 'b80;
																	} else {
																		v416 = ceq_r(v404, splat(0u32 as u32));
																		v417 = v416;
																		v418 = and_r(v396, v417);
																		v419 = lda_u32(v102, v418);
																		v422 = and_r(and_r(v416, ceq_r(v402, v419)), splat(1));
																		v424 = v422;
																		break 'b80;
																	}
																}
																v425 = cne_r(v424, R([vdupq_n_u32(0); 2]));
																(v427, v428, v429) = (v396, 0u32, v425);
																'l81: loop {
																	'b86: {
																		v430 = any(&v427);
																		if v430 {
																			v441 = lda_u32(v102, v427);
																			v444 = and_r(clt_r(splat(v428 as u32), v441), v429);
																			v445 = and_r(v427, v444);
																			v446 = any(&v445);
																			if v446 {
																				v449 = add64(v400, splat64(8u64 as u64));
																				v453 = lda_u16(add64(v449, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v445);
																				v454 = v453;
																				v456 = lda_u64(add64(a0, splat64(280u64 as u64)), v445);
																				v458 = (4u32.wrapping_mul(v428) as u64);
																				v463 = bsl_r(v445, ceq_r(v454, and_r((lo::<2, 4>(shr64(v456, (v458 as u32) % 64))), splat(15u32 as u32))), v429);
																				v464 = bic_r(v445, v391);
																				v465 = any(&v464);
																				if v465 {
																					v468 = v428.wrapping_add(1u32);
																					(v427, v428, v429) = (v464, v468, v463);
																					continue 'l81;
																				} else {
																					v432 = v463;
																					break 'b86;
																				}
																			} else {
																				v432 = v429;
																				break 'b86;
																			}
																		} else {
																			v432 = v429;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v433 = bic_r(v396, v391);
																		v435 = ceq_r(v432, R([vdupq_n_u32(0); 2]));
																		v436 = and_r(v433, v435);
																		v437 = bic_r(v433, v436);
																		v438 = bic_r(v437, v391);
																		v439 = any(&v438);
																		if v439 {
																			if v405 {
																				sta_u32(v97, v438, splat(4u32 as u32));
																				i5de5673dfd639a59(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, a0, v400);
																				v479 = orr_r(v391, v438);
																				v473 = v479;
																				break 'b93;
																			} else {
																				if v439 {
																					(v484, v485, v486) = (v438, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v487 = any(&v484);
																							if v487 {
																								v503 = lda_u32(v102, v484);
																								v505 = clt_r(splat(v485 as u32), v503);
																								v506 = and_r(v484, v505);
																								v507 = any(&v506);
																								if v507 {
																									v510 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v485);
																									v512 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v70, 0u32, v486, v510);
																									v513 = bsl_w(v506, v512, v486);
																									v514 = bic_r(v506, v391);
																									v515 = any(&v514);
																									if v515 {
																										v518 = v485.wrapping_add(1u32);
																										(v484, v485, v486) = (v514, v518, v513);
																										continue 'l98;
																									} else {
																										v489 = v513;
																										break 'b103;
																									}
																								} else {
																									v489 = v486;
																									break 'b103;
																								}
																							} else {
																								v489 = v486;
																								break 'b103;
																							}
																						}
																						v490 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, v70, 0u32, v390, v489);
																						sta_u32(v97, v438, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v438, splat(v390 as u32));
																						sta_u32(v93, v438, (lo::<2, 4>(shr64(v490, (32u64 as u32) % 64))));
																						v497 = lda_u32(v93, v438);
																						sta_u32(v95, v438, add_r(v497, (lo::<2, 4>(v490))));
																						v501 = orr_r(v391, v438);
																						v473 = v501;
																						break 'b93;
																					}
																				} else {
																					v473 = v391;
																					break 'b93;
																				}
																			}
																		} else {
																			v473 = v391;
																			break 'b93;
																		}
																	}
																	v474 = bic_r(v396, v473);
																	v475 = any(&v474);
																	if v475 {
																		v521 = v390.wrapping_add(1u32);
																		(v389, v390, v391) = (v474, v521, v473);
																		continue 'l70;
																	} else {
																		v385 = v473;
																		break 'b71;
																	}
																}
															} else {
																v385 = v391;
																break 'b71;
															}
														} else {
															v385 = v391;
															break 'b71;
														}
													}
												} else {
													v385 = v334;
													break 'b71;
												}
											}
											v386 = bic_r(v302, v385);
											v387 = any(&v386);
											if v387 {
												v524 = v284.wrapping_add(1u32);
												(v283, v284, v285) = (v386, v524, v385);
												continue 'l35;
											} else {
												v288 = v385;
												break 'b43;
											}
										} else {
											v288 = v285;
											break 'b43;
										}
									} else {
										v288 = v285;
										break 'b43;
									}
								}
								v289 = bic_r(v239, v288);
								v290 = any(&v289);
								if v290 {
									v528 = ceq_r(v246, splat(0u32 as u32));
									v529 = and_r(v289, v528);
									v530 = orr_r(v288, v529);
									v531 = bic_r(v289, v530);
									v532 = any(&v531);
									if v532 {
										(v537, v538, v539) = (v531, v78, v80);
										'l53: loop {
											'b61: {
												v540 = any(&v537);
												if v540 {
													v548 = clt_r(v538, v539);
													v549 = and_r(v537, v548);
													v550 = any(&v549);
													if v550 {
														v554 = R(core::array::from_fn(|r| vshlq_u32(add_r(v538, v539).0[r], vdupq_n_s32(-1))));
														v555 = if7ed65f14906d945(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v549, a0, v52, v554, v246);
														v557 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v555.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v558 = and_r(v549, v557);
														v559 = bic_r(v549, v557);
														v561 = bsl_r(v558, add_r(v554, splat(1u32 as u32)), v538);
														v562 = bsl_r(v559, v554, v539);
														v563 = bic_r(v549, v530);
														(v537, v538, v539) = (v563, v561, v562);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v531, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v531, v246);
											sta_u32(v93, v531, v538);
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

/// `consolidate_encsum_items_inner`, called.
pub(super) unsafe fn icf1008c234c984dc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = if8ee440769bd1b61(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_joins`, called.
pub(super) unsafe fn icf240f3860324353(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	'b3: {
		v3 = k;
		v12 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v14 = lda_u64(add64(a1, splat64(24u64 as u64)), v3);
		v16 = lda_u64(add64(a1, splat64(32u64 as u64)), v3);
		v17 = i3d32ad99a5999e0c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, v14, v16, a2);
		v18 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, a0, v12, v17);
		v19 = fla((cx.fp as u64).wrapping_add(26368), 80);
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, a0, v18);
			v27 = fla((cx.fp as u64).wrapping_add(38400), 80);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v3, 80);
			break 'b3;
		} else {
			i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, v20, v18);
			v31 = fla((cx.fp as u64).wrapping_add(38400), 80);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v34 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, v19, v17, splat(4u32 as u32));
		v35 = lda_u64(a1, v3);
		v37 = lda_u32(add64(v35, splat64(436u64 as u64)), v3);
		v39 = ne64(v34, cat_w(v37, R([vdupq_n_u32(0); 2])));
		v40 = v39;
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			v46 = lda_u32(add64(v44, splat64(432u64 as u64)), v41);
			v49 = bsl_r(v41, ne64(v34, cat_w(v46, R([vdupq_n_u32(0); 2]))), v39);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v39;
			break 'b6;
		}
	}
	'b9: {
		v53 = v52;
		v54 = and_r(v3, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a1, v54);
			v59 = lda_u32(add64(v57, splat64(440u64 as u64)), v54);
			v62 = bsl_r(v54, ne64(v34, cat_w(v59, R([vdupq_n_u32(0); 2]))), v52);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v52;
			break 'b9;
		}
	}
	return v65;
}

/// `wave_retract_clear`'s chunk of every lane.
pub(super) unsafe fn icf2981338c2a4be1(cx: Cx) {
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
	ibb5a4d46942bd061(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encplan_items`'s chunk of every lane.
pub(super) unsafe fn icf764e7198c5121c(cx: Cx) {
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
	if9480dad07b12972(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn icfb76f1facbac77f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i7e52299cf35ec557(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `k0_walk`, called.
pub(super) unsafe fn icfb9efcc375235df(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v346: bool;
	let mut v766: R<4>;
	let mut v767: R<4>;
	let mut v768: R<2>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v373: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v441: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<4>;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v695: i64;
	let mut v697: R<4>;
	let mut v699: R<4>;
	let mut v704: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v709: R<2>;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v542: bool;
	let mut v719: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v720: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v557: i64;
	let mut v559: R<4>;
	let mut v561: R<4>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v678: i64;
	let mut v681: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v610: i64;
	let mut v612: R<4>;
	let mut v614: R<4>;
	let mut v619: R<2>;
	let mut v736: R<4>;
	let mut v737: i64;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v624: R<2>;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v753: u32;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v651: R<4>;
	let mut v652: i64;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v668: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v57 = ib15d60d8351f002f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v58 = v57;
		v59 = and_r(v1, v58);
		v60 = any(&v59);
		if v60 {
			v62 = ia35127f053dd8f45(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v59, a0, a1, a2, a3);
			(v65, v66) = (v59, v62);
			break 'b3;
		} else {
			(v65, v66) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v67 = bic_r(v1, v65);
		v68 = any(&v67);
		if v68 {
			'b9: {
				v70 = add64(a0, splat64(24u64 as u64));
				v71 = lda_u64(v70, v67);
				v72 = add64(a0, splat64(8u64 as u64));
				v73 = lda_u64(v72, v67);
				v74 = add64(a0, splat64(40u64 as u64));
				v75 = lda_u64(v72, v67);
				v76 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, v73, v74, v75, a2);
				v81 = lda_u32(add64(v71, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v67);
				v84 = cne_r(and_r(v81, splat(65535u32 as u32)), splat(21u32 as u32));
				v85 = and_r(v67, v84);
				v86 = any(&v85);
				if v86 {
					sta_u32(a3, v85, a2);
					v92 = bsl_r(v85, splat(4u32 as u32), v66);
					v93 = orr_r(v65, v85);
					(v96, v97) = (v93, v92);
					break 'b9;
				} else {
					(v96, v97) = (v65, v66);
					break 'b9;
				}
			}
			v98 = bic_r(v67, v96);
			v99 = any(&v98);
			if v99 {
				v101 = lda_u64(v72, v98);
				v102 = lda_u64(v72, v98);
				v103 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v98, v101, v74, v102, a2);
				(v106, v107, v108, v109) = (v98, v103, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v110 = any(&v106);
						if v110 {
							v120 = cne_r(v107, splat(4294967295u32 as u32));
							v121 = and_r(v106, v120);
							v122 = any(&v121);
							if v122 {
								v125 = lda_u64(v70, v121);
								v126 = lda_u64(v72, v121);
								v127 = lda_u64(v72, v121);
								v128 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v121, v126, v74, v127, v107);
								v133 = lda_u32(add64(v125, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v128)), R([vdupq_n_u32(0); 2]))), v121);
								v138 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v133, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v139 = and_r(v121, v138);
								v141 = ceq_r(v108, splat(0u32 as u32));
								v142 = bic_r(v139, v141);
								v144 = bsl_r(v139, bsl_r(v142, v109, v107), v109);
								v146 = bsl_r(v139, add_r(v108, splat(1u32 as u32)), v108);
								v147 = bic_r(v121, v96);
								v148 = any(&v147);
								if v148 {
									v151 = lda_u64(v72, v147);
									v152 = lda_u64(v72, v147);
									v153 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v151, v74, v152, v107);
									v154 = lda_u64(v72, v147);
									v155 = lda_u64(v72, v147);
									v156 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v147, v154, v74, v155, a2);
									v158 = clt_r(v153, v156);
									v159 = bic_r(v147, v158);
									v160 = bsl_r(v159, splat(4294967295u32 as u32), v153);
									(v106, v107, v108, v109) = (v147, v160, v146, v144);
									continue 'l12;
								} else {
									(v112, v113) = (v146, v144);
									break 'b17;
								}
							} else {
								(v112, v113) = (v108, v109);
								break 'b17;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b17;
						}
					}
					'b22: {
						v115 = cne_r(v112, splat(1u32 as u32));
						v116 = and_r(v98, v115);
						v117 = any(&v116);
						if v117 {
							sta_u32(a3, v116, a2);
							v164 = bsl_r(v116, splat(5u32 as u32), v97);
							v165 = orr_r(v96, v116);
							(v168, v169) = (v165, v164);
							break 'b22;
						} else {
							(v168, v169) = (v96, v97);
							break 'b22;
						}
					}
					v170 = bic_r(v98, v168);
					v171 = any(&v170);
					if v171 {
						'b27: {
							v173 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v170, a0, v113, 29u32);
							v175 = cne_r(v173, splat(4294967295u32 as u32));
							v176 = and_r(v170, v175);
							v177 = any(&v176);
							if v177 {
								sta_u32(a3, v176, v113);
								v181 = bsl_r(v176, splat(6u32 as u32), v169);
								v182 = orr_r(v168, v176);
								(v185, v186) = (v182, v181);
								break 'b27;
							} else {
								(v185, v186) = (v168, v169);
								break 'b27;
							}
						}
						v187 = bic_r(v170, v185);
						v188 = any(&v187);
						if v188 {
							'b32: {
								v190 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v187, a0, a2, 28u32);
								v192 = cne_r(v190, splat(4294967295u32 as u32));
								v193 = and_r(v187, v192);
								v194 = any(&v193);
								if v194 {
									sta_u32(a3, v193, a2);
									v198 = bsl_r(v193, splat(7u32 as u32), v186);
									v199 = orr_r(v185, v193);
									(v202, v203) = (v199, v198);
									break 'b32;
								} else {
									(v202, v203) = (v185, v186);
									break 'b32;
								}
							}
							v204 = bic_r(v187, v202);
							v205 = any(&v204);
							if v205 {
								v207 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v208 = i1f9708a8fe4b0241(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v204, a0, v113, v207, a3);
								v210 = cne_r(v208, splat(4294967295u32 as u32));
								v211 = and_r(v204, v210);
								v212 = bsl_r(v211, v208, v203);
								v213 = orr_r(v202, v211);
								v214 = bic_r(v204, v213);
								v215 = any(&v214);
								if v215 {
									'b39: {
										v218 = add64(a0, splat64(176u64 as u64));
										v219 = lda_u64(v218, v214);
										v220 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v221 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a1, 0u32, v219, v220, v221, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v223 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, a0, v113, 30u32);
										v225 = cne_r(v223, splat(4294967295u32 as u32));
										v226 = and_r(v214, v225);
										v227 = any(&v226);
										if v227 {
											v230 = i825295d24224000b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v226, a0, a1, a2, splat((-1i64 as i32) as u32), v223, a3);
											v232 = cne_r(v230, splat(4294967295u32 as u32));
											v233 = and_r(v226, v232);
											v234 = bsl_r(v233, v230, v212);
											v235 = orr_r(v213, v233);
											(v238, v239) = (v235, v234);
											break 'b39;
										} else {
											(v238, v239) = (v213, v212);
											break 'b39;
										}
									}
									v240 = bic_r(v214, v238);
									v241 = any(&v240);
									if v241 {
										v243 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v240, a0, a2, 27u32);
										v245 = ceq_r(v243, splat(4294967295u32 as u32));
										v246 = and_r(v240, v245);
										v247 = bsl_r(v246, splat(4294967295u32 as u32), v239);
										v248 = orr_r(v238, v246);
										v249 = bic_r(v240, v248);
										v250 = any(&v249);
										if v250 {
											'b46: {
												v253 = lda_u64(v70, v249);
												v254 = lda_u64(v72, v249);
												v255 = lda_u64(v72, v249);
												v256 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v249, v254, v74, v255, v243);
												v261 = lda_u32(add64(v253, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v256)), R([vdupq_n_u32(0); 2]))), v249);
												v264 = cne_r(and_r(v261, splat(65535u32 as u32)), splat(23u32 as u32));
												v265 = and_r(v249, v264);
												v266 = any(&v265);
												if v266 {
													sta_u32(a3, v265, v243);
													v270 = bsl_r(v265, splat(8u32 as u32), v247);
													v271 = orr_r(v248, v265);
													(v274, v275) = (v271, v270);
													break 'b46;
												} else {
													(v274, v275) = (v248, v247);
													break 'b46;
												}
											}
											v276 = bic_r(v249, v274);
											v277 = any(&v276);
											if v277 {
												v279 = lda_u64(v72, v276);
												v280 = lda_u64(v72, v276);
												v281 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v276, v279, v74, v280, v243);
												(v284, v285, v286, v287, v288) = (v276, v281, v274, splat((0i64 as i32) as u32), v275);
												'l49: loop {
													'b54: {
														v289 = any(&v284);
														if v289 {
															v297 = cne_r(v285, splat(4294967295u32 as u32));
															v298 = and_r(v284, v297);
															v299 = any(&v298);
															if v299 {
																'b59: {
																	v302 = i31d9c4e5d0a5e6a2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v298, a0, v285);
																	v304 = ceq_r(v302, R([vdupq_n_u32(0); 2]));
																	v305 = and_r(v298, v304);
																	v306 = bic_r(v298, v305);
																	v307 = bic_r(v306, v286);
																	v308 = any(&v307);
																	if v308 {
																		'b60: {
																			v311 = lda_u64(v70, v307);
																			v312 = lda_u64(v72, v307);
																			v313 = lda_u64(v72, v307);
																			v314 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v307, v312, v74, v313, v285);
																			v319 = lda_u32(add64(v311, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v314)), R([vdupq_n_u32(0); 2]))), v307);
																			v320 = and_r(v319, splat(65535u32 as u32));
																			v322 = ceq_r(v320, splat(25u32 as u32));
																			v323 = and_r(v307, v322);
																			v324 = bic_r(v307, v322);
																			v325 = any(&v323);
																			if v325 {
																				v335 = lda_u64(add64(a0, splat64(184u64 as u64)), v323);
																				v336 = ib8cebf5756ec9ade(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v323, a0, a1, a2, v287, v335, v285, a3);
																				v338 = cne_r(v336, splat(4294967295u32 as u32));
																				v339 = and_r(v323, v338);
																				v340 = bsl_r(v339, v336, v288);
																				v341 = orr_r(v286, v339);
																				(v344, v345) = (v340, v341);
																				break 'b60;
																			} else {
																				(v344, v345) = (v288, v286);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v346 = any(&v324);
																			if v346 {
																				'b70: {
																					v349 = ceq_r(v320, splat(26u32 as u32));
																					v350 = and_r(v324, v349);
																					v351 = bic_r(v324, v349);
																					v352 = any(&v350);
																					if v352 {
																						'b71: {
																							v364 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v350, a0, v285, 33u32);
																							v366 = ceq_r(v364, splat(4294967295u32 as u32));
																							v367 = and_r(v350, v366);
																							v368 = any(&v367);
																							if v368 {
																								sta_u32(a3, v367, v285);
																								v376 = bsl_r(v367, splat(9u32 as u32), v344);
																								v377 = orr_r(v345, v367);
																								(v380, v381) = (v377, v376);
																								break 'b71;
																							} else {
																								(v380, v381) = (v345, v344);
																								break 'b71;
																							}
																						}
																						v382 = bic_r(v350, v305);
																						v383 = bic_r(v382, v380);
																						v384 = any(&v383);
																						if v384 {
																							'b83: {
																								v386 = lda_u64(v70, v383);
																								v387 = lda_u64(v72, v383);
																								v388 = lda_u64(v72, v383);
																								v389 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v383, v387, v74, v388, v364);
																								v394 = lda_u32(add64(v386, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v389)), R([vdupq_n_u32(0); 2]))), v383);
																								v397 = cne_r(and_r(v394, splat(65535u32 as u32)), splat(25u32 as u32));
																								v398 = and_r(v383, v397);
																								v399 = any(&v398);
																								if v399 {
																									sta_u32(a3, v398, v364);
																									v403 = bsl_r(v398, splat(10u32 as u32), v381);
																									v404 = orr_r(v380, v398);
																									(v407, v408) = (v404, v403);
																									break 'b83;
																								} else {
																									(v407, v408) = (v380, v381);
																									break 'b83;
																								}
																							}
																							v409 = bic_r(v383, v305);
																							v410 = bic_r(v409, v407);
																							v411 = any(&v410);
																							if v411 {
																								v414 = lda_u64(add64(a0, splat64(192u64 as u64)), v410);
																								v415 = ib8cebf5756ec9ade(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v410, a0, a1, a2, v287, v414, v364, a3);
																								v417 = cne_r(v415, splat(4294967295u32 as u32));
																								v418 = and_r(v410, v417);
																								v419 = bsl_r(v418, v415, v408);
																								v420 = orr_r(v407, v418);
																								(v371, v372) = (v419, v420);
																								break 'b70;
																							} else {
																								(v371, v372) = (v408, v407);
																								break 'b70;
																							}
																						} else {
																							(v371, v372) = (v381, v380);
																							break 'b70;
																						}
																					} else {
																						(v371, v372) = (v344, v345);
																						break 'b70;
																					}
																				}
																				v373 = any(&v351);
																				if v373 {
																					'b82: {
																						v424 = ceq_r(v320, splat(27u32 as u32));
																						v425 = and_r(v351, v424);
																						v426 = bic_r(v351, v424);
																						v427 = any(&v425);
																						if v427 {
																							'b84: {
																								v430 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v425, a0, v285, 35u32);
																								v432 = ceq_r(v430, splat(4294967295u32 as u32));
																								v433 = and_r(v425, v432);
																								v434 = any(&v433);
																								if v434 {
																									sta_u32(a3, v433, v285);
																									v444 = bsl_r(v433, splat(11u32 as u32), v371);
																									v445 = orr_r(v372, v433);
																									(v448, v449) = (v445, v444);
																									break 'b84;
																								} else {
																									(v448, v449) = (v372, v371);
																									break 'b84;
																								}
																							}
																							v450 = bic_r(v425, v305);
																							v451 = bic_r(v450, v448);
																							v452 = any(&v451);
																							if v452 {
																								'b93: {
																									v454 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v451, a0, v285, 36u32);
																									v456 = ceq_r(v454, splat(4294967295u32 as u32));
																									v457 = bic_r(v451, v456);
																									v458 = any(&v457);
																									if v458 {
																										v461 = lda_u64(v70, v457);
																										v462 = lda_u64(v72, v457);
																										v463 = lda_u64(v72, v457);
																										v464 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v457, v462, v74, v463, v454);
																										v469 = lda_u32(add64(v461, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v464)), R([vdupq_n_u32(0); 2]))), v457);
																										v471 = bsl_r(v457, and_r(v469, splat(65535u32 as u32)), splat(0u32 as u32));
																										v474 = v471;
																										break 'b93;
																									} else {
																										v474 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v475 = ceq_r(v474, splat(31u32 as u32));
																									v477 = orr_r(v475, ceq_r(v474, splat(32u32 as u32)));
																									v478 = v477;
																									v479 = and_r(v451, v478);
																									v480 = any(&v479);
																									if v480 {
																										v483 = lda_u64(add64(a0, splat64(16u64 as u64)), v479);
																										v488 = lda_u32(add64(v483, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v479);
																										v489 = cat_w(v488, R([vdupq_n_u32(0); 2]));
																										v491 = lda_u64(add64(a0, splat64(216u64 as u64)), v479);
																										v493 = bsl_r(v479, eq64(v489, v491), v477);
																										v496 = v493;
																										break 'b96;
																									} else {
																										v496 = v477;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v497 = v496;
																									v498 = and_r(v451, v497);
																									v499 = any(&v498);
																									if v499 {
																										'b102: {
																											v501 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v498, a0, v285, 34u32);
																											v503 = ceq_r(v501, splat(4294967295u32 as u32));
																											v504 = and_r(v498, v503);
																											v505 = any(&v504);
																											if v505 {
																												sta_u32(a3, v504, v285);
																												v517 = bsl_r(v504, splat(12u32 as u32), v449);
																												v518 = orr_r(v448, v504);
																												(v521, v522) = (v518, v517);
																												break 'b102;
																											} else {
																												(v521, v522) = (v448, v449);
																												break 'b102;
																											}
																										}
																										v523 = bic_r(v498, v305);
																										v524 = bic_r(v523, v521);
																										v525 = any(&v524);
																										if v525 {
																											'b114: {
																												v527 = v475;
																												v528 = and_r(v524, v527);
																												v529 = bic_r(v524, v527);
																												v530 = any(&v528);
																												if v530 {
																													'b117: {
																														v533 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v528, a0, v454, 39u32);
																														v535 = ceq_r(v533, splat(4294967295u32 as u32));
																														v536 = and_r(v528, v535);
																														v537 = any(&v536);
																														if v537 {
																															sta_u32(a3, v536, v454);
																															v545 = bsl_r(v536, splat(16u32 as u32), v522);
																															v546 = orr_r(v521, v536);
																															(v549, v550) = (v546, v545);
																															break 'b117;
																														} else {
																															(v549, v550) = (v521, v522);
																															break 'b117;
																														}
																													}
																													v551 = bic_r(v528, v305);
																													v552 = bic_r(v551, v549);
																													v553 = any(&v552);
																													if v553 {
																														v555 = lda_u64(v218, v552);
																														v556 = sx64(v287);
																														v557 = ((-1i64 as i32) as i64);
																														v559 = lda_u64(add64(a0, splat64(208u64 as u64)), v552);
																														v561 = lda_u64(add64(a0, splat64(16u64 as u64)), v552);
																														v566 = lda_u32(add64(v561, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v533)), R([vdupq_n_u32(0); 2]))), v552);
																														ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a1, 1u32, v555, v220, v556, splat64(v557 as u64), v559, cat_w(v566, R([vdupq_n_u32(0); 2])));
																														v569 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v552, a0, v454, 30u32);
																														v571 = cne_r(v569, splat(4294967295u32 as u32));
																														v572 = and_r(v552, v571);
																														v573 = any(&v572);
																														if v573 {
																															v576 = i825295d24224000b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v572, a0, a1, a2, v287, v569, a3);
																															v578 = cne_r(v576, splat(4294967295u32 as u32));
																															v579 = and_r(v572, v578);
																															v580 = bsl_r(v579, v576, v550);
																															v581 = orr_r(v549, v579);
																															(v540, v541) = (v580, v581);
																															break 'b114;
																														} else {
																															(v540, v541) = (v550, v549);
																															break 'b114;
																														}
																													} else {
																														(v540, v541) = (v550, v549);
																														break 'b114;
																													}
																												} else {
																													(v540, v541) = (v522, v521);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v542 = any(&v529);
																												if v542 {
																													'b130: {
																														v584 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v529, a0, v454, 35u32);
																														v586 = ceq_r(v584, splat(4294967295u32 as u32));
																														v587 = and_r(v529, v586);
																														v588 = any(&v587);
																														if v588 {
																															sta_u32(a3, v587, v454);
																															v598 = bsl_r(v587, splat(17u32 as u32), v540);
																															v599 = orr_r(v541, v587);
																															(v602, v603) = (v599, v598);
																															break 'b130;
																														} else {
																															(v602, v603) = (v541, v540);
																															break 'b130;
																														}
																													}
																													v604 = bic_r(v529, v305);
																													v605 = bic_r(v604, v602);
																													v606 = any(&v605);
																													if v606 {
																														v608 = lda_u64(v218, v605);
																														v609 = sx64(v287);
																														v610 = ((-1i64 as i32) as i64);
																														v612 = lda_u64(add64(a0, splat64(208u64 as u64)), v605);
																														v614 = lda_u64(add64(a0, splat64(16u64 as u64)), v605);
																														v619 = lda_u32(add64(v614, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v584)), R([vdupq_n_u32(0); 2]))), v605);
																														ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v605, a1, 1u32, v608, v220, v609, splat64(v610 as u64), v612, cat_w(v619, R([vdupq_n_u32(0); 2])));
																														if v606 {
																															(v624, v625, v626, v627) = (v605, 0u32, v603, v602);
																															'l141: loop {
																																'b148: {
																																	if ((v625 == 0u32)) {
																																		v634 = 34u32;
																																		break 'b148;
																																	} else {
																																		v634 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v635 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v624, a0, v454, v634);
																																	v637 = ceq_r(v635, splat(4294967295u32 as u32));
																																	v638 = and_r(v624, v637);
																																	v639 = any(&v638);
																																	if v639 {
																																		sta_u32(a3, v638, v454);
																																		v642 = bsl_r(v638, splat(18u32 as u32), v626);
																																		v643 = orr_r(v627, v638);
																																		(v646, v647) = (v643, v642);
																																		break 'b153;
																																	} else {
																																		(v646, v647) = (v627, v626);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v648 = bic_r(v624, v646);
																																	v649 = any(&v648);
																																	if v649 {
																																		v651 = lda_u64(v218, v648);
																																		v652 = (v625 as i64);
																																		ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a1, 2u32, v651, v220, v609, splat64(v610 as u64), splat64(v652 as u64), cat_w(v635, R([vdupq_n_u32(0); 2])));
																																		v655 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v648, a0, a1, v635, a3);
																																		v657 = cne_r(v655, splat(4294967295u32 as u32));
																																		v658 = and_r(v648, v657);
																																		v659 = bsl_r(v658, v655, v647);
																																		v660 = orr_r(v646, v658);
																																		(v663, v664) = (v660, v659);
																																		break 'b156;
																																	} else {
																																		(v663, v664) = (v646, v647);
																																		break 'b156;
																																	}
																																}
																																v665 = bic_r(v624, v663);
																																v666 = any(&v665);
																																if v666 {
																																	v668 = v625.wrapping_add(1u32);
																																	if v666 {
																																		if ((v668 < 2u32)) {
																																			(v624, v625, v626, v627) = (v665, v668, v664, v663);
																																			continue 'l141;
																																		} else {
																																			(v591, v592) = (v663, v664);
																																			break 'b125;
																																		}
																																	} else {
																																		(v591, v592) = (v663, v664);
																																		break 'b125;
																																	}
																																} else {
																																	(v591, v592) = (v663, v664);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v591, v592) = (v602, v603);
																															break 'b125;
																														}
																													} else {
																														(v591, v592) = (v602, v603);
																														break 'b125;
																													}
																												} else {
																													(v591, v592) = (v541, v540);
																													break 'b125;
																												}
																											}
																											v593 = bic_r(v524, v305);
																											v594 = bic_r(v593, v591);
																											v595 = any(&v594);
																											if v595 {
																												v676 = lda_u64(v218, v594);
																												v677 = sx64(v287);
																												v678 = ((-1i64 as i32) as i64);
																												ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a1, 2u32, v676, v220, v677, splat64(v678 as u64), splat64(v678 as u64), cat_w(v501, R([vdupq_n_u32(0); 2])));
																												v681 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v594, a0, a1, v501, a3);
																												v683 = cne_r(v681, splat(4294967295u32 as u32));
																												v684 = and_r(v594, v683);
																												v685 = bsl_r(v684, v681, v592);
																												v686 = orr_r(v591, v684);
																												v687 = bic_r(v594, v686);
																												v689 = bsl_r(v687, add_r(v287, splat((1i64 as i32) as u32)), v287);
																												v690 = orr_r(v305, v687);
																												(v508, v509, v510, v511) = (v690, v686, v689, v685);
																												break 'b101;
																											} else {
																												(v508, v509, v510, v511) = (v305, v591, v287, v592);
																												break 'b101;
																											}
																										} else {
																											(v508, v509, v510, v511) = (v305, v521, v287, v522);
																											break 'b101;
																										}
																									} else {
																										(v508, v509, v510, v511) = (v305, v448, v287, v449);
																										break 'b101;
																									}
																								}
																								v512 = bic_r(v451, v508);
																								v513 = bic_r(v512, v509);
																								v514 = any(&v513);
																								if v514 {
																									v693 = lda_u64(v218, v513);
																									v694 = sx64(v510);
																									v695 = ((-1i64 as i32) as i64);
																									v697 = lda_u64(add64(a0, splat64(200u64 as u64)), v513);
																									v699 = lda_u64(add64(a0, splat64(16u64 as u64)), v513);
																									v704 = lda_u32(add64(v699, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v513);
																									ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v513, a1, 1u32, v693, v220, v694, splat64(v695 as u64), v697, cat_w(v704, R([vdupq_n_u32(0); 2])));
																									if v514 {
																										(v709, v710, v711, v712) = (v513, 0u32, v511, v509);
																										'l111: loop {
																											'b120: {
																												if ((v710 == 0u32)) {
																													v719 = 34u32;
																													break 'b120;
																												} else {
																													v719 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v720 = i4f2201f2c677a75e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v709, a0, v285, v719);
																												v722 = ceq_r(v720, splat(4294967295u32 as u32));
																												v723 = and_r(v709, v722);
																												v724 = any(&v723);
																												if v724 {
																													sta_u32(a3, v723, v285);
																													v727 = bsl_r(v723, splat(12u32 as u32), v711);
																													v728 = orr_r(v712, v723);
																													(v731, v732) = (v728, v727);
																													break 'b133;
																												} else {
																													(v731, v732) = (v712, v711);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v733 = bic_r(v709, v731);
																												v734 = any(&v733);
																												if v734 {
																													v736 = lda_u64(v218, v733);
																													v737 = (v710 as i64);
																													ia7d722153f651d33(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a1, 2u32, v736, v220, v694, splat64(v695 as u64), splat64(v737 as u64), cat_w(v720, R([vdupq_n_u32(0); 2])));
																													v740 = i10edcd37d9fcbab2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v733, a0, a1, v720, a3);
																													v742 = cne_r(v740, splat(4294967295u32 as u32));
																													v743 = and_r(v733, v742);
																													v744 = bsl_r(v743, v740, v732);
																													v745 = orr_r(v731, v743);
																													(v748, v749) = (v745, v744);
																													break 'b140;
																												} else {
																													(v748, v749) = (v731, v732);
																													break 'b140;
																												}
																											}
																											v750 = bic_r(v709, v748);
																											v751 = any(&v750);
																											if v751 {
																												v753 = v710.wrapping_add(1u32);
																												if v751 {
																													if ((v753 < 2u32)) {
																														(v709, v710, v711, v712) = (v750, v753, v749, v748);
																														continue 'l111;
																													} else {
																														(v437, v438, v439, v440) = (v508, v749, v748, v510);
																														break 'b82;
																													}
																												} else {
																													(v437, v438, v439, v440) = (v508, v749, v748, v510);
																													break 'b82;
																												}
																											} else {
																												(v437, v438, v439, v440) = (v508, v749, v748, v510);
																												break 'b82;
																											}
																										}
																									} else {
																										(v437, v438, v439, v440) = (v508, v511, v509, v510);
																										break 'b82;
																									}
																								} else {
																									(v437, v438, v439, v440) = (v508, v511, v509, v510);
																									break 'b82;
																								}
																							} else {
																								(v437, v438, v439, v440) = (v305, v449, v448, v287);
																								break 'b82;
																							}
																						} else {
																							(v437, v438, v439, v440) = (v305, v371, v372, v287);
																							break 'b82;
																						}
																					}
																					v441 = any(&v426);
																					if v441 {
																						sta_u32(a3, v426, v285);
																						v762 = bsl_r(v426, splat(13u32 as u32), v438);
																						v763 = orr_r(v439, v426);
																						(v355, v356, v357, v358) = (v437, v763, v440, v762);
																						break 'b67;
																					} else {
																						(v355, v356, v357, v358) = (v437, v439, v440, v438);
																						break 'b67;
																					}
																				} else {
																					(v355, v356, v357, v358) = (v305, v372, v287, v371);
																					break 'b67;
																				}
																			} else {
																				(v355, v356, v357, v358) = (v305, v345, v287, v344);
																				break 'b67;
																			}
																		}
																		v359 = bic_r(v307, v355);
																		v360 = bic_r(v359, v356);
																		v362 = bsl_r(v360, add_r(v357, splat((1i64 as i32) as u32)), v357);
																		(v328, v329, v330) = (v356, v362, v358);
																		break 'b59;
																	} else {
																		(v328, v329, v330) = (v286, v287, v288);
																		break 'b59;
																	}
																}
																v331 = bic_r(v298, v328);
																v332 = any(&v331);
																if v332 {
																	v766 = lda_u64(v72, v331);
																	v767 = lda_u64(v72, v331);
																	v768 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v766, v74, v767, v285);
																	v769 = lda_u64(v72, v331);
																	v770 = lda_u64(v72, v331);
																	v771 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v331, v769, v74, v770, v243);
																	v773 = clt_r(v768, v771);
																	v774 = bic_r(v331, v773);
																	v775 = bsl_r(v774, splat(4294967295u32 as u32), v768);
																	(v284, v285, v286, v287, v288) = (v331, v775, v328, v329, v330);
																	continue 'l49;
																} else {
																	(v291, v292) = (v328, v330);
																	break 'b54;
																}
															} else {
																(v291, v292) = (v286, v288);
																break 'b54;
															}
														} else {
															(v291, v292) = (v286, v288);
															break 'b54;
														}
													}
													v293 = bic_r(v276, v291);
													v294 = bsl_r(v293, splat(4294967295u32 as u32), v292);
													v89 = v294;
													break 'b8;
												}
											} else {
												v89 = v275;
												break 'b8;
											}
										} else {
											v89 = v247;
											break 'b8;
										}
									} else {
										v89 = v239;
										break 'b8;
									}
								} else {
									v89 = v212;
									break 'b8;
								}
							} else {
								v89 = v203;
								break 'b8;
							}
						} else {
							v89 = v186;
							break 'b8;
						}
					} else {
						v89 = v169;
						break 'b8;
					}
				}
			} else {
				v89 = v97;
				break 'b8;
			}
		} else {
			v89 = v66;
			break 'b8;
		}
	}
	return v89;
}

/// `wv_step`, called.
pub(super) unsafe fn icfc1cd2573907389(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `wv_known_mask`, called.
pub(super) unsafe fn icfc596e015fc57ce(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v20 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11))) as u32)), R([vdupq_n_u32(0); 2]))), v23);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `ch_arity`, called.
pub(super) unsafe fn icff34e13abdd74bf(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: i64, a4: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v19 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v20 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v25 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v35 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v38 = i97f44eed320163f9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v49, a0, v14, v43);
							v54 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v49, a0, v53);
							v56 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v49, 80);
							v58 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v49, v54, v43, splat(2u32 as u32));
							v59 = eq64(v58, splat64(a3 as u64));
							v60 = v59;
							v61 = and_r(v49, v60);
							v62 = any(&v61);
							if v62 {
								v65 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v61, a0, v14, v43);
								i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v61, a0, v65);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v61, 80);
								v68 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v61, v54, v43, splat(3u32 as u32));
								v70 = bsl_r(v61, eq64(v68, splat64(a4 as u64)), v59);
								v73 = v70;
								break 'b11;
							} else {
								v73 = v59;
								break 'b11;
							}
						}
						v74 = v73;
						v75 = and_r(v49, v74);
						v77 = bsl_r(v75, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v79 = i97f44eed320163f9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, v18);
							(v42, v43, v44) = (v49, v79, v77);
							continue 'l4;
						} else {
							v40 = v77;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wave_join_write_items_inner`, called.
pub(super) unsafe fn id01aaa460f09ace8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_get`, called.
pub(super) unsafe fn id0245bb4fa6c4b8d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v23 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v27);
			v40 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `state_serves`, called.
pub(super) unsafe fn id02574dc779d3c9f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = false;
		if ((a3 == 0u32)) {
			v17 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v19, v20, v21, v22, v23) = (v2, splat(a1 as u32), splat(v11 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v24 = any(&v19);
					if v24 {
						v30 = cne_r(v20, splat(4294967295u32 as u32));
						v31 = and_r(v19, v30);
						v32 = any(&v31);
						if v32 {
							v35 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v36 = fla((cx.fp as u64).wrapping_add(9216), 80);
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v31, a0, v20);
							v38 = fla((cx.fp as u64).wrapping_add(20992), 80);
							cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v31, 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v31, 80);
							v42 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v43 = bsl_r(v31, v42, v21);
							v44 = i24ee2e8525aba3ea(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v31, v35, splat64(a2 as u64), splat(a3 as u32));
							v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
							v47 = and_r(v31, v46);
							v48 = bsl_r(v47, splat(if false { u32::MAX } else { 0 }), v22);
							v49 = orr_r(v23, v47);
							v50 = bic_r(v31, v49);
							v51 = bsl_r(v50, v43, v20);
							(v19, v20, v21, v22, v23) = (v50, v51, v43, v48, v49);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v26 = bic_r(v2, v23);
				v27 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v22);
				v17 = v27;
				break 'b3;
			}
		}
	}
	return v17;
}

/// `src_get`, called.
pub(super) unsafe fn id045b6a276bb629b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v30 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla((cx.fp as u64).wrapping_add(7936), 80);
				v17 = fla((cx.fp as u64).wrapping_add(7424), 4);
				v18 = fla((cx.fp as u64).wrapping_add(7680), 1);
				v19 = fla((cx.fp as u64).wrapping_add(10496), 80);
				ie490cef929c7cf34(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
				v21 = fla((cx.fp as u64).wrapping_add(30208), 80);
				cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
					v33 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v11, v32);
					v34 = fla((cx.fp as u64).wrapping_add(20224), 80);
					i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(32256), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v26, 80);
					v38 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
				v45 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `ukl_blocks`, called.
pub(super) unsafe fn id08720f341122cca(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v43: u64;
	v0 = k;
	v43 = (cx.fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn id09e2513825d4dab(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<4>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v18 = i68b8f5183f51c510(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `packed_perm`, called.
pub(super) unsafe fn id0b7c3071b283b24(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v8: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i489c0e2f195a2a59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

