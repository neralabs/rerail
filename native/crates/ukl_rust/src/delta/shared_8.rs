//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_next`, called.
#[inline(never)]
pub(super) unsafe fn i0dfc8e9ee79b6e85(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v87: R<4>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v104: i64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: R<2>;
	let mut v188: u32;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v127: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v124: R<2>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v373: u32;
	let mut v138: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v241: u32;
	let mut v242: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v239: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v150: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<4>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v293: u32;
	let mut v294: R<4>;
	let mut v296: i64;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v302: R<2>;
	let mut v305: u64;
	let mut v309: R<2>;
	let mut v315: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v318: R<2>;
	let mut v321: u32;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v342: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: u64;
	let mut v354: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v23 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v23 as u32));
	'l1: loop {
		(v37, v38, v39) = (v33, v34, v35);
		'l2: loop {
			'b7: {
				v40 = any(&v37);
				if v40 {
					'b8: {
						v46 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v47 = (v46 == 3u32);
						if v47 {
							v51 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v53 = bsl_r(v37, splat(if ((v51 != 0u32)) { u32::MAX } else { 0 }), splat(if v47 { u32::MAX } else { 0 }));
							v56 = v53;
							break 'b8;
						} else {
							v56 = splat(if v47 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v57 = v56;
					v58 = and_r(v37, v57);
					v59 = any(&v58);
					if v59 {
						'b25: {
							v61 = a0.wrapping_add(328u64);
							v62 = (((v61 as u64)) as *const u32).read_unaligned();
							v63 = v62.wrapping_sub(1u32);
							v64 = a0.wrapping_add(184u64);
							v66 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v67 = v66.wrapping_add(v63);
							v68 = (((v64 as u64)) as *const u64).read_unaligned();
							v70 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v76 = (((v68.wrapping_add(((v70.wrapping_add(((4u32.wrapping_mul(v63) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v61 as u64)) as *mut u32).write_unaligned(v76);
							v79 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v80 = i3b16f076241cda2a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = fla((cx.fp as u64).wrapping_add(1792), 80);
									cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v64 as u64); 8], &v83, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v83, v87, splat(v67 as u32), splat(v101 as u32));
										v104 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
										v106 = bsl_r(v83, ge64s(v102, splat64(v104 as u64)), splat(if v91 { u32::MAX } else { 0 }));
										v109 = v106;
										break 'b29;
									} else {
										v109 = splat(if v91 { u32::MAX } else { 0 });
										break 'b29;
									}
								}
								v110 = bsl_r(v83, v109, v81);
								v94 = v110;
								break 'b25;
							} else {
								v94 = v81;
								break 'b25;
							}
						}
						'b38: {
							v95 = v94;
							v96 = and_r(v58, v95);
							v97 = bic_r(v58, v96);
							v98 = bic_r(v97, v38);
							v99 = any(&v98);
							if v99 {
								'b46: {
									v113 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v115 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v116 = i7fe123bfd9035542(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v141 = bsl_r(v118, splat(v67 as u32), v39);
										v142 = orr_r(v38, v118);
										(v131, v132) = (v142, v141);
										break 'b46;
									} else {
										(v131, v132) = (v38, v39);
										break 'b46;
									}
								}
								v133 = bic_r(v98, v96);
								v134 = bic_r(v133, v131);
								v135 = any(&v134);
								if v135 {
									v145 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v145 != 0u64)) {
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v122, v123) = (v131, v132);
										break 'b38;
									} else {
										(v122, v123) = (v131, v132);
										break 'b38;
									}
								} else {
									(v122, v123) = (v131, v132);
									break 'b38;
								}
							} else {
								(v122, v123) = (v38, v39);
								break 'b38;
							}
						}
						v124 = bic_r(v58, v122);
						(v37, v38, v39) = (v124, v122, v123);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v42 = bic_r(v33, v38);
				v43 = any(&v42);
				if v43 {
					'b20: {
						if v43 {
							v172 = a0.wrapping_add(328u64);
							v173 = (((v172 as u64)) as *const u32).read_unaligned();
							v174 = a0.wrapping_add(332u64);
							v175 = (((v174 as u64)) as *const u32).read_unaligned();
							if ((v173 < v175)) {
								(v160, v161, v162) = (v42, v38, v39);
								'l26: loop {
									'b39: {
										v163 = a0.wrapping_add(320u64);
										v164 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v164 == 1u32)) {
											v182 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v184 = (((base_on(&v160, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v185 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
											v186 = ia66eb474474b84b1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v182, 0u32, v184, v185);
											v191 = splat(v186 as u32);
											break 'b39;
										} else {
											v188 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v188 == 4u32)) {
												v211 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
												v213 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v215 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v220 = (((base_on(&v160, (v213.wrapping_add(((v215.wrapping_add(4u32.wrapping_mul(v211)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v191 = splat(v220 as u32);
												break 'b39;
											} else {
												v222 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v222 == 5u32)) {
													v225 = a0.wrapping_add(184u64);
													v227 = (((base_on(&v160, (v225.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v229 = (((base_on(&v160, (v225.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v231 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v233 = v229.wrapping_add(((v231 as u64)));
													v234 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v235 = i575b67babbdc3088(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v233, v234);
													v237 = add_r(splat(v227 as u32), (lo::<2, 4>(v235)));
													v191 = v237;
													break 'b39;
												} else {
													v239 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v191 = splat(v239 as u32);
													break 'b39;
												}
											}
										}
									}
									'b56: {
										v192 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v160) { (((v172 as u64)) as *mut u32).write_unaligned(v192.wrapping_add(1u32)); }
										v195 = a0.wrapping_add(184u64);
										v197 = (((base_on(&v160, (v195.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v198 = clt_r(v191, splat(v197 as u32));
										v199 = v198;
										v200 = bic_r(v160, v199);
										v202 = (((base_on(&v200, (v195.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v205 = orr_r(v198, cge_r(v191, splat(v202 as u32)));
										v206 = and_r(v160, v205);
										v207 = bic_r(v160, v206);
										v208 = bic_r(v207, v161);
										v209 = any(&v208);
										if v209 {
											'b59: {
												v241 = (((v163 as u64)) as *const u32).read_unaligned();
												v242 = (v241 == 0u32);
												if v242 {
													v251 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v252 = if87cc38d3034413c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v208, a0, v195, v191, v251);
													v254 = bsl_r(v208, cne_r(v252, splat((0i64 as i32) as u32)), splat(if v242 { u32::MAX } else { 0 }));
													v257 = v254;
													break 'b59;
												} else {
													v257 = splat(if v242 { u32::MAX } else { 0 });
													break 'b59;
												}
											}
											'b66: {
												v258 = v257;
												v259 = and_r(v208, v258);
												v260 = any(&v259);
												if v260 {
													v262 = (((v174 as u64)) as *const u32).read_unaligned();
													(((v172 as u64)) as *mut u32).write_unaligned(v262);
													v264 = orr_r(v206, v259);
													v267 = v264;
													break 'b66;
												} else {
													v267 = v206;
													break 'b66;
												}
											}
											v268 = bic_r(v208, v267);
											v269 = bic_r(v268, v161);
											v270 = any(&v269);
											if v270 {
												'b73: {
													v273 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v274 = if87cc38d3034413c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v195, v191, v273);
													v275 = cne_r(v274, splat((0i64 as i32) as u32));
													v276 = v275;
													v277 = bic_r(v269, v276);
													v278 = any(&v277);
													if v278 {
														'b74: {
															v281 = fla((cx.fp as u64).wrapping_add(1792), 80);
															cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v195 as u64); 8], &v277, 80);
															v283 = a0.wrapping_add(352u64);
															v284 = (((v283 as u64)) as *const u32).read_unaligned();
															v285 = (v284 != 4294967295u32);
															if v285 {
																v293 = (((v283 as u64)) as *const u32).read_unaligned();
																v294 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v277, v281, v191, splat(v293 as u32));
																v296 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v298 = bsl_r(v277, ge64s(v294, splat64(v296 as u64)), splat(if v285 { u32::MAX } else { 0 }));
																v301 = v298;
																break 'b74;
															} else {
																v301 = splat(if v285 { u32::MAX } else { 0 });
																break 'b74;
															}
														}
														v302 = bsl_r(v277, v301, v275);
														v288 = v302;
														break 'b73;
													} else {
														v288 = v275;
														break 'b73;
													}
												}
												'b79: {
													v289 = v288;
													v290 = and_r(v269, v289);
													v291 = any(&v290);
													if v291 {
														'b80: {
															v305 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v305 != 0u64)) {
																{ let b = bits(&v290); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b80;
															} else {
																break 'b80;
															}
														}
														v318 = orr_r(v267, v290);
														v309 = v318;
														break 'b79;
													} else {
														v309 = v267;
														break 'b79;
													}
												}
												v310 = bic_r(v269, v309);
												v311 = bic_r(v310, v161);
												v312 = any(&v311);
												if v312 {
													'b87: {
														v321 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v323 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v324 = i312f74911de1117c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v311, a0, v321, v323, v195, v191);
														v325 = v324;
														v326 = and_r(v311, v325);
														v327 = any(&v326);
														if v327 {
															'b88: {
																v331 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v331 != 0u64)) {
																	{ let b = bits(&v326); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v331.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b88;
																} else {
																	break 'b88;
																}
															}
															v345 = bsl_r(v326, v191, v162);
															v346 = orr_r(v161, v326);
															(v335, v336) = (v346, v345);
															break 'b87;
														} else {
															(v335, v336) = (v161, v162);
															break 'b87;
														}
													}
													v337 = bic_r(v311, v309);
													v338 = bic_r(v337, v335);
													v339 = any(&v338);
													if v339 {
														v349 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v349 != 0u64)) {
															{ let b = bits(&v338); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v349.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v245, v246) = (v335, v336);
															break 'b56;
														} else {
															(v245, v246) = (v335, v336);
															break 'b56;
														}
													} else {
														(v245, v246) = (v335, v336);
														break 'b56;
													}
												} else {
													(v245, v246) = (v161, v162);
													break 'b56;
												}
											} else {
												(v245, v246) = (v161, v162);
												break 'b56;
											}
										} else {
											(v245, v246) = (v161, v162);
											break 'b56;
										}
									}
									v247 = bic_r(v160, v245);
									v248 = any(&v247);
									if v248 {
										v357 = (((v172 as u64)) as *const u32).read_unaligned();
										v358 = (((v174 as u64)) as *const u32).read_unaligned();
										if ((v357 < v358)) {
											(v160, v161, v162) = (v247, v245, v246);
											continue 'l26;
										} else {
											(v167, v168) = (v245, v246);
											break 'b20;
										}
									} else {
										(v167, v168) = (v245, v246);
										break 'b20;
									}
								}
							} else {
								(v167, v168) = (v38, v39);
								break 'b20;
							}
						} else {
							(v167, v168) = (v38, v39);
							break 'b20;
						}
					}
					v169 = bic_r(v42, v167);
					v170 = any(&v169);
					if v170 {
						v364 = a0.wrapping_add(316u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						if ((v365 == 4294967295u32)) {
							v369 = bsl_r(v169, splat(4294967295u32 as u32), v168);
							v370 = orr_r(v167, v169);
							(v155, v156) = (v370, v369);
							break 'b15;
						} else {
							if v170 {
								v373 = (((v364 as u64)) as *const u32).read_unaligned();
								i5253c95cbb6bea3c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v169, a0, v373);
								(v155, v156) = (v167, v168);
								break 'b15;
							} else {
								(v155, v156) = (v167, v168);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v167, v168);
						break 'b15;
					}
				} else {
					(v155, v156) = (v38, v39);
					break 'b15;
				}
			}
			v157 = bic_r(v33, v155);
			v158 = any(&v157);
			if v158 {
				(v33, v34, v35) = (v157, v155, v156);
				continue 'l1;
			} else {
				return v156;
			}
		}
	}
}

