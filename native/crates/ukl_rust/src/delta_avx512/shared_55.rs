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
pub(super) unsafe fn i8e8dd795430d88af(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v13: R<1>;
	let mut v29: u32;
	let mut v32: u64;
	let mut v42: i32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v249: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v251: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: u64;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v547: bool;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v337: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v374: bool;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v529: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v437: R<2>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v445: R<2>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v466: R<1>;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v525: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v487: R<2>;
	let mut v510: R<2>;
	let mut v511: u32;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v490: R<2>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v521: R<1>;
	v13 = k;
	v29 = 0u32;
	v32 = 0u64;
	v42 = 0i32;
	v44 = (l64(a0)[first(&v13)] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v13, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla(cx.fp as u64 + 512, 80);
			v51 = fla(cx.fp as u64 + 3072, 80);
			if v48 {
				ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla(cx.fp as u64 + 17408, 80);
				cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 17408), &v13, 80);
				break 'b5;
			} else {
				i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
				v60 = fla(cx.fp as u64 + 17408, 80);
				cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 17408), &v13, 80);
				break 'b5;
			}
		}
		cpyb((cx.fp as u64 + 512), (cx.fp as u64 + 3072), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(308u64 as u64)), v13, a1);
		v68 = add64(a0, splat64(312u64 as u64));
		v69 = fla(cx.fp as u64 + 564, 80);
		v70 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		sta_u32(v68, v13, v70);
		v72 = add64(a0, splat64(324u64 as u64));
		v73 = fla(cx.fp as u64 + 556, 80);
		v74 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		sta_u32(v72, v13, v74);
		v76 = add64(a0, splat64(328u64 as u64));
		v77 = fla(cx.fp as u64 + 560, 80);
		v78 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		sta_u32(v76, v13, v78);
		v80 = add64(a0, splat64(316u64 as u64));
		sta_u32(v80, v13, splat(2u32 as u32));
		v82 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v83 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v84 = ceq_r(v82, v83);
		v85 = v84;
		v86 = bic_r(v13, v85);
		v87 = add64(a0, splat64(300u64 as u64));
		v88 = lda_u32(v87, v86);
		v91 = orr_r(v84, ceq_r(v88, splat(0u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b12: {
				v96 = fla(cx.fp as u64 + 576, 80);
				v97 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v98 = v97;
				v99 = and_r(v93, v98);
				v100 = any(&v99);
				if v100 {
					'b13: {
						v103 = add64(a0, splat64(280u64 as u64));
						v104 = lda_u64(v103, v99);
						v109 = clt_r(and_r((lo::<1, 2>(shr64(v104, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v110 = and_r(v99, v109);
						v111 = bic_r(v99, v109);
						v112 = any(&v110);
						if v112 {
							v119 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v120 = lda_u64(v103, v110);
							v128 = lda_u64(add64(v119, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v120, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
							v131 = v128;
							break 'b13;
						} else {
							v131 = splat64(v32 as u64);
							break 'b13;
						}
					}
					v132 = bsl_w(v111, splat64(0u64 as u64), v131);
					v134 = eq64(v132, splat64(0u64 as u64));
					v135 = and_r(v99, v134);
					v136 = orr_r(v92, v135);
					v137 = bic_r(v99, v136);
					v138 = any(&v137);
					if v138 {
						v140 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
						v142 = lda_u32(add64(v140, splat64(632u64 as u64)), v137);
						sta_u32(v80, v137, splat(3u32 as u32));
						v144 = add64(a0, splat64(344u64 as u64));
						v146 = v132;
						sta_u64(v144, v137, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v142, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v155 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
						v156 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v137, a0, 0u32);
						v169 = lda_u32(add64(v155, add64(v132, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v156, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v142)), R([vdupq_n_u32(0); 1])))), v137);
						sta_u32(v72, v137, v169);
						sta_u32(v76, v137, splat(0u32 as u32));
						v172 = orr_r(v136, v137);
						v115 = v172;
						break 'b12;
					} else {
						v115 = v136;
						break 'b12;
					}
				} else {
					v115 = v92;
					break 'b12;
				}
			}
			v116 = bic_r(v93, v115);
			v117 = any(&v116);
			if v117 {
				'b20: {
					v175 = id122b5d378e86e37(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v116, a0, a1);
					v177 = ceq_r(v175, R([vdupq_n_u32(0); 1]));
					v178 = and_r(v116, v177);
					v179 = any(&v178);
					if v179 {
						v182 = lda_u32(v72, v178);
						sta_u32(v76, v178, v182);
						v184 = orr_r(v115, v178);
						v187 = v184;
						break 'b20;
					} else {
						v187 = v115;
						break 'b20;
					}
				}
				v188 = bic_r(v116, v187);
				v189 = any(&v188);
				if v189 {
					(v193, v194, v195) = (v188, splat(0u32 as u32), splat(v29 as u32));
					'l23: loop {
						'b28: {
							v196 = any(&v193);
							if v196 {
								'b29: {
									v198 = lda_u32(v87, v193);
									v199 = clt_r(v194, v198);
									v200 = v199;
									v201 = and_r(v193, v200);
									v202 = fla(cx.fp as u64 + 568, 80);
									v203 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
									v205 = and_r(v199, clt_r(v194, v203));
									v206 = v205;
									v207 = and_r(v193, v206);
									v208 = any(&v207);
									if v208 {
										v211 = fla(cx.fp as u64 + 536, 80);
										v212 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
										v215 = lda_u8(add64(v212, cat_w(v194, R([vdupq_n_u32(0); 1]))), v207);
										v216 = v215;
										v218 = lda_u64(add64(a0, splat64(280u64 as u64)), v207);
										v224 = bsl_r(v207, and_r((lo::<1, 2>(shrv64(v218, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v195);
										v226 = bsl_r(v207, ceq_r(v216, v224), v205);
										(v229, v230) = (v226, v224);
										break 'b29;
									} else {
										(v229, v230) = (v205, v195);
										break 'b29;
									}
								}
								v231 = v229;
								v232 = and_r(v193, v231);
								v233 = any(&v232);
								if v233 {
									v236 = bsl_r(v232, add_r(v194, splat(1u32 as u32)), v194);
									v237 = bic_r(v232, v187);
									(v193, v194, v195) = (v237, v236, v230);
									continue 'l23;
								} else {
									(v240, v241, v242, v243, v244, v245, v246, v247, v248) = (v188, splat(0u32 as u32), splat(v29 as u32), v187, splat(v29 as u32), splat(v29 as u32), splat(v42 as u32), splat(v29 as u32), splat(v29 as u32));
									break 'b28;
								}
							} else {
								(v240, v241, v242, v243, v244, v245, v246, v247, v248) = (v188, splat(0u32 as u32), splat(v29 as u32), v187, splat(v29 as u32), splat(v29 as u32), splat(v42 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b36: {
								v249 = any(&v240);
								if v249 {
									v255 = clt_r(v241, splat(2u32 as u32));
									v256 = v255;
									v257 = and_r(v240, v256);
									v258 = lda_u32(v87, v257);
									v261 = and_r(v255, clt_r(v194, v258));
									v262 = and_r(v240, v261);
									v263 = any(&v262);
									if v263 {
										'b43: {
											v266 = ceq_r(v241, splat(1u32 as u32));
											v267 = v266;
											v268 = and_r(v262, v267);
											v269 = lda_u32(v87, v268);
											v271 = and_r(v266, ceq_r(v269, splat(1u32 as u32)));
											v272 = v271;
											v273 = and_r(v262, v272);
											v274 = fla(cx.fp as u64 + 544, 80);
											v275 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
											v277 = and_r(v271, ne64(v275, splat64(0u64 as u64)));
											v278 = v277;
											v279 = and_r(v262, v278);
											v280 = fla(cx.fp as u64 + 552, 80);
											v281 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
											v284 = and_r(v277, cne_r(v281, splat(2u32 as u32)));
											v285 = and_r(v262, v284);
											v286 = any(&v285);
											if v286 {
												v289 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
												v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v285);
												v295 = bsl_r(v285, and_r((lo::<1, 2>(shr64(v291, (0u64 as u32) % 64))), splat(15u32 as u32)), v242);
												v296 = ibf53c59e5948bc5a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v285, v289, v295);
												v298 = ne64(v296, splat64(0u64 as u64));
												v299 = and_r(v285, v298);
												v300 = any(&v299);
												if v300 {
													'b51: {
														v308 = fla(cx.fp as u64 + 6400, 8);
														v309 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, a0, 0u32);
														v310 = fla(cx.fp as u64 + 6656, 8);
														v311 = (l64(v296)[first(&v299)] as u64);
														v313 = eq64(v296, splat64(v311 as u64));
														v314 = bic_r(v299, v313);
														v315 = any(&v314);
														if v315 {
															id84fbf6836c96f83(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, v296, v309);
															v319 = fla(cx.fp as u64 + 10240, 8);
															cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 10240), &v299, 8);
															break 'b51;
														} else {
															i1e78a37aaf8f8fc9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, v311, v309);
															v323 = fla(cx.fp as u64 + 10240, 8);
															cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 10240), &v299, 8);
															break 'b51;
														}
													}
													cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 6656), &v299, 8);
													sta_u32(v80, v299, splat(5u32 as u32));
													v328 = add64(a0, splat64(336u64 as u64));
													v330 = add64(v296, splat64(136u64 as u64));
													v331 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v333 = sub64(v330, v331);
													sta_u32(v328, v299, (lo::<1, 2>(({ let w0 = l64(v333); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
													v337 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
													sta_u32(v72, v299, v337);
													v339 = fla(cx.fp as u64 + 6404, 8);
													v340 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
													sta_u32(v76, v299, v340);
													v342 = orr_r(v243, v299);
													(v303, v304) = (v342, v295);
													break 'b43;
												} else {
													(v303, v304) = (v243, v295);
													break 'b43;
												}
											} else {
												(v303, v304) = (v243, v242);
												break 'b43;
											}
										}
										'b53: {
											v305 = bic_r(v262, v303);
											v306 = any(&v305);
											if v306 {
												v344 = fla(cx.fp as u64 + 8704, 80);
												cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 512), &v305, 80);
												v346 = fla(cx.fp as u64 + 8768, 80);
												v347 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v348 = v347;
												v349 = and_r(v305, v348);
												v350 = bic_r(v305, v348);
												v351 = bsl_r(v349, splat(0u32 as u32), v244);
												v352 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
												v354 = lda_u32(add64(v352, splat64(36u64 as u64)), v350);
												v355 = bsl_r(v350, v354, v351);
												v356 = bsl_r(v305, v355, v245);
												(v368, v369, v370, v371, v372, v373) = (v305, splat(0u32 as u32), v246, v247, v248, v303);
												'l52: loop {
													v374 = any(&v368);
													if v374 {
														v377 = clt_r(v369, v356);
														v378 = and_r(v368, v377);
														v379 = any(&v378);
														if v379 {
															v382 = (words1(v369)[first(&v378)] as u32);
															v383 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, v50, v382);
															v385 = lda_u32(add64(v383, splat64(0u64 as u64)), v378);
															v387 = lda_u32(add64(v383, splat64(4u64 as u64)), v378);
															v389 = ceq_r(v241, splat(0u32 as u32));
															v390 = and_r(v378, v389);
															v391 = bic_r(v378, v389);
															v392 = ceq_r(v387, splat(2u32 as u32));
															v393 = v392;
															v394 = and_r(v390, v393);
															v395 = lda_u32(v87, v394);
															v399 = bsl_r(v390, and_r(and_r(v392, cge_r(v385, v395)), splat(1)), v370);
															v400 = ceq_r(v387, splat(0u32 as u32));
															v401 = v400;
															v402 = and_r(v391, v401);
															v403 = lda_u32(v87, v402);
															v407 = bsl_r(v391, and_r(and_r(v400, ceq_r(v385, v403)), splat(1)), v399);
															v408 = cne_r(v407, R([vdupq_n_u32(0); 1]));
															(v411, v412, v413, v414, v415) = (v378, splat(0u32 as u32), v408, v371, v372);
															'l65: loop {
																'b70: {
																	v416 = any(&v411);
																	if v416 {
																		v429 = lda_u32(v87, v411);
																		v432 = and_r(clt_r(v412, v429), v413);
																		v433 = and_r(v411, v432);
																		v434 = any(&v433);
																		if v434 {
																			v437 = add64(v383, splat64(8u64 as u64));
																			v441 = lda_u16(add64(v437, cat_w(mul_r(splat(2u32 as u32), v412), R([vdupq_n_u32(0); 1]))), v433);
																			v443 = bsl_r(v433, v441, v414);
																			v445 = lda_u64(add64(a0, splat64(280u64 as u64)), v433);
																			v451 = bsl_r(v433, and_r((lo::<1, 2>(shrv64(v445, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v412), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v415);
																			v453 = bsl_r(v433, ceq_r(v443, v451), v413);
																			v454 = bic_r(v433, v373);
																			v455 = any(&v454);
																			if v455 {
																				v459 = bsl_r(v454, add_r(v412, splat(1u32 as u32)), v412);
																				(v411, v412, v413, v414, v415) = (v454, v459, v453, v443, v451);
																				continue 'l65;
																			} else {
																				(v418, v419, v420) = (v453, v443, v451);
																				break 'b70;
																			}
																		} else {
																			(v418, v419, v420) = (v413, v414, v415);
																			break 'b70;
																		}
																	} else {
																		(v418, v419, v420) = (v413, v414, v415);
																		break 'b70;
																	}
																}
																'b77: {
																	v421 = bic_r(v378, v373);
																	v423 = ceq_r(v418, R([vdupq_n_u32(0); 1]));
																	v424 = and_r(v421, v423);
																	v425 = bic_r(v421, v424);
																	v426 = bic_r(v425, v373);
																	v427 = any(&v426);
																	if v427 {
																		'b78: {
																			v462 = and_r(v426, v389);
																			v463 = any(&v462);
																			if v463 {
																				sta_u32(v80, v462, splat(4u32 as u32));
																				i4b09cf2ca1ef6b94(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v462, a0, v383);
																				v472 = orr_r(v373, v462);
																				v475 = v472;
																				break 'b78;
																			} else {
																				v475 = v373;
																				break 'b78;
																			}
																		}
																		v476 = bic_r(v426, v424);
																		v477 = bic_r(v476, v475);
																		v478 = any(&v477);
																		if v478 {
																			(v482, v483, v484) = (v477, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																			'l83: loop {
																				'b88: {
																					v485 = any(&v482);
																					if v485 {
																						v503 = lda_u32(v87, v482);
																						v505 = clt_r(v483, v503);
																						v506 = and_r(v482, v505);
																						v507 = any(&v506);
																						if v507 {
																							v510 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																							v511 = (words1(v483)[first(&v506)] as u32);
																							v512 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v511);
																							v514 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v510, 0u32, v484, v512);
																							v515 = bsl_w(v506, v514, v484);
																							v516 = bic_r(v506, v475);
																							v517 = any(&v516);
																							if v517 {
																								v521 = bsl_r(v516, add_r(v483, splat(1u32 as u32)), v483);
																								(v482, v483, v484) = (v516, v521, v515);
																								continue 'l83;
																							} else {
																								v487 = v515;
																								break 'b88;
																							}
																						} else {
																							v487 = v484;
																							break 'b88;
																						}
																					} else {
																						v487 = v484;
																						break 'b88;
																					}
																				}
																				v488 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																				v489 = (words1(v369)[first(&v477)] as u32);
																				v490 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v477, v488, 0u32, v489, v487);
																				sta_u32(v80, v477, splat(1u32 as u32));
																				sta_u32(add64(a0, splat64(320u64 as u64)), v477, v369);
																				sta_u32(v72, v477, (lo::<1, 2>(shr64(v490, (32u64 as u32) % 64))));
																				v497 = lda_u32(v72, v477);
																				sta_u32(v76, v477, add_r(v497, (lo::<1, 2>(v490))));
																				v501 = orr_r(v475, v477);
																				v466 = v501;
																				break 'b77;
																			}
																		} else {
																			v466 = v475;
																			break 'b77;
																		}
																	} else {
																		v466 = v373;
																		break 'b77;
																	}
																}
																v467 = bic_r(v378, v466);
																v468 = any(&v467);
																if v468 {
																	v525 = bsl_r(v467, add_r(v369, splat(1u32 as u32)), v369);
																	(v368, v369, v370, v371, v372, v373) = (v467, v525, v407, v419, v420, v466);
																	continue 'l52;
																} else {
																	(v359, v360, v361, v362, v363, v364) = (v466, v355, v356, v407, v419, v420);
																	break 'b53;
																}
															}
														} else {
															(v359, v360, v361, v362, v363, v364) = (v373, v355, v356, v370, v371, v372);
															break 'b53;
														}
													} else {
														(v359, v360, v361, v362, v363, v364) = (v373, v355, v356, v370, v371, v372);
														break 'b53;
													}
												}
											} else {
												(v359, v360, v361, v362, v363, v364) = (v303, v244, v245, v246, v247, v248);
												break 'b53;
											}
										}
										v365 = bic_r(v262, v359);
										v366 = any(&v365);
										if v366 {
											v529 = bsl_r(v365, add_r(v241, splat(1u32 as u32)), v241);
											(v240, v241, v242, v243, v244, v245, v246, v247, v248) = (v365, v529, v304, v359, v360, v361, v362, v363, v364);
											continue 'l28;
										} else {
											v251 = v359;
											break 'b36;
										}
									} else {
										v251 = v243;
										break 'b36;
									}
								} else {
									v251 = v243;
									break 'b36;
								}
							}
							v252 = bic_r(v188, v251);
							v253 = any(&v252);
							if v253 {
								v533 = ceq_r(v194, splat(0u32 as u32));
								v534 = and_r(v252, v533);
								v535 = orr_r(v251, v534);
								v536 = bic_r(v252, v535);
								v537 = any(&v536);
								if v537 {
									v540 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
									v541 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
									(v544, v545, v546) = (v536, v540, v541);
									'l50: loop {
										'b62: {
											v547 = any(&v544);
											if v547 {
												v555 = clt_r(v545, v546);
												v556 = and_r(v544, v555);
												v557 = any(&v556);
												if v557 {
													v561 = R(core::array::from_fn(|r| vshlq_u32(add_r(v545, v546).0[r], vdupq_n_s32(-1))));
													v562 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v556, a0, v50, v561, v194);
													v564 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v562.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v565 = and_r(v556, v564);
													v566 = bic_r(v556, v564);
													v568 = bsl_r(v565, add_r(v561, splat(1u32 as u32)), v545);
													v569 = bsl_r(v566, v561, v546);
													v570 = bic_r(v556, v535);
													(v544, v545, v546) = (v570, v568, v569);
													continue 'l50;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										sta_u32(v80, v536, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(332u64 as u64)), v536, v194);
										sta_u32(v72, v536, v545);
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
		i861e541a6fab93a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e948b17d6215d2d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v60: bool;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v326: R<2>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v337: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v317: R<1>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v482: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v402: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v480: R<1>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v450: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	v16 = k;
	v46 = R([vdupq_n_u32(0); 1]);
	v47 = 0u32;
	v60 = false;
	v70 = (l64(a3)[first(&v16)] as u64);
	v72 = eq64(a3, splat64(v70 as u64));
	v73 = bic_r(v16, v72);
	v74 = any(&v73);
	if v74 {
		v76 = (cx.fp as u64 + 7936);
		v77 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v79 = (cx.fp as u64 + 50176);
		{ let f = [(v79 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v77 as u64) as *mut u8, 176); }
		{ let f = [(v77 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v76 as u64) as *mut u8, 176); }
		v82 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, a27);
		v84 = ceq_r(v82, splat(4294967295u32 as u32));
		v85 = and_r(v16, v84);
		v86 = bic_r(v16, v85);
		v87 = any(&v86);
		if v87 {
			'b7: {
				v91 = (words1(v82)[first(&v86)] as u32);
				v92 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v86, a5, a3, v91);
				v94 = lda_u32(add64(a3, splat64(12u64 as u64)), v86);
				v99 = bsl_w(v86, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v82, v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v101 = lda_u32(add64(a3, splat64(16u64 as u64)), v86);
				v105 = bsl_w(v86, add64(splat64(a2 as u64), cat_w(mul_r(v82, v101), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v111 = mul64(cat_w(mul_r(v82, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v113 = bsl_w(v86, add64(splat64(a4 as u64), v111), splat64(a4 as u64));
				v115 = bsl_w(v86, add64(splat64(a5 as u64), v111), splat64(a5 as u64));
				v118 = add_r(mul_r(sub_r(splat(a27 as u32), v92), splat(16u32 as u32)), a28);
				v119 = lda_u32(a3, v86);
				v124 = lda_u32(add64(v113, mul64(cat_w(add_r(splat(0u32 as u32), v119), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v86);
				v125 = cge_r(v118, v124);
				v126 = v125;
				v127 = bic_r(v86, v126);
				v128 = any(&v127);
				if v128 {
					v132 = lda_u32(add64(v115, splat64(360u64 as u64)), v127);
					v133 = cne_r(v132, splat(0u32 as u32));
					v134 = v133;
					v135 = bic_r(v127, v134);
					v137 = lda_u32(add64(v115, splat64(364u64 as u64)), v135);
					v140 = bsl_r(v127, orr_r(v133, cne_r(v137, splat(0u32 as u32))), v125);
					v143 = v140;
					break 'b7;
				} else {
					v143 = v125;
					break 'b7;
				}
			}
			v144 = v143;
			v145 = and_r(v86, v144);
			v146 = orr_r(v85, v145);
			v147 = bic_r(v86, v146);
			v148 = any(&v147);
			if v148 {
				v151 = lda_u32(add64(v99, splat64(0u64 as u64)), v147);
				v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v151);
				v154 = lda_u32(add64(v99, splat64(8u64 as u64)), v147);
				v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v154);
				v157 = lda_u32(add64(v99, splat64(12u64 as u64)), v147);
				v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v157);
				v160 = lda_u32(add64(v99, splat64(52u64 as u64)), v147);
				v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v160);
				v163 = lda_u32(add64(v99, splat64(4u64 as u64)), v147);
				v164 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v163);
				v166 = lda_u32(add64(v99, splat64(16u64 as u64)), v147);
				v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v166);
				v168 = add64(v164, splat64(324u64 as u64));
				v169 = lda_u32(v168, v147);
				v176 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v169, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v147);
				v179 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v180 = and_r(v147, v179);
				v181 = orr_r(v146, v180);
				v182 = bic_r(v147, v181);
				v183 = any(&v182);
				if v183 {
					'b14: {
						v186 = lda_u32(v105, v182);
						v188 = lda_u32(add64(v105, splat64(12u64 as u64)), v182);
						v189 = (words1(v186)[first(&v182)] as u32);
						v190 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
						v191 = lda_u32(v168, v182);
						v198 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v118), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
						v199 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v198, v186);
						v201 = lda_u32(add64(v167, splat64(320u64 as u64)), v182);
						v202 = sub_r(v201, splat(1u32 as u32));
						v203 = fla(cx.fp as u64 + 22784, 48);
						v205 = lda_u32(add64(v99, splat64(56u64 as u64)), v182);
						v206 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v205);
						v208 = lda_u32(add64(v99, splat64(60u64 as u64)), v182);
						v209 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v208);
						v210 = fla(cx.fp as u64 + 24320, 48);
						v211 = (l64(v206)[first(&v182)] as u64);
						v213 = eq64(v206, splat64(v211 as u64));
						v214 = bic_r(v182, v213);
						v215 = (l64(v209)[first(&v182)] as u64);
						v217 = eq64(v209, splat64(v215 as u64));
						v218 = bic_r(v182, v217);
						v219 = orr_r(v214, v218);
						v220 = any(&v219);
						if v220 {
							v223 = (l64(v99)[first(&v182)] as u64);
							v224 = (words1(v188)[first(&v182)] as u32);
							ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v223, v206, v209, 5u32, v224, 2u32);
							v226 = fla(cx.fp as u64 + 36352, 48);
							cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 36352), &v182, 48);
							break 'b14;
						} else {
							v229 = (l64(v99)[first(&v182)] as u64);
							v230 = (words1(v188)[first(&v182)] as u32);
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v229, v211, v215, 5u32, v230, 2u32);
							v232 = (cx.fp as u64 + 36352);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v232 as u64); 16], &v182, 48);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 24320), &v182, 48);
					v236 = lda_u32(v168, v182);
					v243 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v236, v118), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
					v244 = v243;
					v245 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
					v246 = cne_r(v245, splat(4294967295u32 as u32));
					v247 = (words1(v188)[first(&v182)] as u32);
					v248 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189, v247);
					v249 = i9235914ed07aec4b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248);
					v250 = and_r(v249, v202);
					(v252, v253, v254, v255, v256, v257) = (v182, splat(0u32 as u32), v250, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v46);
					'l15: loop {
						'b20: {
							v258 = any(&v252);
							if v258 {
								v264 = cle_r(v253, v202);
								v265 = and_r(v252, v264);
								v266 = any(&v265);
								if v266 {
									'b25: {
										v269 = add64(v167, splat64(384u64 as u64));
										v272 = add64(v269, cat_w(mul_r(splat(16u32 as u32), v254), R([vdupq_n_u32(0); 1])));
										v273 = { let a = l64(v272); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v265); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v274 = bsl_r(v265, v273, v255);
										v276 = ceq_r(v274, splat(0u32 as u32));
										v277 = and_r(v265, v276);
										v278 = any(&v277);
										if v278 {
											v282 = { let a = l64(v272); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v118, splat(1u32 as u32))); let b = bits(&v277); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v283 = bsl_r(v277, v282, v274);
											v286 = v283;
											break 'b25;
										} else {
											v286 = v274;
											break 'b25;
										}
									}
									'b31: {
										v288 = ceq_r(v286, splat(0u32 as u32));
										v289 = and_r(v265, v288);
										v290 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v256);
										v291 = orr_r(v257, v289);
										v292 = bic_r(v265, v291);
										v293 = bic_r(v292, v181);
										v294 = any(&v293);
										if v294 {
											v296 = sub_r(v286, splat(1u32 as u32));
											v297 = (words1(v186)[first(&v293)] as u32);
											v298 = (words1(v188)[first(&v293)] as u32);
											v299 = i024295ee5e53d1fa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v293, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248, v296, v297, v298);
											v300 = v299;
											v301 = and_r(v293, v300);
											v302 = orr_r(v291, v301);
											v303 = bic_r(v293, v302);
											v304 = bic_r(v303, v181);
											v307 = bsl_r(v304, and_r(add_r(v254, splat(1u32 as u32)), v202), v254);
											(v310, v311) = (v302, v307);
											break 'b31;
										} else {
											(v310, v311) = (v291, v254);
											break 'b31;
										}
									}
									v312 = bic_r(v265, v310);
									v313 = bic_r(v312, v181);
									v314 = any(&v313);
									if v314 {
										v317 = bsl_r(v313, add_r(v253, splat(1u32 as u32)), v253);
										(v252, v253, v254, v255, v256, v257) = (v313, v317, v311, v274, v290, v310);
										continue 'l15;
									} else {
										(v260, v261) = (v311, v290);
										break 'b20;
									}
								} else {
									(v260, v261) = (v254, v256);
									break 'b20;
								}
							} else {
								(v260, v261) = (v254, v256);
								break 'b20;
							}
						}
						if v183 {
							'b30: {
								v320 = v246;
								v321 = and_r(v182, v320);
								v322 = bic_r(v182, v320);
								v323 = any(&v321);
								if v323 {
									v326 = add64(v167, splat64(384u64 as u64));
									v331 = add64(v326, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v260), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let a = l64(v331); let xs = words1(v244); let ys = [0; 16]; let b = bits(&v321); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v336 = v261;
									break 'b30;
								} else {
									v336 = splat(if v60 { u32::MAX } else { 0 });
									break 'b30;
								}
							}
							'b38: {
								v337 = any(&v322);
								if v337 {
									'b39: {
										v339 = and_r(v248, splat(2147483647u32 as u32));
										v341 = add_r(mul_r(v188, splat(8u32 as u32)), v339);
										v343 = lda_u32(add64(v161, splat64(324u64 as u64)), v322);
										v349 = lda_u32(add64(v161, cat_w(add_r(add_r(v343, mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v322);
										v350 = cne_r(v349, splat(0u32 as u32));
										v351 = v350;
										v352 = and_r(v322, v351);
										v353 = any(&v352);
										if v353 {
											v362 = add64(v167, splat64(384u64 as u64));
											v367 = add64(v362, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v260), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v368 = i2fa30ab67d3014e6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v352, splat64(v76 as u64), v152, v161, v203, v164, v118);
											{ let a = l64(v367); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v368)))); let ys = [0; 16]; let b = bits(&v352); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b39;
										} else {
											break 'b39;
										}
									}
									v375 = ceq_r(v261, R([vdupq_n_u32(0); 1]));
									v376 = and_r(v322, v375);
									v377 = bic_r(v322, v375);
									v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
									v379 = any(&v377);
									if v379 {
										'b48: {
											v381 = and_r(v377, v351);
											v382 = fla(cx.fp as u64 + 22816, 48);
											v383 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
											v386 = and_r(v350, cne_r(v383, splat(0u32 as u32)));
											v387 = and_r(v377, v386);
											v388 = bic_r(v377, v386);
											v389 = any(&v387);
											if v389 {
												'b49: {
													v392 = fla(cx.fp as u64 + 27904, 128);
													v393 = ib6f24230e7253e04(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v387, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v392);
													v394 = i08531945d716efa3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v387, splat64(v76 as u64), v161, v203, v339, v392, v393);
													v395 = cne_r(v190, splat(4294967295u32 as u32));
													v396 = v395;
													v397 = and_r(v387, v396);
													v398 = any(&v397);
													if v398 {
														v404 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v190);
														v406 = bsl_r(v397, cne_r(v404, splat(4294967295u32 as u32)), v395);
														v409 = v406;
														break 'b49;
													} else {
														v409 = v395;
														break 'b49;
													}
												}
												v411 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v412 = and_r(v387, v411);
												v413 = bic_r(v387, v411);
												v414 = ceq_r(v394, splat(0u32 as u32));
												v416 = bsl_r(v412, and_r(v414, v409), v378);
												v417 = any(&v413);
												if v417 {
													v419 = v414;
													v420 = and_r(v413, v419);
													v421 = bic_r(v413, v419);
													v423 = bsl_r(v420, ceq_r(v409, R([vdupq_n_u32(0); 1])), v416);
													v424 = any(&v421);
													if v424 {
														'b61: {
															v428 = ceq_r(and_r(v394, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v429 = v428;
															v430 = and_r(v421, v429);
															v431 = any(&v430);
															if v431 {
																v434 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v76 as u64); 16], &v430, 176);
																v436 = fla(cx.fp as u64 + 38912, 48);
																cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 22784), &v430, 48);
																v438 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
																v439 = fla(cx.fp as u64 + 38936, 48);
																v440 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
																v445 = lda_u32(add64(v438, mul64(cat_w(add_r(v440, v339), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v430);
																v446 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v430, v434, v445);
																v448 = sub_r(and_r(v394, splat(268435455u32 as u32)), splat(1u32 as u32));
																v450 = lda_u64(add64(v446, splat64(600u64 as u64)), v430);
																v456 = lda_u32(add64(v446, add64(v450, cat_w(mul_r(splat(4u32 as u32), v448), R([vdupq_n_u32(0); 1])))), v430);
																v458 = bsl_r(v430, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v428);
																v461 = v458;
																break 'b61;
															} else {
																v461 = v428;
																break 'b61;
															}
														}
														v462 = bsl_r(v421, v461, v423);
														v401 = v462;
														break 'b48;
													} else {
														v401 = v423;
														break 'b48;
													}
												} else {
													v401 = v416;
													break 'b48;
												}
											} else {
												v401 = v378;
												break 'b48;
											}
										}
										v402 = any(&v388);
										if v402 {
											'b58: {
												v464 = ceq_r(v190, splat(4294967295u32 as u32));
												v465 = v464;
												v466 = bic_r(v388, v465);
												v467 = any(&v466);
												if v467 {
													v470 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v466, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v190);
													v471 = cne_r(v470, splat(4294967295u32 as u32));
													v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v473 = and_r(v471, splat(1));
													v476 = bsl_r(v466, ceq_r(v473, and_r(v472, splat(1))), v464);
													v479 = v476;
													break 'b58;
												} else {
													v479 = v464;
													break 'b58;
												}
											}
											v480 = bsl_r(v388, v479, v401);
											v356 = v480;
											break 'b38;
										} else {
											v356 = v401;
											break 'b38;
										}
									} else {
										v356 = v378;
										break 'b38;
									}
								} else {
									v356 = v336;
									break 'b38;
								}
							}
							v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
							v359 = and_r(v182, v358);
							v360 = any(&v359);
							if v360 {
								v482 = lda_u32(v168, v359);
								sta_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v482, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v359, splat(1879048191u32 as u32));
								return ;
							} else {
								return ;
							}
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
	} else {
		i09c22e30f1ad0e57(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v16, a0, a1, a2, v70, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eb7e6db30a1fe54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u32;
	let mut v156: u64;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	v7 = k;
	v49 = (l64(a3)[first(&v7)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v7, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 40960);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v7, v63);
		v65 = bic_r(v7, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 48);
					v131 = lda_u32(add64(v78, splat64(4u64 as u64)), v126);
					v132 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v55, v131);
					v134 = lda_u32(add64(v84, splat64(12u64 as u64)), v126);
					v136 = lda_u32(add64(v84, splat64(8u64 as u64)), v126);
					v137 = fla(cx.fp as u64 + 21504, 48);
					v138 = (l64(v132)[first(&v126)] as u64);
					v140 = eq64(v132, splat64(v138 as u64));
					v141 = bic_r(v126, v140);
					v142 = any(&v141);
					if v142 {
						v145 = (l64(v78)[first(&v126)] as u64);
						v146 = (words1(v134)[first(&v126)] as u32);
						v147 = (words1(v136)[first(&v126)] as u32);
						ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v145, v132, splat64(0u64 as u64), 2u32, v146, v147);
						v149 = fla(cx.fp as u64 + 27136, 48);
						cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 27136), &v126, 48);
						break 'b12;
					} else {
						v152 = (l64(v78)[first(&v126)] as u64);
						v153 = (words1(v134)[first(&v126)] as u32);
						v154 = (words1(v136)[first(&v126)] as u32);
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v152, v138, 0u64, 2u32, v153, v154);
						v156 = (cx.fp as u64 + 27136);
						cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v156 as u64); 16], &v126, 48);
						break 'b12;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 21504), &v126, 48);
				v160 = i0f24dbdc281e5fe8(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v126, v129, v97);
				v162 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
				v163 = and_r(v126, v162);
				v164 = orr_r(v125, v163);
				v165 = bic_r(v126, v164);
				v166 = any(&v165);
				if v166 {
					v169 = lda_u32(add64(v78, splat64(40u64 as u64)), v165);
					v170 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v165, v55, v169);
					v172 = { let a = l64(add64(v170, splat64(320u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v165); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					sta_u32(add64(v170, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v172)), R([vdupq_n_u32(0); 1]))), v165, v97);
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
		i445853c16102cce8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ec0e61ecf67ed90(cx: Cx) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v103 = (cx.fp as u64 + 59904);
	{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v20, v18, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v20, v18, v106);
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
			v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, v173);
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v14, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, v181);
			v184 = (((v179.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v185 = (v184 as u32);
			v190 = (((v174.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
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
							v210 = bsl_r(v202, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v193);
							v214 = add_r(v210, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v200), splat(0u32 as u32))));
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
							v251 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(16 * r), v.0[r]); } }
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
											v274 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v276 = clt_r(v273, v274);
											v277 = and_r(v266, v276);
											v278 = bic_r(v266, v276);
											v279 = ld_u32(base_on(&v277, 0u64.wrapping_add((v49 as u64))), ix_on(v277, v255), 4);
											v280 = bsl_r(v277, v279, v256);
											v281 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v282 = bsl_r(v278, v281, v280);
											{ let i = words1(iota(0)); stj_u32(v266, v282, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
								v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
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
								v305 = fla(cx.fp as u64 + 37376, 4);
								{ let i = words1(iota(0)); stj_u32(v297, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v307 = fla(cx.fp as u64 + 30720, 200);
								v308 = fla(cx.fp as u64 + 37120, 4);
								v309 = i26f75dee965b2049(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, splat64(v100 as u64), v114, v117, splat(v196 as u32), v307, v308);
								v310 = fla(cx.fp as u64 + 37888, 136);
								zrob((cx.fp as u64 + 37888), &v297, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v297, 32);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v314 = fla(cx.fp as u64 + 37920, 136);
								zro(at((cx.fp as u64 + 37920), iota(0), 136), &v297, 32);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37920)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v317 = fla(cx.fp as u64 + 37952, 136);
								zro(at((cx.fp as u64 + 37952), iota(0), 136), &v297, 64);
								{ let i = words1(iota(0)); stj_u64(v297, splat64(0u64 as u64), |j| (((cx.fp as u64 + 37952)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v320 = fla(cx.fp as u64 + 38016, 136);
								{ let i = words1(iota(0)); stj_u8(v297, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 38016)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 38020, 136);
								{ let i = words1(iota(0)); stj_u32(v297, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 38020)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v324 = v174.wrapping_add(328u64);
								v325 = (words1(v309)[first(&v297)] as u32);
								v326 = i6789742892b8fb0c(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, v307, v310, splat(v325 as u32), v305);
								(((v324 as u64)) as *mut u32).write_unaligned((words1(v326)[last(&v297)] as u32));
								v328 = v174.wrapping_add(320u64);
								v329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(16 * r))));
								v330 = (((cx.fp as u64 + 37376).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v328 as u64)) as *mut u64).write_unaligned(((v330 as u64)));
								v333 = v174.wrapping_add(332u64);
								v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37120)) as *const u32).add(16 * r))));
								v335 = (((cx.fp as u64 + 37120).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v333 as u64)) as *mut u32).write_unaligned(v335);
								v337 = v174.wrapping_add(344u64);
								v338 = fla(cx.fp as u64 + 30888, 200);
								v339 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 200);
								v340 = (((cx.fp as u64 + 30888).wrapping_add(first(&v297) as u64 * 200)) as *const i64).read_unaligned();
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
									v351 = fla(cx.fp as u64 + 30720, 32);
									sta_u32(add64(v351, mul64(cat_w(v350, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v349, splat(0u32 as u32));
									v356 = bic_r(v349, v302);
									v357 = any(&v356);
									if v357 {
										v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
										if v357 {
											v367 = (words1(v364)[first(&v356)] as u32);
											if ((v367 < 8u32)) {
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
															v450 = bsl_r(v423, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v403);
															v454 = add_r(v450, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v400), splat(v404 as u32))));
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
														v464 = fla(cx.fp as u64 + 32768, 8);
														v465 = and_r(v98, splat(15));
														v466 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
														v467 = v99.checked_div(16u32).unwrap_or(0);
														if ((v467 <= 1u32)) {
															'b107: {
																v470 = fla(cx.fp as u64 + 45056, 4);
																{ let i = words1(iota(0)); stj_u32(v359, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
															{ let i = words1(iota(0)); stj_u32(v359, v498, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v500 = bsl_r(v359, v493, v410);
															v501 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words1(iota(0)); stj_u32(v359, sub_r(v500, v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v504 = fla(cx.fp as u64 + 44804, 8);
															v505 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
															v506 = (((cx.fp as u64 + 45056).wrapping_add(first(&v359) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v359, splat(v506 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v508 = fla(cx.fp as u64 + 46080, 8);
															cpyb((cx.fp as u64 + 46080), (cx.fp as u64 + 44800), &v359, 8);
															(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v494, v495, v496, v498, v500, v411, v412, v413, v414, v415, v416, v417, v418, v419);
															break 'b110;
														} else {
															if v391 {
																'b118: {
																	v540 = fla(cx.fp as u64 + 45056, 4);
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
																	{ let i = words1(iota(0)); stj_u32(v359, v565, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v568 = ceq_r(v465, splat(15u32 as u32));
																	v569 = and_r(v359, v568);
																	v570 = any(&v569);
																	if v570 {
																		v584 = add64(splat64(v49 as u64), mul64(cat_w(v466, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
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
																		v640 = fla(cx.fp as u64 + 44800, 8);
																		v641 = sub_r(v639, v601);
																		v643 = { let v = words1(v641); let l = words1(and_r(v466, splat(15u32 as u32))); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v644 = bsl_r(v359, v643, v418);
																		v645 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v644, v645), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v649 = fla(cx.fp as u64 + 44804, 8);
																		v650 = { let v = words1(v639); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v651 = bsl_r(v359, v650, v419);
																		{ let i = words1(iota(0)); stj_u32(v359, v651, |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
																		v667 = fla(cx.fp as u64 + 44800, 8);
																		v671 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v359, v466), 4);
																		v672 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v671, v672), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v676 = fla(cx.fp as u64 + 44804, 8);
																		v680 = (((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v359, splat(v680 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v414, v415, v416, v417, v418, v419);
																		break 'b167;
																	}
																}
																v613 = fla(cx.fp as u64 + 44800, 8);
																v614 = fla(cx.fp as u64 + 46080, 8);
																cpyb((cx.fp as u64 + 46080), (cx.fp as u64 + 44800), &v359, 8);
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v563, v564, v565, v606, v607, v608, v609, v610, v611);
																break 'b110;
															} else {
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419);
																break 'b110;
															}
														}
													}
													'b133: {
														v535 = fla(cx.fp as u64 + 46080, 8);
														v536 = fla(cx.fp as u64 + 33024, 8);
														cpyb((cx.fp as u64 + 33024), (cx.fp as u64 + 46080), &v359, 8);
														cpyb((cx.fp as u64 + 32768), (cx.fp as u64 + 33024), &v359, 8);
														if v425 {
															v714 = bsl_r(v423, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v420);
															v718 = add_r(v714, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v400), splat(v404 as u32))));
															v720 = add64(splat64(v174 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
															v721 = fla(cx.fp as u64 + 30720, 32);
															v723 = ((v404 as u64)).wrapping_mul(4u64);
															v725 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v723 as u64))) as *const u8, iota(0), 32);
															v726 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 8);
															{ let i = words1(v718); stj_u32(v423, add_r(v725, v726), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v731 = v714;
															break 'b133;
														} else {
															v731 = v420;
															break 'b133;
														}
													}
													v732 = fla(cx.fp as u64 + 30720, 32);
													v734 = ((v404 as u64)).wrapping_mul(4u64);
													v735 = add64(v732, splat64(v734 as u64));
													v736 = fla(cx.fp as u64 + 32772, 8);
													v737 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 8);
													v738 = (((cx.fp as u64 + 32772).wrapping_add(first(&v359) as u64 * 8)) as *const u32).read_unaligned();
													v739 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v734 as u64))) as *const u8, iota(0), 32);
													{ let i = words1(iota(0)); stj_u32(v359, add_r(v739, splat(v738 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v734 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
													if v391 {
														v743 = v404.wrapping_add(1u32);
														if v391 {
															if ((v743 < 8u32)) {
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
													v764 = fla(cx.fp as u64 + 30720, 32);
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
														v788 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, v100, v787);
														v789 = lda_u32(v767, v758);
														v790 = (words1(v789)[first(&v758)] as u32);
														v791 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, splat64(v788 as u64), v790);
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
														if ((v825 < 8u32)) {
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
														v853 = 400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
														v854 = bsl_r(v846, splat(v853 as u32), v847);
														v857 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v832), v848));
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
															if ((v897 < 8u32)) {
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

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ec7e98e00f81ec7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = id0b0de9c87cdbc5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

