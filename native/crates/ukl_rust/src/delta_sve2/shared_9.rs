//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i197579b3c2668f60(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v11: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v180: u32;
	let mut v181: bool;
	let mut v130: u64;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v150: R<2>;
	let mut v152: u64;
	let mut v161: i64;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v193: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: u64;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v259: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v265: bool;
	let mut v261: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v268: u32;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v278: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v515: bool;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v296: u64;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v311: i64;
	let mut v312: u64;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v319: u64;
	let mut v320: u64;
	let mut v324: u64;
	let mut v325: u64;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v362: R<2>;
	let mut v363: u32;
	let mut v364: R<2>;
	let mut v358: R<2>;
	let mut v330: u64;
	let mut v332: R<4>;
	let mut v334: R<4>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v365: bool;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v499: u32;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: u32;
	let mut v387: R<2>;
	let mut v397: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v414: u32;
	let mut v415: bool;
	let mut v405: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v450: R<2>;
	let mut v426: R<4>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: u64;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v456: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v445: u32;
	let mut v496: u32;
	let mut v481: u32;
	let mut v467: R<4>;
	let mut v461: R<4>;
	let mut v462: u32;
	let mut v468: R<4>;
	let mut v475: u32;
	let mut v479: R<2>;
	let mut v463: i64;
	let mut v465: R<4>;
	let mut v487: u32;
	let mut v490: u32;
	'b3: {
		v11 = k;
		v51 = fla((fp as u64).wrapping_add(512), 80);
		v52 = (fp as u64).wrapping_add(512);
		v53 = (fp as u64).wrapping_add(17920);
		ib96f4408062a99c9(cx, fp.wrapping_add(9216), v11, a0, a1, v52.wrapping_sub(v53));
		v57 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v59 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v61 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v63 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v65 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v67 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v69 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v71 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v73 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
		v74 = a0.wrapping_add(184u64);
		{ let f = at((fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v11) & 7] as *const u8, (v74 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v11)] as u32));
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words2(v69)[last(&v11)] as u32));
		v80 = a0.wrapping_add(328u64);
		(((v80 as u64)) as *mut u32).write_unaligned((words2(v65)[last(&v11)] as u32));
		v82 = a0.wrapping_add(332u64);
		(((v82 as u64)) as *mut u32).write_unaligned((words2(v67)[last(&v11)] as u32));
		v84 = a0.wrapping_add(320u64);
		(((v84 as u64)) as *mut u32).write_unaligned(2u32);
		v86 = ceq_r(v67, v65);
		v87 = v86;
		v88 = bic_r(v11, v87);
		v89 = a0.wrapping_add(304u64);
		v90 = (((base_on(&v88, (v89 as u64)) as u64)) as *const u32).read_unaligned();
		v91 = (v90 == 0u32);
		if v91 {
			v94 = (((base_on(&v88, (a0.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
			v96 = bsl_r(v88, splat(if ((v94 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
			v99 = v96;
			break 'b3;
		} else {
			v99 = splat(if v91 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v101 = orr_r(v86, v99);
	v102 = and_r(v11, v101);
	v103 = bic_r(v11, v102);
	v104 = any(&v103);
	if v104 {
		'b10: {
			v106 = v73;
			v107 = and_r(v103, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v111 == 0u32)) {
					v119 = orr_r(v102, v107);
					v115 = v119;
					break 'b10;
				} else {
					if v108 {
						'b19: {
							v122 = a0.wrapping_add(280u64);
							v123 = (((v122 as u64)) as *const u64).read_unaligned();
							if ((((((v123.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v130 = (((v122 as u64)) as *const u64).read_unaligned();
								v138 = lda_u64(add64(v57, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v130.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v107);
								v141 = v138;
								break 'b19;
							} else {
								v141 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v143 = eq64(v141, splat64(0u64 as u64));
						v144 = and_r(v107, v143);
						v145 = orr_r(v102, v144);
						v146 = bic_r(v107, v145);
						v147 = any(&v146);
						if v147 {
							v150 = lda_u32(add64(v57, splat64(632u64 as u64)), v146);
							(((v84 as u64)) as *mut u32).write_unaligned(3u32);
							v152 = a0.wrapping_add(352u64);
							(((v152 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v150, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v146)] as u64));
							v161 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(9216), v146, a0, 0u32);
							v172 = lda_u32_o(add64(v57, add64(v141, mul64(splat64(4u64 as u64), cat_w(and_r(splat(((((((v161 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v150), R([vdupq_n_u32(0); 2]))))), v146);
							(((v80 as u64)) as *mut u32).write_unaligned((words2(v172)[last(&v146)] as u32));
							v175 = lda_u32(add64(v57, splat64(332u64 as u64)), v146);
							(((v82 as u64)) as *mut u32).write_unaligned((words2(v175)[last(&v146)] as u32));
							v177 = orr_r(v145, v146);
							v115 = v177;
							break 'b10;
						} else {
							v115 = v145;
							break 'b10;
						}
					} else {
						v115 = v102;
						break 'b10;
					}
				}
			} else {
				v115 = v102;
				break 'b10;
			}
		}
		v116 = bic_r(v103, v115);
		v117 = any(&v116);
		if v117 {
			'b20: {
				v180 = (((v89 as u64)) as *const u32).read_unaligned();
				v181 = (v180 != 0u32);
				if v181 {
					v184 = i3c08b8a72d2d9eb5(cx, fp.wrapping_add(9216), v116, a0, a1);
					v185 = ceq_r(v184, R([vdupq_n_u32(0); 2]));
					v188 = v185;
					break 'b20;
				} else {
					v188 = splat(if v181 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v189 = v188;
				v190 = and_r(v116, v189);
				v191 = any(&v190);
				if v191 {
					v193 = (((v80 as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v193);
					v195 = orr_r(v115, v190);
					v198 = v195;
					break 'b25;
				} else {
					v198 = v115;
					break 'b25;
				}
			}
			v199 = bic_r(v116, v198);
			v200 = any(&v199);
			if v200 {
				v202 = i859278c18a2d1f7b(cx, fp.wrapping_add(9216), v199, splat64(a0 as u64), v51);
				v203 = v202;
				v204 = and_r(v199, v203);
				v205 = orr_r(v198, v204);
				v206 = bic_r(v199, v205);
				v207 = any(&v206);
				if v207 {
					v210 = (((v89 as u64)) as *const u32).read_unaligned();
					if ((v210 == 0u32)) {
						return ;
					} else {
						if v207 {
							(v218, v219) = (v206, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v220 = any(&v218);
									if v220 {
										'b40: {
											v222 = (((v89 as u64)) as *const u32).read_unaligned();
											v223 = clt_r(v219, splat(v222 as u32));
											v225 = and_r(v223, clt_r(v219, v71));
											v226 = v225;
											v227 = and_r(v218, v226);
											v228 = any(&v227);
											if v228 {
												v233 = lda_u8(add64(v59, cat_w(v219, R([vdupq_n_u32(0); 2]))), v227);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v243 = bsl_r(v227, ceq_r(v234, and_r((lo::<2, 4>(shrv64(splat64(v236 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v225);
												v246 = v243;
												break 'b40;
											} else {
												v246 = v225;
												break 'b40;
											}
										}
										v247 = v246;
										v248 = and_r(v218, v247);
										v249 = any(&v248);
										if v249 {
											v252 = bsl_r(v248, add_r(v219, splat(1u32 as u32)), v219);
											v253 = bic_r(v248, v205);
											(v218, v219) = (v253, v252);
											continue 'l34;
										} else {
											(v256, v257, v258) = (v206, 0u32, v205);
											break 'b39;
										}
									} else {
										(v256, v257, v258) = (v206, 0u32, v205);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v259 = any(&v256);
										if v259 {
											'b48: {
												v265 = (v257 < 2u32);
												if v265 {
													v268 = (((v89 as u64)) as *const u32).read_unaligned();
													v270 = bsl_r(v256, clt_r(v219, splat(v268 as u32)), splat(if v265 { u32::MAX } else { 0 }));
													v273 = v270;
													break 'b48;
												} else {
													v273 = splat(if v265 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v274 = v273;
											v275 = and_r(v256, v274);
											v276 = any(&v275);
											if v276 {
												'b58: {
													v278 = (v257 == 1u32);
													if v278 {
														v281 = (((v89 as u64)) as *const u32).read_unaligned();
														v283 = bsl_r(v275, splat(if ((v281 == 1u32)) { u32::MAX } else { 0 }), splat(if v278 { u32::MAX } else { 0 }));
														v286 = v283;
														break 'b58;
													} else {
														v286 = splat(if v278 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v288 = and_r(v286, ne64(v61, splat64(0u64 as u64)));
													v291 = and_r(v288, cne_r(v63, splat(2u32 as u32)));
													v292 = and_r(v275, v291);
													v293 = any(&v292);
													if v293 {
														v296 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v300 = i2859f4fe16c9440d(cx, fp.wrapping_add(9216), v292, v61, splat(((((v296.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v302 = ne64(v300, splat64(0u64 as u64));
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															'b73: {
																v311 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(9216), v303, a0, 0u32);
																v312 = (l64(v300)[first(&v303) & 7] as u64);
																v314 = eq64(v300, splat64(v312 as u64));
																v315 = bic_r(v303, v314);
																v316 = any(&v315);
																if v316 {
																	v319 = (fp as u64).wrapping_add(6400);
																	v320 = (fp as u64).wrapping_add(10752);
																	i8d2097e4edf05787(cx, fp.wrapping_add(9216), v303, v300, splat64(v311 as u64), v319.wrapping_sub(v320));
																	break 'b73;
																} else {
																	v324 = (fp as u64).wrapping_add(6400);
																	v325 = (fp as u64).wrapping_add(10752);
																	i69cb85b2f9f096ba(cx, fp.wrapping_add(9216), v303, v312, v311, v324.wrapping_sub(v325));
																	break 'b73;
																}
															}
															(((v84 as u64)) as *mut u32).write_unaligned(5u32);
															v330 = a0.wrapping_add(340u64);
															v332 = add64(v300, splat64(136u64 as u64));
															v334 = sub64(v332, v61);
															(((v330 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(({ let w0 = l64(v334); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))))[last(&v303)] as u32));
															v338 = fla((fp as u64).wrapping_add(6400), 8);
															v339 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v80 as u64)) as *mut u32).write_unaligned((words2(v339)[last(&v303)] as u32));
															v341 = fla((fp as u64).wrapping_add(6404), 8);
															v342 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v82 as u64)) as *mut u32).write_unaligned((words2(v342)[last(&v303)] as u32));
															v344 = orr_r(v258, v303);
															v307 = v344;
															break 'b68;
														} else {
															v307 = v258;
															break 'b68;
														}
													} else {
														v307 = v258;
														break 'b68;
													}
												}
												'b75: {
													v308 = bic_r(v275, v307);
													v309 = any(&v308);
													if v309 {
														v346 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v308, 80);
														v348 = fla((fp as u64).wrapping_add(9280), 80);
														v349 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v350 = v349;
														v351 = bic_r(v308, v350);
														v352 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v354 = lda_u32(add64(v352, splat64(36u64 as u64)), v351);
														v355 = bsl_r(v351, v354, splat(0u32 as u32));
														(v362, v363, v364) = (v308, 0u32, v307);
														'l74: loop {
															v365 = any(&v362);
															if v365 {
																v368 = clt_r(splat(v363 as u32), v355);
																v369 = and_r(v362, v368);
																v370 = any(&v369);
																if v370 {
																	'b84: {
																		v373 = ic20a5ce629f1123d(cx, fp.wrapping_add(9216), v369, v51, v363);
																		v375 = lda_u32(add64(v373, splat64(0u64 as u64)), v369);
																		v377 = lda_u32(add64(v373, splat64(4u64 as u64)), v369);
																		v378 = (v257 == 0u32);
																		if v378 {
																			v381 = ceq_r(v377, splat(2u32 as u32));
																			v382 = v381;
																			v383 = and_r(v369, v382);
																			v384 = (((base_on(&v383, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v387 = and_r(and_r(v381, cge_r(v375, splat(v384 as u32))), splat(1));
																			v397 = v387;
																			break 'b84;
																		} else {
																			v389 = ceq_r(v377, splat(0u32 as u32));
																			v390 = v389;
																			v391 = and_r(v369, v390);
																			v392 = (((base_on(&v391, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v395 = and_r(and_r(v389, ceq_r(v375, splat(v392 as u32))), splat(1));
																			v397 = v395;
																			break 'b84;
																		}
																	}
																	v398 = cne_r(v397, R([vdupq_n_u32(0); 2]));
																	(v400, v401, v402) = (v369, 0u32, v398);
																	'l85: loop {
																		'b90: {
																			v403 = any(&v400);
																			if v403 {
																				'b91: {
																					v414 = (((v89 as u64)) as *const u32).read_unaligned();
																					v415 = (v401 < v414);
																					if v415 {
																						v418 = bsl_r(v400, v402, splat(if v415 { u32::MAX } else { 0 }));
																						v421 = v418;
																						break 'b91;
																					} else {
																						v421 = splat(if v415 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v422 = v421;
																				v423 = and_r(v400, v422);
																				v424 = any(&v423);
																				if v424 {
																					v426 = add64(v373, splat64(8u64 as u64));
																					v430 = lda_u16(add64(v426, splat64(((2u32.wrapping_mul(v401) as u64)) as u64)), v423);
																					v431 = v430;
																					v433 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v440 = bsl_r(v423, ceq_r(v431, splat(((((v433.wrapping_shr(((4u32.wrapping_mul(v401) as u64)) as u32) as u32)) & 15u32)) as u32)), v402);
																					v441 = bic_r(v423, v364);
																					v442 = any(&v441);
																					if v442 {
																						v445 = v401.wrapping_add(1u32);
																						(v400, v401, v402) = (v441, v445, v440);
																						continue 'l85;
																					} else {
																						v405 = v440;
																						break 'b90;
																					}
																				} else {
																					v405 = v402;
																					break 'b90;
																				}
																			} else {
																				v405 = v402;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v406 = bic_r(v369, v364);
																			v408 = ceq_r(v405, R([vdupq_n_u32(0); 2]));
																			v409 = and_r(v406, v408);
																			v410 = bic_r(v406, v409);
																			v411 = bic_r(v410, v364);
																			v412 = any(&v411);
																			if v412 {
																				if v378 {
																					(((v84 as u64)) as *mut u32).write_unaligned(4u32);
																					i91be61d1a2d98da3(cx, fp.wrapping_add(9216), v411, splat64(a0 as u64), v373);
																					v456 = orr_r(v364, v411);
																					v450 = v456;
																					break 'b98;
																				} else {
																					if v412 {
																						'b109: {
																							if v412 {
																								v481 = (((v89 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v481)) {
																									(v461, v462) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v463 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(9216), v411, a0, v462);
																										v465 = i39677bf322b423d6(cx, fp.wrapping_add(9216), v411, v57, 0u32, v461, splat64(((v463 as u64)) as u64));
																										if v412 {
																											v487 = v462.wrapping_add(1u32);
																											if v412 {
																												v490 = (((v89 as u64)) as *const u32).read_unaligned();
																												if ((v487 < v490)) {
																													(v461, v462) = (v465, v487);
																													continue 'l110;
																												} else {
																													v467 = v465;
																													break 'b109;
																												}
																											} else {
																												v467 = v465;
																												break 'b109;
																											}
																										} else {
																											v467 = v465;
																											break 'b109;
																										}
																									}
																								} else {
																									v467 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v467 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v468 = i9e3177730ae5fc3d(cx, fp.wrapping_add(9216), v411, v57, 0u32, v363, v467);
																						(((v84 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v363);
																						(((v80 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v468, (32u64 as u32) % 64))))[last(&v411)] as u32));
																						v475 = (((v80 as u64)) as *const u32).read_unaligned();
																						(((v82 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v475 as u32), (lo::<2, 4>(v468))))[last(&v411)] as u32));
																						v479 = orr_r(v364, v411);
																						v450 = v479;
																						break 'b98;
																					} else {
																						v450 = v364;
																						break 'b98;
																					}
																				}
																			} else {
																				v450 = v364;
																				break 'b98;
																			}
																		}
																		v451 = bic_r(v369, v450);
																		v452 = any(&v451);
																		if v452 {
																			v496 = v363.wrapping_add(1u32);
																			(v362, v363, v364) = (v451, v496, v450);
																			continue 'l74;
																		} else {
																			v358 = v450;
																			break 'b75;
																		}
																	}
																} else {
																	v358 = v364;
																	break 'b75;
																}
															} else {
																v358 = v364;
																break 'b75;
															}
														}
													} else {
														v358 = v307;
														break 'b75;
													}
												}
												v359 = bic_r(v275, v358);
												v360 = any(&v359);
												if v360 {
													v499 = v257.wrapping_add(1u32);
													(v256, v257, v258) = (v359, v499, v358);
													continue 'l39;
												} else {
													v261 = v358;
													break 'b47;
												}
											} else {
												v261 = v258;
												break 'b47;
											}
										} else {
											v261 = v258;
											break 'b47;
										}
									}
									v262 = bic_r(v206, v261);
									v263 = any(&v262);
									if v263 {
										v503 = ceq_r(v219, splat(0u32 as u32));
										v504 = and_r(v262, v503);
										v505 = orr_r(v261, v504);
										v506 = bic_r(v262, v505);
										v507 = any(&v506);
										if v507 {
											(v512, v513, v514) = (v506, v65, v67);
											'l57: loop {
												'b65: {
													v515 = any(&v512);
													if v515 {
														v523 = clt_r(v513, v514);
														v524 = and_r(v512, v523);
														v525 = any(&v524);
														if v525 {
															v530 = add_r(v513, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v514, v513).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															v531 = iee65db1a46ac68c0(cx, fp.wrapping_add(9216), v524, splat64(a0 as u64), v51, v530, v219);
															v533 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v531.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
															v534 = and_r(v524, v533);
															v535 = bic_r(v524, v533);
															v537 = bsl_r(v534, add_r(v530, splat(1u32 as u32)), v513);
															v538 = bsl_r(v535, v530, v514);
															v539 = bic_r(v524, v505);
															(v512, v513, v514) = (v539, v537, v538);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v84 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v219)[last(&v506)] as u32));
												(((v80 as u64)) as *mut u32).write_unaligned((words2(v513)[last(&v506)] as u32));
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

/// `probe_of2`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i199bd405137da707(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>, a6: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v10 = (fp as u64).wrapping_add(6912);
	v11 = (fp as u64).wrapping_add(62464);
	icdbe312720d96d66(cx, fp.wrapping_add(44032), v1, a0, a1, v10.wrapping_sub(v11));
	v14 = fla((fp as u64).wrapping_add(7216), 384);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(7216)).wrapping_add(j as u64 * 384)) as *mut u8);
	v16 = fla((fp as u64).wrapping_add(7192), 384);
	v17 = (a2 as u64);
	stj_u64(v1, splat64(((v17 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 384)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(7176), 384);
	stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(7176)).wrapping_add(j as u64 * 384)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(7184), 384);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(7184)).wrapping_add(j as u64 * 384)) as *mut u8);
	v26 = fla((fp as u64).wrapping_add(6912), 384);
	v27 = fla((fp as u64).wrapping_add(31744), 384);
	cpyb((fp as u64).wrapping_add(31744).wrapping_add((a6 as u64)), (fp as u64).wrapping_add(6912), &v1, 384);
	return ;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i19db058db0c50fdb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i92a1ff1b79ae3ad8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_xemit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i19fa72c3b75405b3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: u32, a7: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(splat(a6 as u32), a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			i5414abffecf4b728(cx, fp.wrapping_add(11776), v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i19fbc6950882225c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i0e37e1bd09507a32(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a1df1ce2381903d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(84480);
	i9c8e94a77e689ade(cx, fp.wrapping_add(67584), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(67584), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(67584), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(87552);
					i1823c025cb38e480(cx, fp.wrapping_add(67584), v103, v53, v68, v71, true, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = if4d177b29973b08b(cx, fp.wrapping_add(67584), v103, v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(70656);
					id1eaa9e3d22215b1(cx, fp.wrapping_add(67584), v103, v115, v112, v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v125 = (((v113 as u64)) as *const u32).read_unaligned();
					v126 = if4d177b29973b08b(cx, fp.wrapping_add(67584), v103, v53, v125);
					v128 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(67584), v103, v53, v128);
					v130 = fla((fp as u64).wrapping_add(67584), 64);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v103);
					v135 = fla((fp as u64).wrapping_add(38144), 104);
					v136 = (fp as u64).wrapping_add(38144);
					v137 = (fp as u64).wrapping_add(81408);
					i5034a73bdd5b3a4e(cx, fp.wrapping_add(67584), v103, splat64(v129 as u64), v106, v134, v136.wrapping_sub(v137));
					v141 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = lda_u32_o(add64(v122, splat64(20u64 as u64)), v103);
					v147 = clt_r(v94, v145);
					v148 = and_r(v103, v147);
					v149 = any(&v148);
					if v149 {
						i5918814010bb1d93(cx, fp.wrapping_add(67584), v148, v106, v116, v135, splat64(v126 as u64), v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v156 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v158 = lda_u32_o(add64(v156, splat64(0u64 as u64)), v103);
					v160 = clt_r(v94, v158);
					v161 = and_r(v103, v160);
					v162 = any(&v161);
					if v162 {
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v165 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v166 = fla((fp as u64).wrapping_add(67608), 64);
						v167 = ld_u32(((fp as u64).wrapping_add(67608)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(67628), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(67628)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(70144), 16);
						stj_u64(v161, v165, |j| (((fp as u64).wrapping_add(70144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v167, |j| (((fp as u64).wrapping_add(70144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v169, |j| (((fp as u64).wrapping_add(70144).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v177 = fla((fp as u64).wrapping_add(44800), 16);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(70144), &v161, 16);
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v180 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v182 = lda_u32_o(add64(v180, splat64(0u64 as u64)), v161);
						v183 = i3efe414146f6fdb3(cx, fp.wrapping_add(67584), v161, v177, v182, v94);
						sta_u32_o(add64(v122, cat_w(add_r(v124, mul_r(splat(4u32 as u32), v183)), R([vdupq_n_u32(0); 2]))), v161, v94);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = fla((fp as u64).wrapping_add(45312), 20);
				v192 = (fp as u64).wrapping_add(45312);
				v193 = (fp as u64).wrapping_add(77312);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v103, v106, v192.wrapping_sub(v193));
				v196 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 20);
				v197 = fla((fp as u64).wrapping_add(46080), 20);
				v198 = (fp as u64).wrapping_add(46080);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v103, v106, v198.wrapping_sub(v193));
				v202 = ld_u32(((fp as u64).wrapping_add(46080).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v203 = add_r(v196, v202);
				cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v94, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(56064), 288);
					v215 = (fp as u64).wrapping_add(56064);
					v216 = (fp as u64).wrapping_add(92672);
					i8f58991025432f93(cx, fp.wrapping_add(67584), v211, v106, splat64(v126 as u64), v215.wrapping_sub(v216));
					v219 = fla((fp as u64).wrapping_add(46848), 288);
					v220 = (fp as u64).wrapping_add(46848);
					v221 = (fp as u64).wrapping_add(89600);
					i58ace32df6b69619(cx, fp.wrapping_add(67584), v211, v135, v214, splat64(v126 as u64), v220.wrapping_sub(v221));
					v224 = fla((fp as u64).wrapping_add(65280), 20);
					v225 = (fp as u64).wrapping_add(65280);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v211, v106, v225.wrapping_sub(v193));
					v228 = ld_u32(((fp as u64).wrapping_add(65280)) as *const u8, iota(0), 20);
					v229 = fla((fp as u64).wrapping_add(66048), 20);
					v230 = (fp as u64).wrapping_add(66048);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v211, v106, v230.wrapping_sub(v193));
					v234 = ld_u32(((fp as u64).wrapping_add(66048).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v235 = add_r(v228, v234);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v211, 64);
					v237 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v239 = lda_u32_o(add64(v237, splat64(4u64 as u64)), v211);
					v241 = ia9fa561f0c5b0787(cx, fp.wrapping_add(67584), v211, v219, mul_r(v235, v239), v94);
					sta_u32_o(add64(v141, cat_w(add_r(v143, mul_r(splat(4u32 as u32), v241)), R([vdupq_n_u32(0); 2]))), v211, v94);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a20d95356b70487(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a5292f921776f07(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v69: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v66: u32;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i8dd844cef09aba2d(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v69 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i8dd844cef09aba2d(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i8dd844cef09aba2d(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v66 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v66 >= 64u32)) {
				v69 = v59;
				break 'b3;
			} else {
				v72 = (v59 as u64);
				v74 = v72.wrapping_shl(((v66 as u64)) as u32);
				v77 = (((v74 | ((v64 as u64)))) as i64);
				v69 = v77;
				break 'b3;
			}
		}
	}
	return v69;
}

/// `k0_is_statement`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a866c1503f978d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(40u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = i706c9b29c5111f0c(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i0a4b918f70906f80(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a979465d645be33(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>, a5: u64) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v29: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v43: R<4>;
	let mut v49: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	'b3: {
		v0 = k;
		v15 = mul_r(splat(8u32 as u32), a2);
		v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v23 = if7c502eb9662b5bd(cx, fp.wrapping_add(24576), v0, a0, (lo::<2, 4>(v21)));
		v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v37 = if7c502eb9662b5bd(cx, fp.wrapping_add(24576), v0, a0, (lo::<2, 4>(v35)));
		v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v57 = if7c502eb9662b5bd(cx, fp.wrapping_add(24576), v0, a0, (lo::<2, 4>(v55)));
		v58 = (l64(v23)[first(&v0) & 7] as u64);
		v60 = eq64(v23, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v37)[first(&v0) & 7] as u64);
		v64 = eq64(v37, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v57)[first(&v0) & 7] as u64);
		v69 = eq64(v57, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a3)[first(&v0) & 7] as u64);
		v74 = eq64(a3, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6656);
			v80 = (fp as u64).wrapping_add(32256);
			i8e69dc28d55a2785(cx, fp.wrapping_add(24576), v0, v23, v29, v37, v43, v49, v57, a3, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6656);
			v85 = (fp as u64).wrapping_add(32256);
			i7e43c054f71d18e5(cx, fp.wrapping_add(24576), v0, v58, v29, v62, v43, v49, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(6688), 184);
	stj_u64(v0, a4, |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 184)) as *mut u8);
	v91 = fla((fp as u64).wrapping_add(6656), 184);
	v92 = fla((fp as u64).wrapping_add(18432), 184);
	cpyb((fp as u64).wrapping_add(18432).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 184);
	return ;
}

/// `ic_data`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ad73666598345c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i15cd18e2f38668d2(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1af985c4cb9e8a4d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v34: u32;
	'b3: {
		v1 = k;
		v11 = i55c613add33b10e5(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v13 = (v11.wrapping_shr(32u64 as u32) as u32);
		v14 = (v11 as u32);
		if ((v14 == 4294967295u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v18 = i9c5f41e028bc8e44(cx, fp.wrapping_add(3072), v1, a0, v13, 0u32, 4u32);
			v19 = (v18 as u32);
			if ((1u32 <= v14)) {
				(v24, v25) = (1u32, v19);
				'l6: loop {
					v28 = i51b41d2cd9a929bf(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v13, v24, 1u32, 2u32, a3.wrapping_sub(v14).wrapping_add(v24));
					v29 = v25.wrapping_add(v28);
					v30 = any(&v1);
					if v30 {
						v34 = v24.wrapping_add(1u32);
						if v30 {
							if ((v34 <= v14)) {
								(v24, v25) = (v34, v29);
								continue 'l6;
							} else {
								v22 = v29;
								break 'b3;
							}
						} else {
							v22 = v29;
							break 'b3;
						}
					} else {
						v22 = v29;
						break 'b3;
					}
				}
			} else {
				v22 = v19;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `sk_register`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b1a43db55a54be8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b5510793d11e9e6(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_xv`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b5832006129194c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v14: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v14 = 0i64;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v24 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
				v26 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v29 = lda_u32_o(add64(v26, cat_w(v24, R([vdupq_n_u32(0); 2]))), v0);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v0, v31);
				v33 = any(&v32);
				if v33 {
					v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v32);
					v42 = lda_u32(add64(a0, splat64(264u64 as u64)), v32);
					v44 = lda_u32(add64(a0, splat64(268u64 as u64)), v32);
					v46 = lda_u32(add64(a0, splat64(272u64 as u64)), v32);
					v47 = i67739ee5282c381c(cx, fp.wrapping_add(11264), v32, a0, a1, a3);
					v48 = ica37937276c61c21(cx, fp.wrapping_add(11264), v32, a0, v40, v42, v44, v46, v47);
					(v51, v52) = (v32, v48);
					break 'b6;
				} else {
					(v51, v52) = (v5, splat64(v14 as u64));
					break 'b6;
				}
			}
			v53 = bic_r(v0, v51);
			v54 = any(&v53);
			if v54 {
				v56 = ibdffb73eaf90f573(cx, fp.wrapping_add(11264), v53, a0, a1, v24);
				v57 = bsl_w(v53, v56, v52);
				v37 = v57;
				break 'b5;
			} else {
				v37 = v52;
				break 'b5;
			}
		} else {
			v35 = iec774a7baf653b93(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `seq_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b6e9314d0cdc066(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = a3.wrapping_shl(12u32 as u32);
			v72 = v69;
			break 'b9;
		} else {
			v72 = 0u32;
			break 'b9;
		}
	}
	'b14: {
		if v67 {
			v74 = v36.wrapping_sub(v72);
			if ((4096u32 < v74)) {
				v78 = 4096u32;
				break 'b14;
			} else {
				v78 = v74;
				break 'b14;
			}
		} else {
			v78 = v36;
			break 'b14;
		}
	}
	v79 = v72.checked_div(128u32).unwrap_or(0);
	v85 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), splat(v79 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v86 = fla((fp as u64).wrapping_add(5120), 32);
	v87 = add64(splat64(a4 as u64), v86);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v72 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v78 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v85, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ba1c77d822abd0c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v23: R<2>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v147: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v173: bool;
	let mut v186: u64;
	let mut v188: u32;
	let mut v193: u32;
	let mut v250: bool;
	let mut v199: u64;
	let mut v201: u32;
	let mut v206: u32;
	let mut v256: bool;
	let mut v213: u32;
	let mut v262: bool;
	let mut v223: u32;
	let mut v231: u32;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v240: u32;
	v23 = k;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	v75 = (fp as u64).wrapping_add(39936);
	i9c8e94a77e689ade(cx, fp.wrapping_add(23040), v23, v74.wrapping_sub(v75));
	v78 = fla((fp as u64).wrapping_add(7936), 176);
	v79 = (l64(v78)[first(&v23) & 7] as u64);
	core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v81 = ia215259217eebe44(cx, fp.wrapping_add(23040), v23, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i6506bd37c82c5674(cx, fp.wrapping_add(23040), v23, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v72) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v102 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v23, v122);
			v124 = bic_r(v23, v123);
			v125 = any(&v124);
			if v125 {
				v128 = cne_r(v115, splat(0u32 as u32));
				v129 = and_r(v124, v128);
				v130 = orr_r(v123, v129);
				v131 = bic_r(v124, v130);
				v132 = any(&v131);
				if v132 {
					'b16: {
						v136 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v137 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v136);
						v138 = v92.wrapping_add(4u64);
						v139 = (((v138 as u64)) as *const u32).read_unaligned();
						if ((v139 != 0u32)) {
							'b17: {
								(((v137.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v137.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								v147 = (((v138 as u64)) as *const u32).read_unaligned();
								if ((v147 == 1u32)) {
									(((v137.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
									(((v137.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
									(((v137.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
									(((v137.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b24: {
								v186 = v137.wrapping_add(352u64);
								v188 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v188 != 0u32)) {
									v193 = 1u32;
									break 'b24;
								} else {
									v193 = 0u32;
									break 'b24;
								}
							}
							'b31: {
								(((v186 as u64)) as *mut u32).write_unaligned(v193);
								(((v137.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v137.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v199 = v137.wrapping_add(364u64);
								v201 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v201 == 1u32)) {
									v206 = 0u32;
									break 'b31;
								} else {
									v206 = 1u32;
									break 'b31;
								}
							}
							'b39: {
								(((v199 as u64)) as *mut u32).write_unaligned(v206);
								(((v137.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v137.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
								if v132 {
									v213 = 0u32;
									'l38: loop {
										(((v137.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v213)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v132 {
											v223 = v213.wrapping_add(1u32);
											if v132 {
												if ((v223 < 16u32)) {
													v213 = v223;
													continue 'l38;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
								} else {
									break 'b39;
								}
							}
							if v132 {
								v231 = 0u32;
								'l50: loop {
									(((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v231)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v132 {
										v240 = v231.wrapping_add(1u32);
										if v132 {
											if ((v240 < 8u32)) {
												v231 = v240;
												continue 'l50;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v152 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v153 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v152);
					v155 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v157 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v158 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v157);
					v160 = (((v89.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v161 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v160);
					v163 = (((v89.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v164 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v163);
					v165 = i5a1d26c026d6bf15(cx, fp.wrapping_add(23040), v131, v153, v158, v137, v161, v164, v155);
					v167 = (((v153.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v168 = 4u32.wrapping_add(v167);
					v173 = i82b155760a7a5560(cx, fp.wrapping_add(23040), v131, v100, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v168).wrapping_mul(v165)) as u64)));
					if ((!v173)) {
						return ;
					} else {
						if v132 {
							v250 = i82b155760a7a5560(cx, fp.wrapping_add(23040), v131, v100, 4u32, 384u64);
							if ((!v250)) {
								return ;
							} else {
								if v132 {
									v256 = i82b155760a7a5560(cx, fp.wrapping_add(23040), v131, v100, 6u32, 384u64);
									if ((!v256)) {
										return ;
									} else {
										if v132 {
											v262 = i82b155760a7a5560(cx, fp.wrapping_add(23040), v131, v100, 7u32, 328u64);
											if ((!v262)) {
												return ;
											} else {
												if v132 {
													v269 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
													v270 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v269);
													v272 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
													v273 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v272);
													v275 = (((v89.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
													v276 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v275);
													v278 = (((v89.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v279 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v131, v74, v278);
													(((v270.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v165);
													(((v270.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v168);
													(((v273.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v273.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v168);
													(((v276.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v276.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v279.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
		}
	}
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c08d10853a16ad7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i51a3ee2e933665ff(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c2fea6ac2671c8c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v32: R<4>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			v27 = lda_u32_o(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v0);
			v28 = if7c502eb9662b5bd(cx, fp.wrapping_add(16896), v0, a0, v27);
			v30 = i155d2e55ed3cadb3(cx, fp.wrapping_add(8704), v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i0579ea4ff068cab8(cx, fp.wrapping_add(0), v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `fx_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c573199502ecbeb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	v3 = k;
	v23 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v28 = fla((fp as u64).wrapping_add(3584), 56);
	v29 = add64(splat64(a7 as u64), v28);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a3 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a4 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(v23 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(v25 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(v27 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a5 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	return ;
}

/// `wv_ezero`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1cc998438fd0e1c4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = add_r(a2, splat(8u32 as u32));
		v13 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v1, v10), 1);
		v14 = sub_r(v13, splat(1u32 as u32));
		v15 = i33c11fdb3bf4a9a3(cx, fp.wrapping_add(10752), v1, a0, a1, a2, v14);
		v16 = ceq_r(v15, R([vdupq_n_u32(0); 2]));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = iec774a7baf653b93(cx, fp.wrapping_add(10752), v18, a0, a1, a2, v14);
			v23 = bsl_r(v18, eq64(v21, splat64((0i64 as i64) as u64)), v16);
			v26 = v23;
			break 'b3;
		} else {
			v26 = v16;
			break 'b3;
		}
	}
	return v26;
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1cfa7d5ad315a9a2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d0c37764b970f1c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	'b5: {
		v1 = k;
		v14 = a2.wrapping_add(324u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v19 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v15 as u32), a3), splat(0u32 as u32))));
		v22 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v19), 1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v1, v24);
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = (((v14 as u64)) as *const u32).read_unaligned();
				v33 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v29 as u32), a3), splat(0u32 as u32))));
				v36 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v26, v33), 1);
				v37 = i15e3c223888abed2(cx, fp.wrapping_add(2560), v26, a0, v36, a4);
				v38 = (a5 == 6u32);
				if v38 {
					v47 = splat(if v38 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v44 = i9c15086e82595c3d(cx, fp.wrapping_add(2560), v26, a0, v37);
					v45 = cne_r(v44, splat(a5 as u32));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v26, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v14 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = ibf984fbd76f31592(cx, fp.wrapping_add(2560), v49, a0, a1, v59, a6);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 2])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v26, v66);
			v68 = orr_r(v25, v67);
			v69 = bic_r(v26, v68);
			v70 = bsl_r(v69, v37, splat(4294967295u32 as u32));
			v41 = v70;
			break 'b5;
		} else {
			v41 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v41;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d187a3786c74578(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ia84d1ad14cc2ef45(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i827152e06f2ddfc4(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ice26b04d6e558bb3(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8eec13ef088c52eb(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d7596e98f10010d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37888);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20992), v8, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v8) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(20992), v8, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(20992), v8, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v8, v98);
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				v104 = cne_r(v91, splat(0u32 as u32));
				v105 = and_r(v100, v104);
				v106 = orr_r(v99, v105);
				v107 = bic_r(v100, v106);
				v108 = any(&v107);
				if v108 {
					v112 = (((v65.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v113 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v107, v50, v112);
					v114 = v113.wrapping_add(328u64);
					v115 = (((v68 as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v115);
					(((v113.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_rel_group`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1db2e76031f47c24(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `packed_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1df01b7bd14972ca(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v69: R<4>;
	let mut v73: R<4>;
	'b5: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i9948347530c41256(cx, fp.wrapping_add(2560), v4, a0, a2);
				v21 = lda_u32(add64(v19, splat64(4u64 as u64)), v4);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = and_r(v4, v23);
				v25 = any(&v24);
				if v25 {
					v31 = i4457a2d1f2e6d176(cx, fp.wrapping_add(2560), v24, v19, a1);
					(v34, v35) = (v24, v31);
					break 'b6;
				} else {
					(v34, v35) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v36 = bic_r(v4, v34);
			v37 = any(&v36);
			if v37 {
				v39 = i9948347530c41256(cx, fp.wrapping_add(2560), v36, a0, splat(0u32 as u32));
				v40 = i4457a2d1f2e6d176(cx, fp.wrapping_add(2560), v36, v39, a1);
				v42 = i9d668b5e514190a5(cx, fp.wrapping_add(2560), v36, add64(v19, splat64(8u64 as u64)), a1);
				v44 = lda_u32(add64(v19, splat64(0u64 as u64)), v36);
				v45 = ceq_r(v44, splat(0u32 as u32));
				v48 = orr_r(v45, cge_r(v44, splat(63u32 as u32)));
				v49 = and_r(v36, v48);
				v51 = bsl_w(v49, add64(v42, v40), v35);
				v52 = orr_r(v34, v49);
				v53 = bic_r(v36, v52);
				v54 = any(&v53);
				if v54 {
					v58 = i9d668b5e514190a5(cx, fp.wrapping_add(2560), v53, add64(v19, splat64(72u64 as u64)), a1);
					v59 = cat_w(v44, R([vdupq_n_u32(0); 2]));
					v64 = add64(v58, and_r(v40, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v59), splat(63))), splat64(1u64 as u64))));
					v69 = shlv64(add64(v42, sarv64(v40, and_r(lo::<2, 4>(cat_w(v44, R([vdupq_n_u32(0); 2]))), splat(63)))), and_r(lo::<2, 4>(v59), splat(63)));
					v73 = bsl_w(v53, orr_r(v69, v64), v51);
					v29 = v73;
					break 'b5;
				} else {
					v29 = v51;
					break 'b5;
				}
			} else {
				v29 = v35;
				break 'b5;
			}
		} else {
			v27 = ib5ae5bad7f96513d(cx, fp.wrapping_add(0), v4, v13, a1, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