/// `consolidate_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i0e18b97b8de82018(cx: Cx) {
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
	ic4200bf526bbb0a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_reading`, called.
pub(super) unsafe fn i0e2d97d8ca0633ea(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v8: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v84: u32;
	let mut v92: R<4>;
	let mut v93: u32;
	let mut v116: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: u64;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v210: R<4>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v193: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v439: R<4>;
	let mut v444: R<2>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: bool;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v296: bool;
	let mut v288: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<4>;
	let mut v336: R<4>;
	let mut v337: bool;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v340: u64;
	let mut v364: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v272: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v384: bool;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v405: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 7] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((cx.fp as u64).wrapping_add(1024), 24);
			{ let i = words2(iota(0)); stj_u64(v8, a0, |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v37 = fla((cx.fp as u64).wrapping_add(1032), 24);
			{ let i = words2(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v39 = fla((cx.fp as u64).wrapping_add(1036), 24);
			{ let i = words2(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64).wrapping_add(1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v41 = fla((cx.fp as u64).wrapping_add(1040), 24);
			{ let i = words2(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v43 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
					v56 = v55;
					v57 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<2, 4>(eor_r(v96, sub64(R([vdupq_n_u32(0); 4]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 4]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
				v118 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v170, v35);
											v175 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v240, v35);
														v246 = bsl_w(v240, add64(v221, v244), v221);
														v247 = (v220 > 0u64);
														if v247 {
															v251 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v247 { u32::MAX } else { 0 }));
															v254 = v251;
															break 'b64;
														} else {
															v254 = splat(if v247 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v257 = orr_r(v254, ge64(v246, splat64(4096u64 as u64)));
														v258 = and_r(v240, v257);
														v259 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v222);
														v260 = orr_r(v223, v258);
														v261 = bic_r(v240, v260);
														v262 = any(&v261);
														if v262 {
															v264 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v261, v35);
															v267 = bsl_w(v261, add64(v224, mul64(v264, v264)), v224);
															v270 = v267;
															break 'b76;
														} else {
															v270 = v224;
															break 'b76;
														}
													}
													if v262 {
														v272 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v261, v272, v246, v259, v260, v270);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v260, v259, v270);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v276 = ceq_r(v56, splat(2u32 as u32));
									v277 = and_r(v199, v276);
									v278 = bic_r(v199, v276);
									v279 = any(&v277);
									if v279 {
										(v290, v291, v292, v293, v294, v295) = (v277, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v296 = any(&v290);
												if v296 {
													v309 = lt64(splat64(v291 as u64), v117);
													v310 = v309;
													v311 = and_r(v290, v310);
													v312 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v314 = and_r(v309, v312);
													v315 = and_r(v290, v314);
													v316 = any(&v315);
													if v316 {
														v319 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v315, v35);
														v320 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v315, v35);
														v322 = ge64(v319, splat64(4294967296u64 as u64));
														v323 = and_r(v315, v322);
														v324 = bsl_r(v323, splat(if false { u32::MAX } else { 0 }), v292);
														v325 = orr_r(v293, v323);
														v326 = bic_r(v315, v325);
														v328 = lt64(splat64(0u64 as u64), v320);
														v329 = and_r(v326, v328);
														v333 = bsl_w(v329, add64(v294, splat64(1u64 as u64)), v294);
														v336 = bsl_w(v329, add64(v295, mul64(v320, v320)), v295);
														v337 = any(&v326);
														if v337 {
															v340 = v291.wrapping_add(1u64);
															(v290, v291, v292, v293, v294, v295) = (v326, v340, v324, v325, v333, v336);
															continue 'l62;
														} else {
															(v298, v299, v300, v301) = (v325, v324, v333, v336);
															break 'b73;
														}
													} else {
														(v298, v299, v300, v301) = (v293, v292, v294, v295);
														break 'b73;
													}
												} else {
													(v298, v299, v300, v301) = (v293, v292, v294, v295);
													break 'b73;
												}
											}
											v302 = bic_r(v277, v298);
											v304 = lt64(splat64(1024u64 as u64), v117);
											v305 = and_r(v302, v304);
											v306 = bsl_r(v305, splat(if false { u32::MAX } else { 0 }), v299);
											v307 = orr_r(v298, v305);
											(v284, v285, v286, v287) = (v306, v307, v300, v301);
											break 'b63;
										}
									} else {
										(v284, v285, v286, v287) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v288 = any(&v278);
								if v288 {
									'b80: {
										v344 = ceq_r(v56, splat(3u32 as u32));
										v345 = and_r(v278, v344);
										v346 = bic_r(v278, v344);
										v347 = any(&v345);
										if v347 {
											(v359, v360, v361, v362, v363) = (v345, 0u64, splat64(0u64 as u64), v284, v285);
											'l79: loop {
												'b87: {
													v364 = any(&v359);
													if v364 {
														v371 = lt64(splat64(v360 as u64), v117);
														v372 = v371;
														v373 = and_r(v359, v372);
														v374 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
														v376 = and_r(v371, v374);
														v377 = and_r(v359, v376);
														v378 = any(&v377);
														if v378 {
															'b92: {
																v381 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v377, v35);
																v383 = bsl_w(v377, add64(v361, v381), v361);
																v384 = (v360 > 0u64);
																if v384 {
																	v388 = bsl_r(v377, eq64(v381, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v394 = orr_r(v391, ge64(v383, splat64(8192u64 as u64)));
																v395 = and_r(v377, v394);
																v396 = bsl_r(v395, splat(if false { u32::MAX } else { 0 }), v362);
																v397 = orr_r(v363, v395);
																v398 = bic_r(v377, v397);
																v399 = any(&v398);
																if v399 {
																	v401 = i236136f3adac77ef(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v398, v35);
																	break 'b95;
																} else {
																	break 'b95;
																}
															}
															if v399 {
																v405 = v360.wrapping_add(1u64);
																(v359, v360, v361, v362, v363) = (v398, v405, v383, v396, v397);
																continue 'l79;
															} else {
																(v366, v367) = (v397, v396);
																break 'b87;
															}
														} else {
															(v366, v367) = (v363, v362);
															break 'b87;
														}
													} else {
														(v366, v367) = (v363, v362);
														break 'b87;
													}
												}
												v368 = bic_r(v345, v366);
												v369 = any(&v368);
												if v369 {
													v408 = i2b0d8bde26a6041b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v368, v79, v80, v57);
													v410 = bsl_w(v368, v408, v286);
													v411 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v368, v57, v57);
													v413 = lt64(v116, v57);
													v414 = bic_r(v368, v413);
													v416 = lt64(v411, v116);
													v417 = bic_r(v414, v416);
													v420 = bsl_w(v368, bsl_w(v414, bsl_w(v417, v116, v411), v57), v287);
													(v352, v353, v354, v355) = (v367, v366, v410, v420);
													break 'b80;
												} else {
													(v352, v353, v354, v355) = (v367, v366, v286, v287);
													break 'b80;
												}
											}
										} else {
											(v352, v353, v354, v355) = (v284, v285, v286, v287);
											break 'b80;
										}
									}
									v356 = bsl_r(v346, splat(if false { u32::MAX } else { 0 }), v352);
									v357 = orr_r(v353, v346);
									(v203, v204, v205, v206) = (v357, v356, v354, v355);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v285, v284, v286, v287);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v423 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
						v424 = ceq_r(v423, R([vdupq_n_u32(0); 2]));
						v425 = v424;
						v426 = bic_r(v207, v425);
						v427 = ld_u32(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v430 = orr_r(v424, cne_r(v427, a2));
						v431 = and_r(v207, v430);
						v432 = bsl_r(v431, splat(if false { u32::MAX } else { 0 }), v204);
						v433 = orr_r(v203, v431);
						v434 = bic_r(v207, v433);
						v435 = any(&v434);
						if v435 {
							sta_u64(a3, v434, v57);
							v439 = add64(a3, splat64(8u64 as u64));
							sta_u64(v439, v434, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v434, v206);
							v444 = bsl_r(v434, splat(if true { u32::MAX } else { 0 }), v432);
							v53 = v444;
							break 'b5;
						} else {
							v53 = v432;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = ifbd50cf79a037948(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `wv_next`, called.
pub(super) unsafe fn i0e6037d1f98d513c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v15 = ceq_r(a1, splat(2u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(8u64);
			v20 = (((v19 as u64)) as *const u64).read_unaligned();
			v21 = a0.wrapping_add(40u64);
			v22 = (((v19 as u64)) as *const u64).read_unaligned();
			v23 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v20, v21, v22, a3);
			v24 = (((v19 as u64)) as *const u64).read_unaligned();
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			v26 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v24, v21, v25, a2);
			v28 = clt_r(v23, v26);
			v29 = bic_r(v16, v28);
			v30 = bsl_r(v29, splat(4294967295u32 as u32), v23);
			(v33, v34) = (v16, v30);
			break 'b3;
		} else {
			(v33, v34) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v35 = bic_r(v0, v33);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v39 = ceq_r(a1, splat(3u32 as u32));
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v46 = add_r(a3, splat(1u32 as u32));
					v49 = (((a0.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v51 = clt_r(v46, splat(v49 as u32));
					v52 = bic_r(v40, v51);
					v54 = bsl_r(v40, bsl_r(v52, splat(4294967295u32 as u32), v46), v34);
					v55 = orr_r(v33, v40);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v33, v34);
					break 'b9;
				}
			}
			v60 = bic_r(v35, v58);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v59);
			v44 = v61;
			break 'b8;
		} else {
			v44 = v34;
			break 'b8;
		}
	}
	return v44;
}

/// `k0_pass_clear_items`'s chunk of every lane.
pub(super) unsafe fn i0e97e576d255127e(cx: Cx) {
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
	i430741d29b2a0f2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_freeze`, called.
