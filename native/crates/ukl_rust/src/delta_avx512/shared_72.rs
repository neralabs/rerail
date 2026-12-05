//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3df6c585ea6d359(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v12: R<1>;
	let mut v41: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v147: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v181: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v286: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v292: bool;
	let mut v288: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v305: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v540: bool;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v334: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v385: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v392: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v524: u32;
	let mut v400: R<2>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v424: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v432: R<1>;
	let mut v449: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<2>;
	let mut v458: u64;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v468: u32;
	let mut v473: R<1>;
	let mut v479: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<2>;
	let mut v521: u32;
	let mut v487: bool;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v489: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v490: R<2>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v518: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((cx.fp as u64).wrapping_add(512), 80);
		v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v12) & 15] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v12, v56);
		v58 = any(&v57);
		if v58 {
			if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
			v61 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		} else {
			i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v54, a1);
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
	v86 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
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
						v141 = clt_r(and_r((lo::<1, 2>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v142);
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
						sta_u64(v170, v164, mul64(shr64(add64(add64(v172, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v181 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v164, a0, 0u32);
						v194 = lda_u32(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v181, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 1])))), v164);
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
					v207 = ie89d7d597de53ac4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v203, a0, a1);
					v209 = bsl_r(v203, ceq_r(v207, R([vdupq_n_u32(0); 1])), v201);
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
				v226 = id4e6561ea306c1cb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v223, a0, v52);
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
											v260 = lda_u8(add64(v72, cat_w(v246, R([vdupq_n_u32(0); 1]))), v254);
											v261 = v260;
											v263 = lda_u64(add64(a0, splat64(280u64 as u64)), v254);
											v270 = bsl_r(v254, ceq_r(v261, and_r((lo::<1, 2>(shrv64(v263, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v246), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v252);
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
													v327 = ia0a74b207867a644(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v319, v74, and_r((lo::<1, 2>(shr64(v323, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v329 = ne64(v327, splat64(0u64 as u64));
													v330 = and_r(v319, v329);
													v331 = any(&v330);
													if v331 {
														'b69: {
															v338 = fla((cx.fp as u64).wrapping_add(6400), 8);
															v339 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, a0, 0u32);
															v340 = fla((cx.fp as u64).wrapping_add(6656), 8);
															v341 = (l64(v327)[first(&v330) & 15] as u64);
															v343 = eq64(v327, splat64(v341 as u64));
															v344 = bic_r(v330, v343);
															v345 = any(&v344);
															if v345 {
																ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v327, v339);
																v349 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															} else {
																i71d29fda31e20fed(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v341, v339);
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
														sta_u32(v358, v330, (lo::<1, 2>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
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
													v376 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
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
																	v400 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v52, v390);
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
																v425 = cne_r(v424, R([vdupq_n_u32(0); 1]));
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
																				v463 = bsl_r(v445, ceq_r(v454, and_r((lo::<1, 2>(shr64(v456, (v458 as u32) % 64))), splat(15u32 as u32))), v429);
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
																		v435 = ceq_r(v432, R([vdupq_n_u32(0); 1]));
																		v436 = and_r(v433, v435);
																		v437 = bic_r(v433, v436);
																		v438 = bic_r(v437, v391);
																		v439 = any(&v438);
																		if v439 {
																			if v405 {
																				sta_u32(v97, v438, splat(4u32 as u32));
																				i06d7a8ff9b15b1b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, a0, v400);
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
																									v510 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v485);
																									v512 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v70, 0u32, v486, v510);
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
																						v490 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, v70, 0u32, v390, v489);
																						sta_u32(v97, v438, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v438, splat(v390 as u32));
																						sta_u32(v93, v438, (lo::<1, 2>(shr64(v490, (32u64 as u32) % 64))));
																						v497 = lda_u32(v93, v438);
																						sta_u32(v95, v438, add_r(v497, (lo::<1, 2>(v490))));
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
														v555 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v549, a0, v52, v554, v246);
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

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if401d8187a5f8759(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if44834a4508cd6d6(cx: Cx) {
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
	id23c70b1ae90609a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if480bb4bb632a60d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v42: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = i994985fdc19b4645(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v26 = lda_u64(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lo::<1, 2>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v33 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v2);
			v37 = lo::<1, 2>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = ic3e5e727d728b417(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4976e744c3f9ba0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = id299375415d3197d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if49b4a1a69a7994e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: u32) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: u32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v124: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v152: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v153: R<1>;
	let mut v204: bool;
	let mut v170: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v206: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v253: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v6, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				ia8c99395d557b667(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v47, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v6, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v71 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), v69));
				v76 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v73), 1);
				v77 = add_r(v76, splat(20u32 as u32));
				v80 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v77), 1);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = any(&v83);
				if v84 {
					v89 = fla((cx.fp as u64).wrapping_add(41728), 288);
					i632d3887dfc1923a(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v83, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v91 = fla((cx.fp as u64).wrapping_add(79872), 288);
					cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v83, 288);
					v93 = fla((cx.fp as u64).wrapping_add(51200), 288);
					cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(41728), &v83, 288);
					v95 = fla((cx.fp as u64).wrapping_add(10240), 288);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v83, 288);
					v97 = i29ab03ca69d5e378(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v83, v95, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v98 = bsl_r(v83, v97, splat(v54 as u32));
					v99 = orr_r(v53, v83);
					(v102, v103) = (v99, v98);
					break 'b11;
				} else {
					(v102, v103) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v104 = bic_r(v55, v102);
			v105 = any(&v104);
			if v105 {
				'b16: {
					v107 = (((v61 as u64)) as *const u32).read_unaligned();
					v111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v107 as u32), a8), splat(1u32 as u32))));
					v114 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v104, v111), 1);
					v115 = fla((cx.fp as u64).wrapping_add(19712), 176);
					v116 = fla((cx.fp as u64).wrapping_add(25344), 176);
					ief44143e03141184(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, splat64(a0 as u64), a2, v114, a3, v39);
					v118 = fla((cx.fp as u64).wrapping_add(51200), 176);
					cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v104, 176);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v104, 176);
					v124 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(0u32 as u32))));
					v127 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v104, v124), 1);
					v128 = v127;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v105 {
								'b30: {
									if ((a10 == 3u32)) {
										v187 = ieaa4aa5429aa2635(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
										v188 = lo::<1, 2>(v187);
										v190 = lo::<1, 2>(shr64(v187, (32u64 as u32) % 64));
										v191 = ib6736d69a2650eed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v115, v190, v188);
										(v200, v201, v202, v203) = (v104, v191, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v204 = any(&v200);
												if v204 {
													v209 = cne_r(v201, splat(4294967295u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														v214 = iab39364a61230a9b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v210, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9, v201);
														v215 = v214;
														v216 = and_r(v210, v215);
														v217 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v202);
														v218 = orr_r(v203, v216);
														v219 = bic_r(v210, v218);
														v220 = bic_r(v219, v102);
														v221 = any(&v220);
														if v221 {
															v224 = iacaf6c9c9993ea6e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v220, v115, v190, v188, v201);
															(v200, v201, v202, v203) = (v220, v224, v217, v218);
															continue 'l29;
														} else {
															v206 = v217;
															break 'b42;
														}
													} else {
														v206 = v202;
														break 'b42;
													}
												} else {
													v206 = v202;
													break 'b42;
												}
											}
											if v105 {
												v227 = and_r(v206, splat(1));
												v228 = add_r(a9, splat(12u32 as u32));
												v231 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v228), 1);
												v237 = cne_r(v227, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v231.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v238 = bic_r(v104, v237);
												v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
												v198 = v239;
												break 'b30;
											} else {
												v198 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v193 = i37055e224a415e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
										v194 = v193;
										v195 = bic_r(v104, v194);
										v196 = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32));
										v198 = v196;
										break 'b30;
									}
								}
								if v105 {
									'b52: {
										v242 = ceq_r(v198, splat(1u32 as u32));
										v245 = and_r(v242, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v246 = and_r(v104, v245);
										v247 = any(&v246);
										if v247 {
											ia8c99395d557b667(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v246, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v253 = bsl_r(v104, v198, v103);
									v87 = v253;
									break 'b10;
								} else {
									v87 = v103;
									break 'b10;
								}
							} else {
								v87 = v103;
								break 'b10;
							}
						}
					}
				}
				v132 = add_r(a9, splat(24u32 as u32));
				v135 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v132), 1);
				v136 = ieaa4aa5429aa2635(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
				v137 = lo::<1, 2>(v136);
				v139 = lo::<1, 2>(shr64(v136, (32u64 as u32) % 64));
				v140 = ib6736d69a2650eed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v115, v139, v137);
				(v147, v148, v149) = (v104, v140, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v150 = any(&v147);
						if v150 {
							v156 = cne_r(v148, splat(4294967295u32 as u32));
							v157 = and_r(v147, v156);
							v158 = any(&v157);
							if v158 {
								'b39: {
									v161 = iab39364a61230a9b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v157, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9, v148);
									v162 = v161;
									v163 = and_r(v157, v162);
									v164 = any(&v163);
									if v164 {
										'b45: {
											if ((a11 != 0u64)) {
												i1e7d79eab7a3b002(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v163, a7, a8, a11, add_r(splat(a12 as u32), v149), splat((1i64 as i32) as u32), v135, v148);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v179 = bsl_r(v163, add_r(v149, splat(1u32 as u32)), v149);
										v170 = v179;
										break 'b39;
									} else {
										v170 = v149;
										break 'b39;
									}
								}
								v171 = bic_r(v157, v102);
								v172 = any(&v171);
								if v172 {
									v181 = iacaf6c9c9993ea6e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v171, v115, v139, v137, v148);
									(v147, v148, v149) = (v171, v181, v170);
									continue 'l19;
								} else {
									v152 = v170;
									break 'b28;
								}
							} else {
								v152 = v149;
								break 'b28;
							}
						} else {
							v152 = v149;
							break 'b28;
						}
					}
					v153 = bsl_r(v104, v152, v103);
					v87 = v153;
					break 'b10;
				}
			} else {
				v87 = v103;
				break 'b10;
			}
		} else {
			v87 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v87;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if500e6b9748bb8cc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v20: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v15 == 17u32)) {
			v18 = ib4757302cc42e61a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = v18;
			break 'b3;
		} else {
			v20 = i0d1b43e00198776c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			if ((v20 > 1u32)) {
				v25 = a3.wrapping_add(1u32);
				v23 = splat(v25 as u32);
				break 'b3;
			} else {
				v23 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if55823298cd9800d(cx: Cx) {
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
	ib0fb5a4c92458d5c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if55df472efb147cb(cx: Cx) {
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
	iff77e89bac033e60(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if56bfa9874d0dd8c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i4ca89ad8c10d49ee(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i6275138d456a9035(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i4ca89ad8c10d49ee(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = i6275138d456a9035(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = ica6e2104f11f7b71(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if58c551d885a02bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: R<1>;
	let mut v168: u32;
	let mut v172: R<1>;
	let mut v174: R<2>;
	v11 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v87 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(16u32) as u32), a28);
			v92 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v87, splat(v92 as u32));
			v94 = v93;
			v95 = bic_r(v11, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v99 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v100 = (v99 != 0u32);
					if v100 {
						v115 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v113 = bsl_r(v95, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
						v115 = v113;
						break 'b8;
					}
				}
				v116 = bsl_r(v95, v115, v93);
				v103 = v116;
				break 'b7;
			} else {
				v103 = v93;
				break 'b7;
			}
		}
		v104 = v103;
		v105 = and_r(v11, v104);
		v106 = bic_r(v11, v105);
		v107 = any(&v106);
		if v107 {
			v119 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v119);
			v122 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v122);
			v124 = v73.wrapping_add(20u64);
			v125 = (((v124 as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v125);
			v127 = (((v76 as u64)) as *const u32).read_unaligned();
			v128 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v120, v126, v123, v87, v127, 1u32);
			v130 = ceq_r(v128, splat(4294967295u32 as u32));
			v131 = and_r(v106, v130);
			v132 = orr_r(v105, v131);
			v133 = bic_r(v106, v132);
			v134 = any(&v133);
			if v134 {
				v137 = (cx.fp as u64).wrapping_add(20736);
				v138 = v73.wrapping_add(24u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v139);
				v142 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v142);
				v145 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v147 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v149);
				v151 = (cx.fp as u64).wrapping_add(22528);
				idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v73, v140, v143, 8u32, v145, v147, v150);
				v153 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v153 as u64) as *const u8, (v151 as u64) as *mut u8, 56);
				core::ptr::copy((v151 as u64) as *const u8, (v137 as u64) as *mut u8, 56);
				v157 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v157);
				v160 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v160);
				v162 = (((v124 as u64)) as *const u32).read_unaligned();
				v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v162);
				v164 = (((v138 as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v164);
				v166 = i17cac87b851d1a36(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v120, v158, v161, v163, v165, v137, v123, v87, v128, 1u32);
				v168 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v87), splat(3u32 as u32))));
				v174 = add64(splat64(v123 as u64), cat_w(v172, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v172); stj_u32(v133, orr_r(splat(268435456u32 as u32), v166), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if59ff152bcc2d1fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v5: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v123: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v199: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(8704);
	v58 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(57856);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, a5, a3, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 15] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = fla((cx.fp as u64).wrapping_add(27904), 216);
			ia4a9fecaf9073612(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, v57, v71, v74, false);
			v128 = fla((cx.fp as u64).wrapping_add(60928), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(60928), &v5, 216);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v132 = v71.wrapping_add(4u64);
			v133 = (((v132 as u64)) as *const u32).read_unaligned();
			v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, v57, v133);
			v135 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, v134, v131);
			v137 = fla((cx.fp as u64).wrapping_add(44032), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(44032), &v5, 64);
			v140 = ld_u64(((cx.fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v142 = ld_u32(((cx.fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((cx.fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((cx.fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v147 = (((v132 as u64)) as *const u32).read_unaligned();
			v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, v57, v147);
			(v150, v151, v152) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v155 = add_r(splat(v83.wrapping_mul(64u32).wrapping_add(v150) as u32), a30);
					v157 = clt_r(add_r(splat(v150 as u32), a30), splat(64u32 as u32));
					v160 = and_r(v157, clt_r(v155, v131));
					v161 = and_r(v5, v160);
					v162 = bic_r(v5, v160);
					v167 = lda_u32(add64(v140, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v161);
					v168 = bsl_r(v162, splat((0i64 as i32) as u32), v167);
					v170 = cne_r(v168, splat((0i64 as i32) as u32));
					v171 = bic_r(v5, v170);
					v173 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v174 = v151.wrapping_add(v173);
					v176 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v168.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v177 = bic_r(v5, v176);
					v179 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v5, bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v180 = v152.wrapping_add(v179);
					v181 = any(&v5);
					if v181 {
						v184 = v150.wrapping_add(a31);
						if v181 {
							if ((v184 < 64u32)) {
								(v150, v151, v152) = (v184, v174, v180);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v87 {
					v192 = (((cx.fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v86) as u64 * 64)) as *const u64).read_unaligned();
					v193 = (((cx.fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					v194 = 4u32.wrapping_mul(v83);
					(((v192.wrapping_add(((v193.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v174);
					v199 = (((cx.fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					(((v192.wrapping_add(((v199.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5b4343c8bcd9c94(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v37: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: bool;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v156: R<2>;
	let mut v157: i64;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v176: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v178: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v179: R<1>;
	let mut v263: u32;
	let mut v197: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v268: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v213: i64;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v220: R<1>;
	let mut v228: R<1>;
	let mut v275: bool;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: u64;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v277: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v313: R<1>;
	let mut v326: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v349: bool;
	let mut v389: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v391: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v426: u32;
	let mut v427: bool;
	let mut v419: R<1>;
	let mut v486: u64;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v509: R<2>;
	let mut v510: i64;
	let mut v511: R<2>;
	let mut v512: u64;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v537: bool;
	let mut v438: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v445: u64;
	let mut v452: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v539: R<1>;
	let mut v455: u32;
	let mut v467: u32;
	let mut v555: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v563: u32;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v571: bool;
	let mut v580: u32;
	let mut v581: bool;
	let mut v573: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v614: R<1>;
	let mut v592: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v599: u64;
	let mut v606: R<1>;
	let mut v627: u32;
	let mut v622: R<2>;
	let mut v609: u32;
	let mut v616: R<2>;
	let mut v617: u32;
	let mut v623: R<2>;
	let mut v625: R<1>;
	let mut v642: u32;
	let mut v618: i64;
	let mut v620: R<2>;
	let mut v633: u32;
	let mut v636: u32;
	v11 = k;
	v32 = 0u32;
	v37 = false;
	v42 = 0u64;
	v44 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v11, splat(v44 as u32), splat64(v42 as u64), splat64(v42 as u64), splat64(v42 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v58 = any(&v46);
		if v58 {
			v61 = cne_r(v47, splat(4294967295u32 as u32));
			v62 = and_r(v46, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((cx.fp as u64).wrapping_add(768), 80);
				v67 = fla((cx.fp as u64).wrapping_add(3328), 80);
				i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v47);
				v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v62, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v62, 80);
				v73 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v75 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v77 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v79 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v81 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v83 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v85 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v87 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v89 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v90 = bsl_w(v62, v73, v48);
				v91 = bsl_w(v62, v75, v49);
				v92 = bsl_w(v62, v77, v50);
				v93 = bsl_r(v62, v79, v51);
				v94 = bsl_r(v62, v81, v52);
				v95 = bsl_r(v62, v83, v53);
				v96 = bsl_r(v62, v85, v54);
				v97 = bsl_r(v62, v87, v55);
				v98 = bsl_r(v62, v89, v56);
				v99 = sub_r(v95, v94);
				v100 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v62) & 15] as *const u8, (v100 as u64) as *mut u8, 80); }
				v103 = ceq_r(v99, splat(0u32 as u32));
				v104 = and_r(v62, v103);
				v105 = bic_r(v62, v104);
				v106 = any(&v105);
				if v106 {
					'b12: {
						v109 = v98;
						v110 = and_r(v105, v109);
						v111 = any(&v110);
						if v111 {
							'b13: {
								v114 = a0.wrapping_add(304u64);
								v115 = (((v114 as u64)) as *const u32).read_unaligned();
								if ((v115 != 0u32)) {
									v125 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v133 = lda_u64(add64(v90, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v125.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v110);
									v136 = v133;
									break 'b13;
								} else {
									v136 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v138 = eq64(v136, splat64(0u64 as u64));
							v139 = and_r(v110, v138);
							v141 = bsl_r(v139, add_r(v57, v99), v57);
							v142 = orr_r(v104, v139);
							v143 = bic_r(v110, v142);
							v144 = any(&v143);
							if v144 {
								v147 = lda_u32(add64(v90, splat64(632u64 as u64)), v143);
								v149 = v136;
								v156 = mul64(shr64(add64(add64(v149, mul64(splat64(4u64 as u64), add64(cat_w(v147, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v157 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v143, a0, 0u32);
								v170 = lda_u32(add64(v90, add64(v136, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v157 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v147)), R([vdupq_n_u32(0); 1])))), v143);
								(v173, v174, v175) = (v143, v170, v141);
								'l20: loop {
									'b28: {
										v176 = any(&v173);
										if v176 {
											v182 = cne_r(v174, splat(0u32 as u32));
											v183 = and_r(v173, v182);
											v184 = any(&v183);
											if v184 {
												'b37: {
													v188 = sub_r(add_r(v94, v174), splat(1u32 as u32));
													v189 = (((v114 as u64)) as *const u32).read_unaligned();
													v190 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v66, v188, splat(v189 as u32));
													v191 = ceq_r(v190, splat((0i64 as i32) as u32));
													v192 = v191;
													v193 = and_r(v183, v192);
													v194 = any(&v193);
													if v194 {
														'b40: {
															v197 = fla((cx.fp as u64).wrapping_add(9472), 80);
															cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v193, 80);
															v199 = a0.wrapping_add(352u64);
															v200 = (((v199 as u64)) as *const u32).read_unaligned();
															v201 = (v200 != 4294967295u32);
															if v201 {
																v210 = (((v199 as u64)) as *const u32).read_unaligned();
																v211 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v193, v197, v188, splat(v210 as u32));
																v213 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v215 = bsl_r(v193, ge64s(v211, splat64(v213 as u64)), splat(if v201 { u32::MAX } else { 0 }));
																v218 = v215;
																break 'b40;
															} else {
																v218 = splat(if v201 { u32::MAX } else { 0 });
																break 'b40;
															}
														}
														v220 = bsl_r(v193, ceq_r(v218, R([vdupq_n_u32(0); 1])), v191);
														v204 = v220;
														break 'b37;
													} else {
														v204 = v191;
														break 'b37;
													}
												}
												v205 = v204;
												v206 = and_r(v183, v205);
												v208 = bsl_r(v206, add_r(v175, splat(1u32 as u32)), v175);
												if v184 {
													v228 = lda_u32(add64(v90, add64(v156, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v183);
													(v173, v174, v175) = (v183, v228, v208);
													continue 'l20;
												} else {
													v178 = v208;
													break 'b28;
												}
											} else {
												v178 = v175;
												break 'b28;
											}
										} else {
											v178 = v175;
											break 'b28;
										}
									}
									v179 = orr_r(v142, v143);
									(v119, v120) = (v179, v178);
									break 'b12;
								}
							} else {
								(v119, v120) = (v142, v141);
								break 'b12;
							}
						} else {
							(v119, v120) = (v104, v57);
							break 'b12;
						}
					}
					v121 = bic_r(v105, v119);
					v122 = any(&v121);
					if v122 {
						'b21: {
							v231 = a0.wrapping_add(304u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = (v232 != 0u32);
							if v233 {
								v236 = i4ab05b1564d504e0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v121, a0, v47);
								v238 = bsl_r(v121, ceq_r(v236, R([vdupq_n_u32(0); 1])), splat(if v233 { u32::MAX } else { 0 }));
								v241 = v238;
								break 'b21;
							} else {
								v241 = splat(if v233 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v242 = v241;
						v243 = and_r(v121, v242);
						v244 = orr_r(v119, v243);
						v245 = bic_r(v121, v244);
						v246 = any(&v245);
						if v246 {
							v248 = id4e6561ea306c1cb(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v245, splat64(a0 as u64), v66);
							v249 = v248;
							v250 = and_r(v245, v249);
							v251 = a0.wrapping_add(332u64);
							v252 = (((base_on(&v250, (v251 as u64)) as u64)) as *const u32).read_unaligned();
							v253 = a0.wrapping_add(328u64);
							v254 = (((base_on(&v250, (v253 as u64)) as u64)) as *const u32).read_unaligned();
							v257 = bsl_r(v250, add_r(v120, splat(v252.wrapping_sub(v254) as u32)), v120);
							v258 = orr_r(v244, v250);
							v259 = bic_r(v245, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (((v231 as u64)) as *const u32).read_unaligned();
								if ((v263 == 0u32)) {
									v268 = bsl_r(v259, add_r(v257, v99), v257);
									(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v268);
									continue 'l1;
								} else {
									if v260 {
										(v273, v274) = (v259, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v275 = any(&v273);
												if v275 {
													'b49: {
														v283 = (((v231 as u64)) as *const u32).read_unaligned();
														v284 = clt_r(v274, splat(v283 as u32));
														v286 = and_r(v284, clt_r(v274, v97));
														v287 = v286;
														v288 = and_r(v273, v287);
														v289 = any(&v288);
														if v289 {
															v294 = lda_u8(add64(v91, cat_w(v274, R([vdupq_n_u32(0); 1]))), v288);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v304 = bsl_r(v288, ceq_r(v295, and_r((lo::<1, 2>(shrv64(splat64(v297 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v274), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v286);
															v307 = v304;
															break 'b49;
														} else {
															v307 = v286;
															break 'b49;
														}
													}
													v308 = v307;
													v309 = and_r(v273, v308);
													v310 = any(&v309);
													if v310 {
														v313 = bsl_r(v309, add_r(v274, splat(1u32 as u32)), v274);
														(v273, v274) = (v309, v313);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v277 = (((v231 as u64)) as *const u32).read_unaligned();
												v279 = ceq_r(v274, splat(v277 as u32));
												v280 = and_r(v259, v279);
												v281 = any(&v280);
												if v281 {
													(v323, v324, v325) = (v280, v94, v95);
													'l54: loop {
														'b62: {
															v326 = any(&v323);
															if v326 {
																v329 = clt_r(v324, v325);
																v330 = and_r(v323, v329);
																v331 = any(&v330);
																if v331 {
																	v335 = R(core::array::from_fn(|r| vshlq_u32(add_r(v324, v325).0[r], vdupq_n_s32(-1))));
																	v336 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v330, splat64(a0 as u64), v66, v335, v274);
																	v338 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v336.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v339 = and_r(v330, v338);
																	v340 = bic_r(v330, v338);
																	v342 = bsl_r(v339, add_r(v335, splat(1u32 as u32)), v324);
																	v343 = bsl_r(v340, v335, v325);
																	(v323, v324, v325) = (v330, v342, v343);
																	continue 'l54;
																} else {
																	(v346, v347, v348) = (v280, v324, v95);
																	break 'b62;
																}
															} else {
																(v346, v347, v348) = (v280, v324, v95);
																break 'b62;
															}
														}
														'l62: loop {
															'b70: {
																v349 = any(&v346);
																if v349 {
																	v357 = clt_r(v347, v348);
																	v358 = and_r(v346, v357);
																	v359 = any(&v358);
																	if v359 {
																		v363 = R(core::array::from_fn(|r| vshlq_u32(add_r(v347, v348).0[r], vdupq_n_s32(-1))));
																		v364 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v358, splat64(a0 as u64), v66, v363, v274);
																		v366 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v364.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v367 = and_r(v358, v366);
																		v368 = bic_r(v358, v366);
																		v370 = bsl_r(v367, add_r(v363, splat(1u32 as u32)), v347);
																		v371 = bsl_r(v368, v363, v348);
																		(v346, v347, v348) = (v358, v370, v371);
																		continue 'l62;
																	} else {
																		break 'b70;
																	}
																} else {
																	break 'b70;
																}
															}
															v353 = bsl_r(v280, add_r(v257, sub_r(v347, v324)), v257);
															v354 = orr_r(v258, v280);
															(v318, v319) = (v354, v353);
															break 'b55;
														}
													}
												} else {
													(v318, v319) = (v258, v257);
													break 'b55;
												}
											}
											v320 = bic_r(v259, v318);
											v321 = any(&v320);
											if v321 {
												v374 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
												v376 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v377 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v378 = v377;
												v379 = bic_r(v320, v378);
												v380 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
												v383 = bsl_r(v379, v382, splat(0u32 as u32));
												(v386, v387, v388) = (v320, 0u32, splat(4294967295u32 as u32));
												'l63: loop {
													'b73: {
														v389 = any(&v386);
														if v389 {
															v393 = clt_r(splat(v387 as u32), v383);
															v396 = and_r(v393, ceq_r(v388, splat(4294967295u32 as u32)));
															v397 = and_r(v386, v396);
															v398 = any(&v397);
															if v398 {
																v401 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v397, v66, v387);
																v403 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																v404 = ceq_r(v403, splat(2u32 as u32));
																v405 = v404;
																v406 = and_r(v397, v405);
																v408 = lda_u32(add64(v401, splat64(0u64 as u64)), v406);
																v409 = (((base_on(&v406, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																v411 = and_r(v404, cge_r(v408, splat(v409 as u32)));
																(v414, v415, v416) = (v397, 0u32, v411);
																'l74: loop {
																	'b83: {
																		v417 = any(&v414);
																		if v417 {
																			'b87: {
																				v426 = (((v231 as u64)) as *const u32).read_unaligned();
																				v427 = (v415 < v426);
																				if v427 {
																					v430 = bsl_r(v414, v416, splat(if v427 { u32::MAX } else { 0 }));
																					v433 = v430;
																					break 'b87;
																				} else {
																					v433 = splat(if v427 { u32::MAX } else { 0 });
																					break 'b87;
																				}
																			}
																			v434 = v433;
																			v435 = and_r(v414, v434);
																			v436 = any(&v435);
																			if v436 {
																				v438 = add64(v401, splat64(8u64 as u64));
																				v442 = lda_u16(add64(v438, splat64(((2u32.wrapping_mul(v415) as u64)) as u64)), v435);
																				v443 = v442;
																				v445 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v452 = bsl_r(v435, ceq_r(v443, splat(((((v445.wrapping_shr(((4u32.wrapping_mul(v415) as u64)) as u32) as u32)) & 15u32)) as u32)), v416);
																				if v436 {
																					v455 = v415.wrapping_add(1u32);
																					(v414, v415, v416) = (v435, v455, v452);
																					continue 'l74;
																				} else {
																					v419 = v452;
																					break 'b83;
																				}
																			} else {
																				v419 = v416;
																				break 'b83;
																			}
																		} else {
																			v419 = v416;
																			break 'b83;
																		}
																	}
																	'b95: {
																		v421 = ceq_r(v419, R([vdupq_n_u32(0); 1]));
																		v422 = and_r(v397, v421);
																		v423 = bic_r(v397, v422);
																		v424 = any(&v423);
																		if v424 {
																			i06d7a8ff9b15b1b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v423, splat64(a0 as u64), v401);
																			v459 = (((v251 as u64)) as *const u32).read_unaligned();
																			v460 = (((v253 as u64)) as *const u32).read_unaligned();
																			v462 = bsl_r(v423, splat(v459.wrapping_sub(v460) as u32), v388);
																			v465 = v462;
																			break 'b95;
																		} else {
																			v465 = v388;
																			break 'b95;
																		}
																	}
																	if v398 {
																		v467 = v387.wrapping_add(1u32);
																		(v386, v387, v388) = (v397, v467, v465);
																		continue 'l63;
																	} else {
																		v391 = v465;
																		break 'b73;
																	}
																}
															} else {
																v391 = v388;
																break 'b73;
															}
														} else {
															v391 = v388;
															break 'b73;
														}
													}
													if v321 {
														'b86: {
															v470 = ceq_r(v391, splat(4294967295u32 as u32));
															v471 = v470;
															v472 = and_r(v320, v471);
															v473 = (((base_on(&v472, (v231 as u64)) as u64)) as *const u32).read_unaligned();
															v475 = and_r(v470, splat(if ((v473 == 1u32)) { u32::MAX } else { 0 }));
															v477 = and_r(v475, ne64(v92, splat64(0u64 as u64)));
															v480 = and_r(v477, cne_r(v93, splat(2u32 as u32)));
															v481 = and_r(v320, v480);
															v482 = any(&v481);
															if v482 {
																v486 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v490 = ia0a74b207867a644(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v481, v92, splat(((((v486.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v492 = v490;
																v494 = ne64(v492, splat64(0u64 as u64));
																v495 = and_r(v481, v494);
																v496 = any(&v495);
																if v496 {
																	'b96: {
																		v509 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v510 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, a0, 0u32);
																		v511 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v512 = (l64(v492)[first(&v495) & 15] as u64);
																		v514 = eq64(v492, splat64(v512 as u64));
																		v515 = bic_r(v495, v514);
																		v516 = any(&v515);
																		if v516 {
																			ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v492, splat64(v510 as u64));
																			v520 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		} else {
																			i71d29fda31e20fed(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v512, splat64(v510 as u64));
																			v524 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v495, 8);
																	v528 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v529 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v530 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v532 = bsl_r(v495, sub_r(v529, v530), v391);
																	v499 = v532;
																	break 'b86;
																} else {
																	v499 = v391;
																	break 'b86;
																}
															} else {
																v499 = v391;
																break 'b86;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
														v501 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v502 = v501;
														v503 = bic_r(v320, v502);
														v504 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v506 = lda_u32(add64(v504, splat64(36u64 as u64)), v503);
														v507 = bsl_r(v503, v506, splat(0u32 as u32));
														(v534, v535, v536) = (v320, 0u32, v499);
														'l92: loop {
															'b105: {
																v537 = any(&v534);
																if v537 {
																	v547 = clt_r(splat(v535 as u32), v507);
																	v550 = and_r(v547, ceq_r(v536, splat(4294967295u32 as u32)));
																	v551 = and_r(v534, v550);
																	v552 = any(&v551);
																	if v552 {
																		v555 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v66, v535);
																		v557 = lda_u32(add64(v555, splat64(4u64 as u64)), v551);
																		v558 = ceq_r(v557, splat(0u32 as u32));
																		v559 = v558;
																		v560 = and_r(v551, v559);
																		v562 = lda_u32(add64(v555, splat64(0u64 as u64)), v560);
																		v563 = (((base_on(&v560, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																		v565 = and_r(v558, ceq_r(v562, splat(v563 as u32)));
																		(v568, v569, v570) = (v551, 0u32, v565);
																		'l106: loop {
																			'b111: {
																				v571 = any(&v568);
																				if v571 {
																					'b112: {
																						v580 = (((v231 as u64)) as *const u32).read_unaligned();
																						v581 = (v569 < v580);
																						if v581 {
																							v584 = bsl_r(v568, v570, splat(if v581 { u32::MAX } else { 0 }));
																							v587 = v584;
																							break 'b112;
																						} else {
																							v587 = splat(if v581 { u32::MAX } else { 0 });
																							break 'b112;
																						}
																					}
																					v588 = v587;
																					v589 = and_r(v568, v588);
																					v590 = any(&v589);
																					if v590 {
																						v592 = add64(v555, splat64(8u64 as u64));
																						v596 = lda_u16(add64(v592, splat64(((2u32.wrapping_mul(v569) as u64)) as u64)), v589);
																						v597 = v596;
																						v599 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v606 = bsl_r(v589, ceq_r(v597, splat(((((v599.wrapping_shr(((4u32.wrapping_mul(v569) as u64)) as u32) as u32)) & 15u32)) as u32)), v570);
																						if v590 {
																							v609 = v569.wrapping_add(1u32);
																							(v568, v569, v570) = (v589, v609, v606);
																							continue 'l106;
																						} else {
																							v573 = v606;
																							break 'b111;
																						}
																					} else {
																						v573 = v570;
																						break 'b111;
																					}
																				} else {
																					v573 = v570;
																					break 'b111;
																				}
																			}
																			'b119: {
																				v575 = ceq_r(v573, R([vdupq_n_u32(0); 1]));
																				v576 = and_r(v551, v575);
																				v577 = bic_r(v551, v576);
																				v578 = any(&v577);
																				if v578 {
																					'b124: {
																						if v578 {
																							v627 = (((v231 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v627)) {
																								(v616, v617) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l127: loop {
																									v618 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, a0, v617);
																									v620 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v616, splat64(((v618 as u64)) as u64));
																									if v578 {
																										v633 = v617.wrapping_add(1u32);
																										if v578 {
																											v636 = (((v231 as u64)) as *const u32).read_unaligned();
																											if ((v633 < v636)) {
																												(v616, v617) = (v620, v633);
																												continue 'l127;
																											} else {
																												v622 = v620;
																												break 'b124;
																											}
																										} else {
																											v622 = v620;
																											break 'b124;
																										}
																									} else {
																										v622 = v620;
																										break 'b124;
																									}
																								}
																							} else {
																								v622 = splat64(2611923443488327891u64 as u64);
																								break 'b124;
																							}
																						} else {
																							v622 = splat64(2611923443488327891u64 as u64);
																							break 'b124;
																						}
																					}
																					v623 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v535, v622);
																					v625 = bsl_r(v577, (lo::<1, 2>(v623)), v536);
																					v614 = v625;
																					break 'b119;
																				} else {
																					v614 = v536;
																					break 'b119;
																				}
																			}
																			if v552 {
																				v642 = v535.wrapping_add(1u32);
																				(v534, v535, v536) = (v551, v642, v614);
																				continue 'l92;
																			} else {
																				v539 = v614;
																				break 'b105;
																			}
																		}
																	} else {
																		v539 = v536;
																		break 'b105;
																	}
																} else {
																	v539 = v536;
																	break 'b105;
																}
															}
															v541 = ceq_r(v539, splat(4294967295u32 as u32));
															v542 = bic_r(v320, v541);
															v545 = bsl_r(v320, add_r(v319, bsl_r(v542, v539, v99)), v319);
															(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v545);
															continue 'l1;
														}
													} else {
														(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
														continue 'l1;
													}
												}
											} else {
												(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
												continue 'l1;
											}
										}
									} else {
										(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
										continue 'l1;
									}
								}
							} else {
								(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
								continue 'l1;
							}
						} else {
							(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
							continue 'l1;
						}
					} else {
						(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
						continue 'l1;
					}
				} else {
					(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v57);
					continue 'l1;
				}
			} else {
				return v57;
			}
		} else {
			return v57;
		}
	}
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5b6be05968ba856(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i9735ab8f82359a45(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if63fe49b7508613d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v14 = a0.wrapping_add(8u64);
	v15 = (((v14 as u64)) as *const u64).read_unaligned();
	v16 = a0.wrapping_add(40u64);
	v17 = (((v14 as u64)) as *const u64).read_unaligned();
	v18 = if500e6b9748bb8cc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
	(v20, v21, v22, v23) = (v0, v18, splat(v11 as u32), v4);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = cne_r(v21, splat(4294967295u32 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					v38 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v39 = (((v14 as u64)) as *const u64).read_unaligned();
					v40 = (((v14 as u64)) as *const u64).read_unaligned();
					v41 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v33, v39, v16, v40, v21);
					v43 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v41));
					v46 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v33, v43), 1);
					v51 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v46, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v52 = and_r(v33, v51);
					v53 = bsl_r(v52, v21, v22);
					v54 = orr_r(v23, v52);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v59 = (((v14 as u64)) as *const u64).read_unaligned();
						v60 = (((v14 as u64)) as *const u64).read_unaligned();
						v61 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v59, v16, v60, v21);
						v62 = (((v14 as u64)) as *const u64).read_unaligned();
						v63 = (((v14 as u64)) as *const u64).read_unaligned();
						v64 = i640497e6ad70e290(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v62, v16, v63, a1);
						v66 = clt_r(v61, v64);
						v67 = bic_r(v55, v66);
						v68 = bsl_r(v67, splat(4294967295u32 as u32), v61);
						(v20, v21, v22, v23) = (v55, v68, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v0, v26);
		return bsl_r(v28, splat(4294967295u32 as u32), v27);
	}
}

