//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a33f7cedfac1209(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v183: u32;
	let mut v184: bool;
	let mut v131: u64;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v151: R<1>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v164: i64;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u32;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: u64;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v262: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v281: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v518: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v299: u64;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v361: R<1>;
	let mut v334: u64;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v368: bool;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v502: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v390: R<1>;
	let mut v400: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v418: bool;
	let mut v408: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v453: R<1>;
	let mut v429: R<2>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: u64;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v459: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: u32;
	let mut v499: u32;
	let mut v484: u32;
	let mut v470: R<2>;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v471: R<2>;
	let mut v478: u32;
	let mut v482: R<1>;
	let mut v466: i64;
	let mut v468: R<2>;
	let mut v490: u32;
	let mut v493: u32;
	'b3: {
		v12 = k;
		v51 = fla((cx.fp as u64).wrapping_add(512), 80);
		v52 = fla((cx.fp as u64).wrapping_add(3072), 80);
		i6fcab9406a65a1f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
		v54 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
		v58 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v62 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v66 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v72 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v74 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		v75 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v12) & 7] as *const u8, (v75 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words1(v70)[last(&v12)] as u32));
		v81 = a0.wrapping_add(328u64);
		(((v81 as u64)) as *mut u32).write_unaligned((words1(v66)[last(&v12)] as u32));
		v83 = a0.wrapping_add(332u64);
		(((v83 as u64)) as *mut u32).write_unaligned((words1(v68)[last(&v12)] as u32));
		v85 = a0.wrapping_add(320u64);
		(((v85 as u64)) as *mut u32).write_unaligned(2u32);
		v87 = ceq_r(v68, v66);
		v88 = v87;
		v89 = bic_r(v12, v88);
		v90 = a0.wrapping_add(304u64);
		v91 = (((base_on(&v89, (v90 as u64)) as u64)) as *const u32).read_unaligned();
		v92 = (v91 == 0u32);
		if v92 {
			v95 = (((base_on(&v89, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v97 = bsl_r(v89, splat(if ((v95 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
			v100 = v97;
			break 'b3;
		} else {
			v100 = splat(if v92 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v102 = orr_r(v87, v100);
	v103 = and_r(v12, v102);
	v104 = bic_r(v12, v103);
	v105 = any(&v104);
	if v105 {
		'b10: {
			v107 = v74;
			v108 = and_r(v104, v107);
			v109 = any(&v108);
			if v109 {
				v112 = (((v90 as u64)) as *const u32).read_unaligned();
				if ((v112 == 0u32)) {
					v120 = orr_r(v103, v108);
					v116 = v120;
					break 'b10;
				} else {
					if v109 {
						'b19: {
							v123 = a0.wrapping_add(280u64);
							v124 = (((v123 as u64)) as *const u64).read_unaligned();
							if ((((((v124.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v131 = (((v123 as u64)) as *const u64).read_unaligned();
								v139 = lda_u64(add64(v58, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v131.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v108);
								v142 = v139;
								break 'b19;
							} else {
								v142 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v144 = eq64(v142, splat64(0u64 as u64));
						v145 = and_r(v108, v144);
						v146 = orr_r(v103, v145);
						v147 = bic_r(v108, v146);
						v148 = any(&v147);
						if v148 {
							v151 = lda_u32(add64(v58, splat64(632u64 as u64)), v147);
							(((v85 as u64)) as *mut u32).write_unaligned(3u32);
							v153 = a0.wrapping_add(344u64);
							v155 = v142;
							(((v153 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v155, mul64(splat64(4u64 as u64), add64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v147)] as u64));
							v164 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v147, a0, 0u32);
							v177 = lda_u32(add64(v58, add64(v142, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v164 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v151)), R([vdupq_n_u32(0); 1])))), v147);
							(((v81 as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v147)] as u32));
							(((v83 as u64)) as *mut u32).write_unaligned(0u32);
							v180 = orr_r(v146, v147);
							v116 = v180;
							break 'b10;
						} else {
							v116 = v146;
							break 'b10;
						}
					} else {
						v116 = v103;
						break 'b10;
					}
				}
			} else {
				v116 = v103;
				break 'b10;
			}
		}
		v117 = bic_r(v104, v116);
		v118 = any(&v117);
		if v118 {
			'b20: {
				v183 = (((v90 as u64)) as *const u32).read_unaligned();
				v184 = (v183 != 0u32);
				if v184 {
					v187 = i806dd605ec264f8f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, a1);
					v188 = ceq_r(v187, R([vdupq_n_u32(0); 1]));
					v191 = v188;
					break 'b20;
				} else {
					v191 = splat(if v184 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v192 = v191;
				v193 = and_r(v117, v192);
				v194 = any(&v193);
				if v194 {
					v196 = (((v81 as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v196);
					v198 = orr_r(v116, v193);
					v201 = v198;
					break 'b25;
				} else {
					v201 = v116;
					break 'b25;
				}
			}
			v202 = bic_r(v117, v201);
			v203 = any(&v202);
			if v203 {
				v205 = i2a32360bb82c9ada(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v202, splat64(a0 as u64), v51);
				v206 = v205;
				v207 = and_r(v202, v206);
				v208 = orr_r(v201, v207);
				v209 = bic_r(v202, v208);
				v210 = any(&v209);
				if v210 {
					v213 = (((v90 as u64)) as *const u32).read_unaligned();
					if ((v213 == 0u32)) {
						return ;
					} else {
						if v210 {
							(v221, v222) = (v209, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v223 = any(&v221);
									if v223 {
										'b40: {
											v225 = (((v90 as u64)) as *const u32).read_unaligned();
											v226 = clt_r(v222, splat(v225 as u32));
											v228 = and_r(v226, clt_r(v222, v72));
											v229 = v228;
											v230 = and_r(v221, v229);
											v231 = any(&v230);
											if v231 {
												v236 = lda_u8(add64(v60, cat_w(v222, R([vdupq_n_u32(0); 1]))), v230);
												v237 = v236;
												v239 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v246 = bsl_r(v230, ceq_r(v237, and_r((lo::<1, 2>(shrv64(splat64(v239 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v222), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v228);
												v249 = v246;
												break 'b40;
											} else {
												v249 = v228;
												break 'b40;
											}
										}
										v250 = v249;
										v251 = and_r(v221, v250);
										v252 = any(&v251);
										if v252 {
											v255 = bsl_r(v251, add_r(v222, splat(1u32 as u32)), v222);
											v256 = bic_r(v251, v208);
											(v221, v222) = (v256, v255);
											continue 'l34;
										} else {
											(v259, v260, v261) = (v209, 0u32, v208);
											break 'b39;
										}
									} else {
										(v259, v260, v261) = (v209, 0u32, v208);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v262 = any(&v259);
										if v262 {
											'b48: {
												v268 = (v260 < 2u32);
												if v268 {
													v271 = (((v90 as u64)) as *const u32).read_unaligned();
													v273 = bsl_r(v259, clt_r(v222, splat(v271 as u32)), splat(if v268 { u32::MAX } else { 0 }));
													v276 = v273;
													break 'b48;
												} else {
													v276 = splat(if v268 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v277 = v276;
											v278 = and_r(v259, v277);
											v279 = any(&v278);
											if v279 {
												'b58: {
													v281 = (v260 == 1u32);
													if v281 {
														v284 = (((v90 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v278, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b58;
													} else {
														v289 = splat(if v281 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v291 = and_r(v289, ne64(v62, splat64(0u64 as u64)));
													v294 = and_r(v291, cne_r(v64, splat(2u32 as u32)));
													v295 = and_r(v278, v294);
													v296 = any(&v295);
													if v296 {
														v299 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v303 = i2335d2297696ed9a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v295, v62, splat(((((v299.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v305 = ne64(v303, splat64(0u64 as u64));
														v306 = and_r(v295, v305);
														v307 = any(&v306);
														if v307 {
															'b73: {
																v314 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v315 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, a0, 0u32);
																v316 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v317 = (l64(v303)[first(&v306) & 7] as u64);
																v319 = eq64(v303, splat64(v317 as u64));
																v320 = bic_r(v306, v319);
																v321 = any(&v320);
																if v321 {
																	i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v303, splat64(v315 as u64));
																	v325 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																} else {
																	i6d9bd31146c082b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v317, v315);
																	v329 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v306, 8);
															(((v85 as u64)) as *mut u32).write_unaligned(5u32);
															v334 = a0.wrapping_add(340u64);
															v336 = add64(v303, splat64(136u64 as u64));
															v338 = sub64(v336, v62);
															(((v334 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v338); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v306)] as u32));
															v342 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v81 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v306)] as u32));
															v344 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v345 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v83 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v306)] as u32));
															v347 = orr_r(v261, v306);
															v310 = v347;
															break 'b68;
														} else {
															v310 = v261;
															break 'b68;
														}
													} else {
														v310 = v261;
														break 'b68;
													}
												}
												'b75: {
													v311 = bic_r(v278, v310);
													v312 = any(&v311);
													if v312 {
														v349 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v311, 80);
														v351 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v352 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v353 = v352;
														v354 = bic_r(v311, v353);
														v355 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
														v358 = bsl_r(v354, v357, splat(0u32 as u32));
														(v365, v366, v367) = (v311, 0u32, v310);
														'l74: loop {
															v368 = any(&v365);
															if v368 {
																v371 = clt_r(splat(v366 as u32), v358);
																v372 = and_r(v365, v371);
																v373 = any(&v372);
																if v373 {
																	'b84: {
																		v376 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v372, v51, v366);
																		v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v372);
																		v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v372);
																		v381 = (v260 == 0u32);
																		if v381 {
																			v384 = ceq_r(v380, splat(2u32 as u32));
																			v385 = v384;
																			v386 = and_r(v372, v385);
																			v387 = (((base_on(&v386, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v390 = and_r(and_r(v384, cge_r(v378, splat(v387 as u32))), splat(1));
																			v400 = v390;
																			break 'b84;
																		} else {
																			v392 = ceq_r(v380, splat(0u32 as u32));
																			v393 = v392;
																			v394 = and_r(v372, v393);
																			v395 = (((base_on(&v394, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v398 = and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1));
																			v400 = v398;
																			break 'b84;
																		}
																	}
																	v401 = cne_r(v400, R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v372, 0u32, v401);
																	'l85: loop {
																		'b90: {
																			v406 = any(&v403);
																			if v406 {
																				'b91: {
																					v417 = (((v90 as u64)) as *const u32).read_unaligned();
																					v418 = (v404 < v417);
																					if v418 {
																						v421 = bsl_r(v403, v405, splat(if v418 { u32::MAX } else { 0 }));
																						v424 = v421;
																						break 'b91;
																					} else {
																						v424 = splat(if v418 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v425 = v424;
																				v426 = and_r(v403, v425);
																				v427 = any(&v426);
																				if v427 {
																					v429 = add64(v376, splat64(8u64 as u64));
																					v433 = lda_u16(add64(v429, splat64(((2u32.wrapping_mul(v404) as u64)) as u64)), v426);
																					v434 = v433;
																					v436 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v443 = bsl_r(v426, ceq_r(v434, splat(((((v436.wrapping_shr(((4u32.wrapping_mul(v404) as u64)) as u32) as u32)) & 15u32)) as u32)), v405);
																					v444 = bic_r(v426, v367);
																					v445 = any(&v444);
																					if v445 {
																						v448 = v404.wrapping_add(1u32);
																						(v403, v404, v405) = (v444, v448, v443);
																						continue 'l85;
																					} else {
																						v408 = v443;
																						break 'b90;
																					}
																				} else {
																					v408 = v405;
																					break 'b90;
																				}
																			} else {
																				v408 = v405;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v409 = bic_r(v372, v367);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v367);
																			v415 = any(&v414);
																			if v415 {
																				if v381 {
																					(((v85 as u64)) as *mut u32).write_unaligned(4u32);
																					ia94a34031388a9b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, splat64(a0 as u64), v376);
																					v459 = orr_r(v367, v414);
																					v453 = v459;
																					break 'b98;
																				} else {
																					if v415 {
																						'b109: {
																							if v415 {
																								v484 = (((v90 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v484)) {
																									(v464, v465) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v466 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, a0, v465);
																										v468 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v464, splat64(((v466 as u64)) as u64));
																										if v415 {
																											v490 = v465.wrapping_add(1u32);
																											if v415 {
																												v493 = (((v90 as u64)) as *const u32).read_unaligned();
																												if ((v490 < v493)) {
																													(v464, v465) = (v468, v490);
																													continue 'l110;
																												} else {
																													v470 = v468;
																													break 'b109;
																												}
																											} else {
																												v470 = v468;
																												break 'b109;
																											}
																										} else {
																											v470 = v468;
																											break 'b109;
																										}
																									}
																								} else {
																									v470 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v470 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v471 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v366, v470);
																						(((v85 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v366);
																						(((v81 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v471, (32u64 as u32) % 64))))[last(&v414)] as u32));
																						v478 = (((v81 as u64)) as *const u32).read_unaligned();
																						(((v83 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v478 as u32), (lo::<1, 2>(v471))))[last(&v414)] as u32));
																						v482 = orr_r(v367, v414);
																						v453 = v482;
																						break 'b98;
																					} else {
																						v453 = v367;
																						break 'b98;
																					}
																				}
																			} else {
																				v453 = v367;
																				break 'b98;
																			}
																		}
																		v454 = bic_r(v372, v453);
																		v455 = any(&v454);
																		if v455 {
																			v499 = v366.wrapping_add(1u32);
																			(v365, v366, v367) = (v454, v499, v453);
																			continue 'l74;
																		} else {
																			v361 = v453;
																			break 'b75;
																		}
																	}
																} else {
																	v361 = v367;
																	break 'b75;
																}
															} else {
																v361 = v367;
																break 'b75;
															}
														}
													} else {
														v361 = v310;
														break 'b75;
													}
												}
												v362 = bic_r(v278, v361);
												v363 = any(&v362);
												if v363 {
													v502 = v260.wrapping_add(1u32);
													(v259, v260, v261) = (v362, v502, v361);
													continue 'l39;
												} else {
													v264 = v361;
													break 'b47;
												}
											} else {
												v264 = v261;
												break 'b47;
											}
										} else {
											v264 = v261;
											break 'b47;
										}
									}
									v265 = bic_r(v209, v264);
									v266 = any(&v265);
									if v266 {
										v506 = ceq_r(v222, splat(0u32 as u32));
										v507 = and_r(v265, v506);
										v508 = orr_r(v264, v507);
										v509 = bic_r(v265, v508);
										v510 = any(&v509);
										if v510 {
											(v515, v516, v517) = (v509, v66, v68);
											'l57: loop {
												'b65: {
													v518 = any(&v515);
													if v518 {
														v526 = clt_r(v516, v517);
														v527 = and_r(v515, v526);
														v528 = any(&v527);
														if v528 {
															v532 = R(core::array::from_fn(|r| vshlq_u32(add_r(v516, v517).0[r], vdupq_n_s32(-1))));
															v533 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v527, splat64(a0 as u64), v51, v532, v222);
															v535 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v533.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v536 = and_r(v527, v535);
															v537 = bic_r(v527, v535);
															v539 = bsl_r(v536, add_r(v532, splat(1u32 as u32)), v516);
															v540 = bsl_r(v537, v532, v517);
															v541 = bic_r(v527, v508);
															(v515, v516, v517) = (v541, v539, v540);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v85 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v222)[last(&v509)] as u32));
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v516)[last(&v509)] as u32));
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

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a41da9e0e089904(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `po_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a5d86c6c19fdc59(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v62: R<1>;
	let mut v67: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v105: u32;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	'b3: {
		v1 = k;
		v21 = lda_u32(add64(a0, splat64(180u64 as u64)), v1);
		v23 = lda_u64(add64(a1, splat64(24u64 as u64)), v1);
		v25 = lda_u64(add64(a1, splat64(32u64 as u64)), v1);
		v26 = i79f51798b8537245(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v1, a0, v23, v25, a2);
		v27 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, a0, v21, v26);
		v28 = fla((cx.fp as u64).wrapping_add(27904), 80);
		v29 = (l64(a0)[first(&v1) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, a0, v27);
			v36 = fla((cx.fp as u64).wrapping_add(39936), 80);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(39936), &v1, 80);
			break 'b3;
		} else {
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v29, v27);
			v40 = fla((cx.fp as u64).wrapping_add(39936), 80);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(39936), &v1, 80);
			break 'b3;
		}
	}
	'b7: {
		v43 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v28, v26, splat(5u32 as u32));
		sta_u32(a3, v1, splat(4294967295u32 as u32));
		sta_u32(a4, v1, splat(4294967295u32 as u32));
		v46 = lda_u64(a1, v1);
		v47 = i1d2cd219301be19d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
		v48 = i1f2cbef78739ecbd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v46, v43, v47);
		v50 = cne_r(v48, splat(4294967295u32 as u32));
		v51 = and_r(v1, v50);
		v52 = bic_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lo::<1, 2>(v43);
			v56 = add64(a1, splat64(8u64 as u64));
			v57 = lda_u64(v56, v52);
			v59 = lda_u32(add64(v57, splat64(320u64 as u64)), v52);
			(v64, v65, v66) = (v52, 0u32, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v67 = any(&v64);
					if v67 {
						v77 = clt_r(splat(v65 as u32), v59);
						v80 = and_r(v77, ceq_r(v66, splat(4294967295u32 as u32)));
						v81 = and_r(v64, v80);
						v82 = any(&v81);
						if v82 {
							v85 = cne_r(v55, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v81, v86);
							v88 = lda_u64(v56, v87);
							v95 = lda_u32(add64(v88, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v65).wrapping_add(0u32))) as u64)) as u64)), v87);
							v98 = and_r(v85, ceq_r(v95, v55));
							v99 = and_r(v81, v98);
							v100 = bsl_r(v99, splat(v65 as u32), v66);
							v101 = bic_r(v81, v51);
							v102 = any(&v101);
							if v102 {
								v105 = v65.wrapping_add(1u32);
								(v64, v65, v66) = (v101, v105, v100);
								continue 'l6;
							} else {
								v69 = v100;
								break 'b12;
							}
						} else {
							v69 = v66;
							break 'b12;
						}
					} else {
						v69 = v66;
						break 'b12;
					}
				}
				v71 = ceq_r(v69, splat(4294967295u32 as u32));
				v72 = and_r(v52, v71);
				v73 = orr_r(v51, v72);
				v74 = bic_r(v52, v73);
				v75 = any(&v74);
				if v75 {
					v108 = lda_u64(v56, v74);
					v109 = mul_r(splat(8u32 as u32), v69);
					v115 = lda_u32(add64(v108, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v109, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v74);
					sta_u32(a4, v74, v115);
					v117 = lda_u64(v56, v74);
					v123 = lda_u32(add64(v117, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v109, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v74);
					sta_u32(a3, v74, v123);
					v125 = bsl_r(v74, v69, splat(4294967295u32 as u32));
					v62 = v125;
					break 'b7;
				} else {
					v62 = splat(4294967295u32 as u32);
					break 'b7;
				}
			}
		} else {
			v62 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v62;
}

/// `po_admitted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a7b92c0acb8113a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v20: i32;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v215: R<1>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	'b3: {
		v5 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v5);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = ib22ea6e1c0ab8cde(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v25, a0, a1, a2);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 1])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v5, v34);
		v36 = bic_r(v5, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = add64(a1, splat64(24u64 as u64));
				v42 = lda_u64(v41, v36);
				v44 = lda_u64(add64(a1, splat64(32u64 as u64)), v36);
				v45 = i79f51798b8537245(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v36, a0, v42, v44, a2);
				v46 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v36, a0, v40, v45);
				v47 = fla((cx.fp as u64).wrapping_add(51968), 80);
				v48 = (l64(a0)[first(&v36) & 7] as u64);
				v50 = eq64(a0, splat64(v48 as u64));
				v51 = bic_r(v36, v50);
				v52 = any(&v51);
				if v52 {
					i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v36, a0, v46);
					v58 = fla((cx.fp as u64).wrapping_add(64000), 80);
					cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v36, 80);
					break 'b9;
				} else {
					ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v36, v48, v46);
					v62 = fla((cx.fp as u64).wrapping_add(64000), 80);
					cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v36, 80);
					break 'b9;
				}
			}
			'b12: {
				v65 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v36, v47, v45, splat(5u32 as u32));
				v66 = lda_u64(a1, v36);
				v68 = lda_u32(add64(v66, splat64(408u64 as u64)), v36);
				v69 = cat_w(v68, R([vdupq_n_u32(0); 1]));
				v70 = lda_u64(a1, v36);
				v72 = lda_u32(add64(v70, splat64(412u64 as u64)), v36);
				v73 = cat_w(v72, R([vdupq_n_u32(0); 1]));
				v74 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v75 = lda_u32(v21, v36);
				v76 = lda_u64(v41, v36);
				v78 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v79 = fla((cx.fp as u64).wrapping_add(42752), 368);
				v80 = fla((cx.fp as u64).wrapping_add(54528), 368);
				if v52 {
					i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v36, a0, v75);
					v83 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v36, 368);
					break 'b12;
				} else {
					i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v36, v48, v75);
					v87 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v36, 368);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(54528), &v36, 368);
			v91 = fla((cx.fp as u64).wrapping_add(43056), 368);
			{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(43056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(43032), 368);
			{ let i = words1(iota(0)); stj_u64(v36, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(43032)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(43016), 368);
			{ let i = words1(iota(0)); stj_u64(v36, v76, |j| (((cx.fp as u64).wrapping_add(43016)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(43024), 368);
			{ let i = words1(iota(0)); stj_u64(v36, v78, |j| (((cx.fp as u64).wrapping_add(43024)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v99 = fla((cx.fp as u64).wrapping_add(66560), 368);
			cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(42752), &v36, 368);
			v101 = fla((cx.fp as u64).wrapping_add(22016), 368);
			cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(66560), &v36, 368);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v36, 368);
			v104 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v36, v74);
			(v106, v107, v108, v109) = (v36, v104, v35, splat(if true { u32::MAX } else { 0 }));
			'l13: loop {
				'b18: {
					v110 = any(&v106);
					if v110 {
						v118 = cne_r(v107, splat(4294967295u32 as u32));
						v119 = and_r(v106, v118);
						v120 = any(&v119);
						if v120 {
							'b21: {
								v123 = lda_u32(v21, v119);
								v124 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v119, a0, v123, v107);
								v125 = fla((cx.fp as u64).wrapping_add(42240), 80);
								v126 = (l64(a0)[first(&v119) & 7] as u64);
								v128 = eq64(a0, splat64(v126 as u64));
								v129 = bic_r(v119, v128);
								v130 = any(&v129);
								if v130 {
									i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v119, a0, v124);
									v134 = fla((cx.fp as u64).wrapping_add(54272), 80);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v119, 80);
									break 'b21;
								} else {
									ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v119, v126, v124);
									v138 = fla((cx.fp as u64).wrapping_add(54272), 80);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v119, 80);
									break 'b21;
								}
							}
							'b26: {
								v141 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v119, v125, v107, splat(2u32 as u32));
								v143 = ne64(v141, v65);
								v144 = and_r(v119, v143);
								v145 = bic_r(v119, v144);
								v146 = bic_r(v145, v108);
								v147 = any(&v146);
								if v147 {
									'b27: {
										v149 = lda_u32(v21, v146);
										v150 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, a0, v149, v107);
										v151 = (l64(a0)[first(&v146) & 7] as u64);
										v153 = eq64(a0, splat64(v151 as u64));
										v154 = bic_r(v146, v153);
										v155 = any(&v154);
										if v155 {
											i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, a0, v150);
											v164 = fla((cx.fp as u64).wrapping_add(54272), 80);
											cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v146, 80);
											break 'b27;
										} else {
											ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, v151, v150);
											v168 = fla((cx.fp as u64).wrapping_add(54272), 80);
											cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v146, 80);
											break 'b27;
										}
									}
									'b32: {
										v171 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, v125, v107, splat(3u32 as u32));
										v172 = lda_u32(v21, v146);
										v173 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, a0, v172, v107);
										if v155 {
											i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, a0, v173);
											v176 = fla((cx.fp as u64).wrapping_add(54272), 80);
											cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v146, 80);
											break 'b32;
										} else {
											ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, v151, v173);
											v180 = fla((cx.fp as u64).wrapping_add(54272), 80);
											cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v146, 80);
											break 'b32;
										}
									}
									'b35: {
										v183 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v146, v125, v107, splat(4u32 as u32));
										v184 = eq64(v171, v69);
										v185 = eq64(v171, v73);
										v186 = v185;
										v187 = and_r(v146, v186);
										v188 = bic_r(v146, v186);
										v189 = any(&v187);
										if v189 {
											v191 = id811a07727a32961(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v187, a0, a1, v183, a3);
											v192 = and_r(v191, splat(1));
											v195 = v192;
											break 'b35;
										} else {
											v195 = splat(v20 as u32);
											break 'b35;
										}
									}
									'b38: {
										v196 = any(&v188);
										if v196 {
											v198 = ic4afa85026d7a637(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v188, a0, a1, a2, a3, true, v184, v183);
											v200 = bsl_r(v188, and_r(v198, splat(1)), v195);
											v203 = v200;
											break 'b38;
										} else {
											v203 = v195;
											break 'b38;
										}
									}
									v204 = cne_r(v203, R([vdupq_n_u32(0); 1]));
									v205 = ic4afa85026d7a637(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, a1, a2, a3, false, v184, v183);
									v207 = orr_r(v205, and_r(v185, v204));
									v210 = and_r(ceq_r(v204, R([vdupq_n_u32(0); 1])), v207);
									v211 = and_r(v146, v210);
									v212 = bsl_r(v211, splat(if false { u32::MAX } else { 0 }), v109);
									v213 = orr_r(v108, v211);
									(v158, v159) = (v213, v212);
									break 'b26;
								} else {
									(v158, v159) = (v108, v109);
									break 'b26;
								}
							}
							v160 = bic_r(v119, v158);
							v161 = any(&v160);
							if v161 {
								v215 = i88fd077caa413845(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v160, v74);
								(v106, v107, v108, v109) = (v160, v215, v158, v159);
								continue 'l13;
							} else {
								(v112, v113) = (v158, v159);
								break 'b18;
							}
						} else {
							(v112, v113) = (v108, v109);
							break 'b18;
						}
					} else {
						(v112, v113) = (v108, v109);
						break 'b18;
					}
				}
				v114 = bic_r(v36, v112);
				v115 = bsl_r(v114, splat(if true { u32::MAX } else { 0 }), v113);
				v55 = v115;
				break 'b8;
			}
		} else {
			v55 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v55;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a86701f925a2357(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v26: R<1>;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<1>;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: u32;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v129: R<1>;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: u64;
	let mut v159: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v188: u32;
	let mut v199: u32;
	let mut v191: u32;
	let mut v212: u32;
	let mut v245: u32;
	let mut v208: u64;
	let mut v216: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v254: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: u32;
	let mut v262: u64;
	let mut v224: u32;
	let mut v228: u32;
	let mut v226: u32;
	let mut v237: u32;
	let mut v303: u32;
	let mut v229: u64;
	let mut v231: u64;
	let mut v234: u64;
	let mut v235: u32;
	let mut v306: u32;
	let mut v307: u32;
	let mut v311: u64;
	let mut v313: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v324: u32;
	let mut v326: u32;
	let mut v328: u32;
	let mut v335: u32;
	let mut v340: u32;
	let mut v348: u32;
	v26 = k;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v26, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v26, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v96 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v101 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v106 = (((v97.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v107 = cge_r(v101, splat(v106 as u32));
			v108 = v107;
			v109 = bic_r(v26, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v113 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v114 = (v113 != 0u32);
					if v114 {
						v129 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v125 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v127 = bsl_r(v109, splat(if ((v125 != 0u32)) { u32::MAX } else { 0 }), splat(if v114 { u32::MAX } else { 0 }));
						v129 = v127;
						break 'b8;
					}
				}
				v130 = bsl_r(v109, v129, v107);
				v117 = v130;
				break 'b7;
			} else {
				v117 = v107;
				break 'b7;
			}
		}
		v118 = v117;
		v119 = and_r(v26, v118);
		v120 = bic_r(v26, v119);
		v121 = any(&v120);
		if v121 {
			v133 = cne_r(v101, splat(0u32 as u32));
			v134 = and_r(v120, v133);
			v135 = orr_r(v119, v134);
			v136 = bic_r(v120, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					v141 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v76, v141);
					v144 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v76, v144);
					v146 = (cx.fp as u64).wrapping_add(20480);
					v148 = (((v90.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v76, v148);
					v150 = (cx.fp as u64).wrapping_add(24832);
					core::ptr::write_bytes((v150 as u64) as *mut u8, 0, 16);
					(((v150 as u64)) as *mut u64).write_unaligned(v149);
					v153 = (cx.fp as u64).wrapping_add(24840);
					v155 = (((v149.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v153 as u64)) as *mut u32).write_unaligned(v155);
					v157 = (cx.fp as u64).wrapping_add(25600);
					core::ptr::copy((v150 as u64) as *const u8, (v157 as u64) as *mut u8, 16);
					v159 = (cx.fp as u64).wrapping_add(20992);
					core::ptr::copy((v157 as u64) as *const u8, (v159 as u64) as *mut u8, 16);
					core::ptr::copy((v159 as u64) as *const u8, (v146 as u64) as *mut u8, 16);
					if v137 {
						v164 = 0u32;
						'l15: loop {
							'b21: {
								v165 = (cx.fp as u64).wrapping_add(21760);
								v167 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v169 = v167.wrapping_sub(31u32).wrapping_add(v164);
								v170 = (cx.fp as u64).wrapping_add(22528);
								i99296d28017a5fd9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v145, v169);
								v172 = (cx.fp as u64).wrapping_add(27136);
								core::ptr::copy((v172 as u64) as *const u8, (v170 as u64) as *mut u8, 24);
								core::ptr::copy((v170 as u64) as *const u8, (v165 as u64) as *mut u8, 24);
								v175 = iaef9cb2b22e0f242(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v165);
								v176 = i9a2d5c203fa8fb5c(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v146, v165, v175);
								v180 = v142.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v164)) as u64)));
								if ((v176 == 4294967295u32)) {
									v188 = 0u32;
									break 'b21;
								} else {
									v188 = v176;
									break 'b21;
								}
							}
							(((v180 as u64)) as *mut u32).write_unaligned(v188);
							if v137 {
								v191 = v164.wrapping_add(1u32);
								if v137 {
									if ((v191 < 31u32)) {
										v164 = v191;
										continue 'l15;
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
				}
				'b23: {
					if v137 {
						v199 = 0u32;
						'l22: loop {
							'b34: {
								if ((v199 != 0u32)) {
									if ((v199 != 111u32)) {
										'b45: {
											v208 = (cx.fp as u64).wrapping_add(22016);
											if ((v199 < 111u32)) {
												v224 = v199.wrapping_sub(1u32);
												v228 = v224;
												break 'b45;
											} else {
												v226 = v199.wrapping_sub(2u32);
												v228 = v226;
												break 'b45;
											}
										}
										v229 = (cx.fp as u64).wrapping_add(22784);
										i99296d28017a5fd9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v145, v228);
										v231 = (cx.fp as u64).wrapping_add(27136);
										core::ptr::copy((v231 as u64) as *const u8, (v229 as u64) as *mut u8, 24);
										core::ptr::copy((v229 as u64) as *const u8, (v208 as u64) as *mut u8, 24);
										v234 = iaef9cb2b22e0f242(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v208);
										v235 = i9a2d5c203fa8fb5c(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v146, v208, v234);
										v212 = v235;
										break 'b34;
									} else {
										v212 = 4294967295u32;
										break 'b34;
									}
								} else {
									v212 = 4294967295u32;
									break 'b34;
								}
							}
							v216 = v142.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v199)) as u64)));
							v218 = splat(if ((v212 == 4294967295u32)) { u32::MAX } else { 0 });
							v219 = bic_r(v136, v218);
							v221 = (words1(bsl_r(v219, splat(v212 as u32), splat(0u32 as u32)))[first(&v136) & 7] as u32);
							(((v216 as u64)) as *mut u32).write_unaligned(v221);
							if v137 {
								v237 = v199.wrapping_add(1u32);
								if v137 {
									if ((v237 < 156u32)) {
										v199 = v237;
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b36: {
					if v137 {
						v245 = 0u32;
						'l35: loop {
							'b48: {
								v246 = (cx.fp as u64).wrapping_add(21760);
								v247 = v145.wrapping_add(332u64);
								v248 = (((v247 as u64)) as *const u32).read_unaligned();
								v251 = v248.wrapping_sub(31u32).wrapping_sub(99u32).wrapping_add(v245);
								v252 = (cx.fp as u64).wrapping_add(22528);
								i99296d28017a5fd9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v145, v251);
								v254 = (cx.fp as u64).wrapping_add(27136);
								core::ptr::copy((v254 as u64) as *const u8, (v252 as u64) as *mut u8, 24);
								core::ptr::copy((v252 as u64) as *const u8, (v246 as u64) as *mut u8, 24);
								v257 = iaef9cb2b22e0f242(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v246);
								v258 = i9a2d5c203fa8fb5c(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v146, v246, v257);
								v260 = 1200u32.wrapping_add(16u32.wrapping_mul(v245));
								v262 = v142.wrapping_add(((v260 as u64)));
								if ((v258 == 4294967295u32)) {
									v303 = 0u32;
									break 'b48;
								} else {
									v303 = v258;
									break 'b48;
								}
							}
							'b54: {
								(((v262 as u64)) as *mut u32).write_unaligned(v303);
								if v137 {
									v306 = 0u32;
									'l53: loop {
										v307 = v260.wrapping_add(4u32);
										v311 = v142.wrapping_add(((v307.wrapping_add(4u32.wrapping_mul(v306)) as u64)));
										v313 = (((v145.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v314 = (((v247 as u64)) as *const u32).read_unaligned();
										v316 = 336u32.wrapping_add(4u32.wrapping_mul(v313));
										v318 = v316.wrapping_add(4u32.wrapping_mul(v314));
										v324 = (((v145.wrapping_add(((v316.wrapping_add(4u32.wrapping_mul(v314.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v326 = v318.wrapping_add(v324).wrapping_add(3u32);
										v328 = (v326 & ((!3u32)));
										v335 = (((v145.wrapping_add(((v328.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v245).wrapping_add(v306))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v311 as u64)) as *mut u32).write_unaligned(v335);
										if v137 {
											v340 = v306.wrapping_add(1u32);
											if v137 {
												if ((v340 < 3u32)) {
													v306 = v340;
													continue 'l53;
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										} else {
											break 'b54;
										}
									}
								} else {
									break 'b54;
								}
							}
							if v137 {
								v348 = v245.wrapping_add(1u32);
								if v137 {
									if ((v348 < 99u32)) {
										v245 = v348;
										continue 'l35;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				}
				(((v142.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v142.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aa8135b45d5cabe(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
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
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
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
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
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

/// `po_drawn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ad465118a400340(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) {
	let mut v4: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	i563c9b82344092db(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<1, 2>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words1(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words1(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7275070fe00267(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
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
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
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
				v38 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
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
			v26 = if29691db99f53473(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_pcol`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b881b03f5b4d0f1(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(268u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 1]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(284u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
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
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be806ff84923d63(cx: Cx) {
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
	i4fe534ef7b6f0a24(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bfa6371a4ba08f2(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c019838b16fa5d4(cx: Cx) {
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
	iec25967f2370091c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c03399d39018e3b(cx: Cx) {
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
	i63355fd09dfa0a31(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c14ca5d3e79295a(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i55062e316f6fc254(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1ccd8afc557e80(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c3a6102de66210b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = id97c161b2936e8f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c3b7e083485483f(cx: Cx) {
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
	i1880c394d464c588(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd952ffc5ec91e5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i9e22a02ac60a1a60(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
				v33 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = iad0e34ac31a6cb4c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v44, a0, a1, a2, a3, a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = i66c2f5ef4b5abde8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce0568925f38081(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v25: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u64;
	let mut v43: bool;
	let mut v46: bool;
	let mut v34: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v10);
		if ((v12 < v13)) {
			(v16, v17) = (v12, v13);
			'l3: loop {
				'b9: {
					v19 = v16.wrapping_add(v17).checked_div(2u32).unwrap_or(0);
					v20 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v19, 0u32, 0u64);
					if ((((v20 as i64)) < a1)) {
						v29 = v19.wrapping_add(1u32);
						(v32, v33) = (v29, v17);
						break 'b9;
					} else {
						(v32, v33) = (v16, v19);
						break 'b9;
					}
				}
				v34 = any(&v1);
				if v34 {
					if ((v32 < v33)) {
						(v16, v17) = (v32, v33);
						continue 'l3;
					} else {
						v24 = v32;
						break 'b4;
					}
				} else {
					v24 = v32;
					break 'b4;
				}
			}
		} else {
			v24 = v12;
			break 'b4;
		}
	}
	'b10: {
		v25 = (v24 < v13);
		if v25 {
			v41 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v24, 0u32, 0u64);
			v43 = (((v41 as i64)) == a1);
			v46 = v43;
			break 'b10;
		} else {
			v46 = v25;
			break 'b10;
		}
	}
	'b17: {
		if v46 {
			v50 = v24;
			break 'b17;
		} else {
			v50 = 4294967295u32;
			break 'b17;
		}
	}
	return v50;
}