pub(super) unsafe fn i0ec35c158cb03d5c(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (cx.fp as u64).wrapping_add(7168);
	i3b6ea57562626540(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0);
	v20 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (cx.fp as u64).wrapping_add(14080);
	i4dbdef45f14710b7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, a1);
	v31 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 248);
	v33 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `wave_semi_count_items`'s chunk of every lane.
pub(super) unsafe fn i0edc7838c8c80427(cx: Cx) {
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
	i247abe775c18fe6a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords`'s chunk of every lane.
pub(super) unsafe fn i0ee1d51288039860(cx: Cx) {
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
	i032ac6c34fc6c005(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `one_chunk`, called.
pub(super) unsafe fn i0eef6a9b760dde19(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `k0_put`, called.
pub(super) unsafe fn i0ef2a9d5bfc2423b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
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
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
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
					v52 = (cx.fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i75789c663692e724(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `ch_term`, called.
pub(super) unsafe fn i0f04477417e2dcda(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words2(v21)[first(&v1) & 7] as u32);
		v23 = idd3d300332f9167b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v1, a0, v22, a1, a2);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v26, a0, v29, v23, splat(2u32 as u32));
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words2(v40)[first(&v36) & 7] as u32);
				v42 = idd3d300332f9167b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v36, a0, v41, a1, a2);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v45, a0, v51, v42, splat(2u32 as u32));
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words2(v64)[first(&v60) & 7] as u32);
					v66 = idd3d300332f9167b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v60, a0, v65, a1, a2);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v69, a0, v73, v66, splat(2u32 as u32));
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words2(v86)[first(&v82) & 7] as u32);
					v88 = idd3d300332f9167b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v82, a0, v87, a1, a2);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

