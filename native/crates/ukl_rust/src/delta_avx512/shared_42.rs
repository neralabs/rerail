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
pub(super) unsafe fn iad7943a550de7e33(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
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
	v44 = (l64(a0)[first(&v13) & 15] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v13, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((cx.fp as u64).wrapping_add(512), 80);
			v51 = fla((cx.fp as u64).wrapping_add(3072), 80);
			if v48 {
				i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			} else {
				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
				v60 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(308u64 as u64)), v13, a1);
		v68 = add64(a0, splat64(312u64 as u64));
		v69 = fla((cx.fp as u64).wrapping_add(564), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		sta_u32(v68, v13, v70);
		v72 = add64(a0, splat64(324u64 as u64));
		v73 = fla((cx.fp as u64).wrapping_add(556), 80);
		v74 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		sta_u32(v72, v13, v74);
		v76 = add64(a0, splat64(328u64 as u64));
		v77 = fla((cx.fp as u64).wrapping_add(560), 80);
		v78 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		sta_u32(v76, v13, v78);
		v80 = add64(a0, splat64(316u64 as u64));
		sta_u32(v80, v13, splat(2u32 as u32));
		v82 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v83 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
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
				v96 = fla((cx.fp as u64).wrapping_add(576), 80);
				v97 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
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
							v119 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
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
						v140 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v142 = lda_u32(add64(v140, splat64(632u64 as u64)), v137);
						sta_u32(v80, v137, splat(3u32 as u32));
						v144 = add64(a0, splat64(344u64 as u64));
						v146 = v132;
						sta_u64(v144, v137, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v142, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v155 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v156 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v137, a0, 0u32);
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
					v175 = i625c623ad97e92a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v116, a0, a1);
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
									v202 = fla((cx.fp as u64).wrapping_add(568), 80);
									v203 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
									v205 = and_r(v199, clt_r(v194, v203));
									v206 = v205;
									v207 = and_r(v193, v206);
									v208 = any(&v207);
									if v208 {
										v211 = fla((cx.fp as u64).wrapping_add(536), 80);
										v212 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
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
											v274 = fla((cx.fp as u64).wrapping_add(544), 80);
											v275 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v277 = and_r(v271, ne64(v275, splat64(0u64 as u64)));
											v278 = v277;
											v279 = and_r(v262, v278);
											v280 = fla((cx.fp as u64).wrapping_add(552), 80);
											v281 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
											v284 = and_r(v277, cne_r(v281, splat(2u32 as u32)));
											v285 = and_r(v262, v284);
											v286 = any(&v285);
											if v286 {
												v289 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v285);
												v295 = bsl_r(v285, and_r((lo::<1, 2>(shr64(v291, (0u64 as u32) % 64))), splat(15u32 as u32)), v242);
												v296 = i4f10e008b9133b24(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v285, v289, v295);
												v298 = ne64(v296, splat64(0u64 as u64));
												v299 = and_r(v285, v298);
												v300 = any(&v299);
												if v300 {
													'b51: {
														v308 = fla((cx.fp as u64).wrapping_add(6400), 8);
														v309 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, a0, 0u32);
														v310 = fla((cx.fp as u64).wrapping_add(6656), 8);
														v311 = (l64(v296)[first(&v299) & 15] as u64);
														v313 = eq64(v296, splat64(v311 as u64));
														v314 = bic_r(v299, v313);
														v315 = any(&v314);
														if v315 {
															ic38cde4992d0599b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, v296, v309);
															v319 = fla((cx.fp as u64).wrapping_add(10240), 8);
															cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v299, 8);
															break 'b51;
														} else {
															i966f804e0bdc29ca(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, v311, v309);
															v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
															cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v299, 8);
															break 'b51;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v299, 8);
													sta_u32(v80, v299, splat(5u32 as u32));
													v328 = add64(a0, splat64(336u64 as u64));
													v330 = add64(v296, splat64(136u64 as u64));
													v331 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v333 = sub64(v330, v331);
													sta_u32(v328, v299, (lo::<1, 2>(({ let w0 = l64(v333); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
													v337 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
													sta_u32(v72, v299, v337);
													v339 = fla((cx.fp as u64).wrapping_add(6404), 8);
													v340 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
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
												v344 = fla((cx.fp as u64).wrapping_add(8704), 80);
												cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v305, 80);
												v346 = fla((cx.fp as u64).wrapping_add(8768), 80);
												v347 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v348 = v347;
												v349 = and_r(v305, v348);
												v350 = bic_r(v305, v348);
												v351 = bsl_r(v349, splat(0u32 as u32), v244);
												v352 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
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
															v382 = (words1(v369)[first(&v378) & 15] as u32);
															v383 = iee0eee397814bbec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, v50, v382);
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
																				i84e85990c562d0f0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v462, a0, v383);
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
																							v510 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																							v511 = (words1(v483)[first(&v506) & 15] as u32);
																							v512 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v511);
																							v514 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v510, 0u32, v484, v512);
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
																				v488 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																				v489 = (words1(v369)[first(&v477) & 15] as u32);
																				v490 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v477, v488, 0u32, v489, v487);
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
									v540 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
									v541 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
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
													v562 = i56ba93293221cb31(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v556, a0, v50, v561, v194);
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
		iab88614a38a66b41(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7a998fc798ab4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b3: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v22 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v21, a4);
		v23 = (a5 == 6u32);
		if v23 {
			v29 = splat(if v23 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v26 = i5b43cad45b912764(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v22);
			v27 = cne_r(v26, splat(a5 as u32));
			v29 = v27;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = bic_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = (((v13 as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v34 as u32), a3), splat(0u32 as u32))));
			v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v31, v38), 1);
			v42 = idd0228e56226f6a4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, a1, v41);
			v44 = bsl_r(v31, ceq_r(v42, R([vdupq_n_u32(0); 1])), v29);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v29;
			break 'b6;
		}
	}
	v48 = v47;
	v49 = and_r(v1, v48);
	v50 = bic_r(v1, v49);
	return bsl_r(v50, v22, splat(4294967295u32 as u32));
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7c7eae6d767d57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, false);
			v109 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v123);
			i6e6eb095e7c8712e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8e8431316ce06d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = i50a48bbd5bf5cd18(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i845a633be13f91c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad9027f48312d0e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v17 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v25)) as u32), v20);
		v29 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<1, 2>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v7 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words1(v63)[first(&v58) & 15] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (words1(v38)[first(&v67) & 15] as u32);
					v69 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, a0, a1, a2, 4u32, v68);
					v70 = bsl_r(v67, splat(v69 as u32), v60);
					v71 = bic_r(v58, v67);
					(v58, v59, v60) = (v71, v67, v70);
					continue 'l3;
				} else {
					v73 = bsl_r(v44, v60, v41);
					v49 = v73;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1dd914ed1006c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v1 = k;
		v20 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v1, v20), 1);
		v24 = iad2e0df5bdad27f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add_r(a8, splat(8u32 as u32));
			v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v27, v30), 1);
			v34 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v23, v24);
			v35 = fla((cx.fp as u64).wrapping_add(16640), 80);
			idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v34);
			v37 = fla((cx.fp as u64).wrapping_add(28672), 80);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v27, 80);
			v39 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, v35, v24, v33);
			v40 = bsl_w(v27, v39, splat64((0i64 as i64) as u64));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v43;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae27b1d38b4cdad5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae6065fa8434ebce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v100: u32;
	v3 = k;
	v9 = 0u64;
	v14 = and_r(a1, splat(15));
	v15 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
	v16 = a2.checked_div(16u32).unwrap_or(0);
	(v18, v19) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v20 = id2959aa9ba3f16ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v18, v19);
			v22 = cge_r(v14, splat(v19 as u32));
			v23 = and_r(v3, v22);
			v25 = bsl_w(v23, add64(v18, v20), v18);
			v26 = any(&v3);
			if v26 {
				v33 = v19.wrapping_shl(1u32 as u32);
				if v26 {
					if ((v33 < 16u32)) {
						(v18, v19) = (v25, v33);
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
		'b11: {
			v29 = ceq_r(v14, splat(15u32 as u32));
			v30 = and_r(v3, v29);
			v31 = any(&v30);
			if v31 {
				v41 = mul_r(splat(2u32 as u32), v15);
				v44 = add64(splat64(a3 as u64), mul64(cat_w(v41, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v41); stj_u32(v30, (lo::<1, 2>(v25)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = add_r(v41, splat(1u32 as u32));
				v50 = add64(splat64(a3 as u64), mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v47); stj_u32(v30, (lo::<1, 2>(shr64(v25, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v16)) {
				(v59, v60, v61, v62) = (0u32, splat64(v9 as u64), splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v59);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v59 as u32), v15);
					v79 = and_r(v3, v78);
					v80 = bic_r(v3, v78);
					v82 = bsl_w(v80, splat64(0u64 as u64), bsl_w(v79, splat64(v76 as u64), v60));
					v83 = add64(v61, v82);
					v84 = v62.wrapping_add(v76);
					if v26 {
						v100 = v59.wrapping_add(1u32);
						if v26 {
							if ((v100 < v16)) {
								(v59, v60, v61, v62) = (v100, v82, v83, v84);
								continue 'l14;
							} else {
								(v86, v87) = (v83, v84);
								break 'b15;
							}
						} else {
							(v86, v87) = (v83, v84);
							break 'b15;
						}
					} else {
						(v86, v87) = (v83, v84);
						break 'b15;
					}
				}
			} else {
				(v86, v87) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v89 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words1(iota(0)); stj_u64(v3, sub64(add64(v86, v25), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v93 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v87 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v95 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae679312cf617f60(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae7b2d49bd0f0006(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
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
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v227: bool;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v214: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	v15 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v15, v99);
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
		v110 = and_r(v15, v109);
		v111 = bic_r(v15, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b28: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b28;
								} else {
									v194 = 0u32;
									break 'b28;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b29: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b29;
								} else {
									v214 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v216 = v214;
									break 'b29;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			(v225, v226) = (v111, splat(0u32 as u32));
			'l16: loop {
				'b27: {
					v227 = any(&v225);
					if v227 {
						v244 = clt_r(v226, splat(v135 as u32));
						v245 = and_r(v225, v244);
						v246 = any(&v245);
						if v246 {
							v250 = add_r(v140, mul_r(splat(4u32 as u32), v226));
							{ let i = words1(v250); stj_u32(v245, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v254 = bic_r(v245, v110);
							v255 = any(&v254);
							if v255 {
								v259 = bsl_r(v254, add_r(v226, splat(1u32 as u32)), v226);
								(v225, v226) = (v254, v259);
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
				v229 = add_r(v140, splat(0u32 as u32));
				{ let i = words1(v229); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v233 = add_r(v140, splat(4u32 as u32));
				{ let i = words1(v233); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v237 = add_r(v140, splat(8u32 as u32));
				{ let i = words1(v237); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v135 > 4u32)) {
					v262 = add_r(v140, splat(16u32 as u32));
					{ let i = words1(v262); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf02a7dbb201c995(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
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
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf053803324a4fe1(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	iacbce364235edcc8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf50a313f1e82a51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf524eace646214a(cx: Cx) {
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
	ic0369efc3e92fe84(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafcc74ea0fe6a017(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = iacd0c9daa7c1be14(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i727ad6b3c5b5565d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib031014ef84eebf6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v47: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v76: u32;
	'b3: {
		v4 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(7628);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
		v25 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v47 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v38 = (((v17 as u64)) as *const u64).read_unaligned();
				core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v40 = (((v30 as u64)) as *const u64).read_unaligned();
				v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v44 = (((v38.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v44 < v42)) {
					v51 = v42;
					break 'b6;
				} else {
					v51 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v52 = (((v17 as u64)) as *const u64).read_unaligned();
				v53 = (cx.fp as u64).wrapping_add(25088);
				i6cb94079c153e2b7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v11);
				v55 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
				v57 = (((v53 as u64)) as *const u32).read_unaligned();
				v58 = (cx.fp as u64).wrapping_add(32000);
				i6cb94079c153e2b7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v11);
				core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
				v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v63 = v57.wrapping_add(v62);
				core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v65 = (((v30 as u64)) as *const u64).read_unaligned();
				v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v68 = v63.wrapping_mul(v67);
				v70 = (((v52.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v70 < v68)) {
					v75 = v68;
					break 'b9;
				} else {
					v75 = 0u32;
					break 'b9;
				}
			}
			v76 = v51.wrapping_add(v75);
			v47 = v76;
			break 'b3;
		}
	}
	return v47;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07f444418e51258(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib08b9e40c580629b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: u32;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v64: u32;
	let mut v166: u32;
	let mut v164: u32;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: u32;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
							v41 = v101;
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
															(v111, v112) = (v12, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v11);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v11);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v11);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v11);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v11);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, v11);
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v12, v144);
													break 'b28;
												} else {
													v41 = v112;
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v12, v148);
												break 'b30;
											} else {
												v41 = v116;
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v12, v152);
											break 'b29;
										} else {
											v41 = v120;
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v12, v156);
										break 'b31;
									} else {
										v41 = v124;
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = i0984373d4aaf82ff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, v159, a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = if any(&v127) { v166 } else { v128 };
									(v131, v132) = (v12, v167);
									break 'b32;
								} else {
									v41 = v128;
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = iaa45e6f66488ab1c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
								v173 = if any(&v131) { v172 } else { v132 };
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = v55;
								break 'b3;
							}
						} else {
							v41 = v55;
							break 'b3;
						}
					} else {
						v41 = v55;
						break 'b3;
					}
				}
			} else {
				v41 = v55;
				break 'b3;
			}
		}
	}
	return v41;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09915ea77994baa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, splat(0u32 as u32), v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(v42, v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, mul_r(splat(4u32 as u32), v42));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v120 = bsl_r(v89, add_r(v42, splat(1u32 as u32)), v42);
										(v41, v42, v43, v44, v45) = (v89, v120, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib09c392eb358cae3(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib16b9f26fcddf218(cx: Cx) {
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
	ibc1c32653e9c473b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1a3991c0190b643(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e6e8ec5ed7b1b2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				if7e7cc3b3dd90cf2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib204921c8c6ae275(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i361b11684d139d1f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i789b86e59cb749d1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = ib9babe31476d274d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib25110b1c898bef1(cx: Cx) {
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
	i8c81bf1c8dc3369b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2998de619b71e5c(cx: Cx) {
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
	ida2ce315ca7a407b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

