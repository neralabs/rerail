//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic445941c2f1ca3f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v60: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v100: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v128: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v164: u32;
	let mut v165: u64;
	let mut v161: bool;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v222: u32;
	let mut v224: u32;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: u32;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: u32;
	let mut v287: R<1>;
	let mut v289: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v310: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v336: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: u64;
	let mut v346: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v357: u64;
	let mut v355: bool;
	let mut v362: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v382: u32;
	v18 = k;
	v48 = 0u32;
	v60 = false;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (cx.fp as u64 + 7936);
	v73 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v75 = (cx.fp as u64 + 40960);
	{ let f = [(v75 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v73 as u64) as *mut u8, 176); }
	{ let f = [(v73 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v72 as u64) as *mut u8, 176); }
	v78 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, a27);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v100 = add_r(splat(a27.wrapping_sub(v82).wrapping_mul(16u32) as u32), a28);
			v105 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v100, splat(v105 as u32));
			v107 = v106;
			v108 = bic_r(v18, v107);
			v109 = any(&v108);
			if v109 {
				'b8: {
					v112 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v113 = (v112 != 0u32);
					if v113 {
						v128 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v124 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v126 = bsl_r(v108, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
						v128 = v126;
						break 'b8;
					}
				}
				v129 = bsl_r(v108, v128, v106);
				v116 = v129;
				break 'b7;
			} else {
				v116 = v106;
				break 'b7;
			}
		}
		v117 = v116;
		v118 = and_r(v18, v117);
		v119 = bic_r(v18, v118);
		v120 = any(&v119);
		if v120 {
			'b18: {
				'b13: {
					v132 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v134 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v134 == 4u32)) {
						break 'b13;
					} else {
						if ((v134 == 3u32)) {
							break 'b13;
						} else {
							(v159, v160) = (v119, v118);
							break 'b18;
						}
					}
				}
				v139 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v119, v72, v139);
				v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v146 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v119, v97, 10u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v142)) as u64)) as u64));
				v148 = ceq_r(v146, R([vdupq_n_u32(0); 1]));
				v149 = and_r(v119, v148);
				v150 = orr_r(v118, v149);
				v151 = bic_r(v119, v150);
				v152 = any(&v151);
				if v152 {
					v164 = (((v86.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v151, v72, v164);
					(((v165.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
					if ((v134 == 3u32)) {
						return ;
					} else {
						(v159, v160) = (v151, v150);
						break 'b18;
					}
				} else {
					(v159, v160) = (v151, v150);
					break 'b18;
				}
			}
			v161 = any(&v159);
			if v161 {
				v174 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v72, v174);
				v177 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v72, v177);
				v179 = v178.wrapping_add(352u64);
				v180 = (((v179 as u64)) as *const u32).read_unaligned();
				v181 = (v180 == 0u32);
				v182 = splat(if v181 { u32::MAX } else { 0 });
				v183 = bic_r(v159, v182);
				v184 = v178.wrapping_add(356u64);
				v185 = (((base_on(&v183, (v184 as u64)) as u64)) as *const u32).read_unaligned();
				v188 = splat(if ((v181 | ((v185 != 0u32)))) { u32::MAX } else { 0 });
				v189 = and_r(v159, v188);
				v190 = orr_r(v160, v189);
				v191 = bic_r(v159, v190);
				v192 = any(&v191);
				if v192 {
					'b27: {
						v196 = (((v178.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v198 = splat(if ((v196 != 0u32)) { u32::MAX } else { 0 });
						v199 = and_r(v191, v198);
						v200 = any(&v199);
						if v200 {
							(((v184 as u64)) as *mut u32).write_unaligned(1u32);
							v204 = orr_r(v190, v199);
							v207 = v204;
							break 'b27;
						} else {
							v207 = v190;
							break 'b27;
						}
					}
					v208 = bic_r(v191, v207);
					v209 = any(&v208);
					if v209 {
						'b33: {
							if v209 {
								(v213, v214, v215, v216, v217, v218, v219, v220) = (0u32, splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
								'l32: loop {
									'b40: {
										v222 = v132.wrapping_mul(8u32).wrapping_add(v213);
										v224 = (((v175.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v230 = (((v175.wrapping_add(((v224.wrapping_add(128u32.wrapping_mul(v222)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v232 = bsl_r(v208, splat(if ((v230 != 0u32)) { u32::MAX } else { 0 }), v214);
										v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
										v235 = and_r(v208, v234);
										v236 = bic_r(v208, v235);
										v237 = bic_r(v236, v207);
										v238 = any(&v237);
										if v238 {
											'b43: {
												v249 = (((v86.wrapping_add((((2u32.wrapping_add(v213) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v237, v72, v249);
												v252 = (((v250.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
												v254 = bsl_r(v237, splat(if ((v252 == 810440018u32)) { u32::MAX } else { 0 }), v215);
												v255 = v254;
												v256 = and_r(v237, v255);
												v257 = bic_r(v237, v255);
												v258 = any(&v256);
												if v258 {
													v269 = (((v250.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v271 = (((v250.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
													v273 = splat(if ((v269 < v271)) { u32::MAX } else { 0 });
													v274 = and_r(v256, v273);
													v275 = bic_r(v256, v273);
													v277 = bsl_r(v275, splat(v271 as u32), bsl_r(v274, splat(v269 as u32), v216));
													v278 = bsl_r(v256, v277, v217);
													(v281, v282) = (v278, v277);
													break 'b43;
												} else {
													(v281, v282) = (v217, v216);
													break 'b43;
												}
											}
											v283 = bsl_r(v257, splat(0u32 as u32), v281);
											v285 = (((base_on(&v256, (v250.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
											v287 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, splat(v285 as u32), v218));
											v289 = 384u32.wrapping_add(8u32.wrapping_mul(v213));
											v292 = v178.wrapping_add(((v289.wrapping_add(4u32) as u64)));
											v293 = (((v292 as u64)) as *const u32).read_unaligned();
											v295 = cgt_r(v287, splat(0u32 as u32));
											v296 = and_r(v237, v295);
											v297 = bsl_r(v296, splat(if true { u32::MAX } else { 0 }), v219);
											v299 = cgt_r(v283, splat(v293 as u32));
											v300 = and_r(v237, v299);
											v301 = bsl_r(v300, splat(if true { u32::MAX } else { 0 }), v220);
											if ((v134 == 2u32)) {
												(((v178.wrapping_add(((v289 as u64))) as u64)) as *mut u32).write_unaligned(v293);
												(((v292 as u64)) as *mut u32).write_unaligned((words1(v283)[last(&v237)] as u32));
												(v261, v262, v263, v264, v265, v266) = (v254, v282, v283, v287, v297, v301);
												break 'b40;
											} else {
												(v261, v262, v263, v264, v265, v266) = (v254, v282, v283, v287, v297, v301);
												break 'b40;
											}
										} else {
											(v261, v262, v263, v264, v265, v266) = (v215, v216, v217, v218, v219, v220);
											break 'b40;
										}
									}
									if v209 {
										v310 = v213.wrapping_add(1u32);
										if v209 {
											if ((v310 < 8u32)) {
												(v213, v214, v215, v216, v217, v218, v219, v220) = (v310, v232, v261, v262, v263, v264, v265, v266);
												continue 'l32;
											} else {
												(v240, v241) = (v265, v266);
												break 'b33;
											}
										} else {
											(v240, v241) = (v265, v266);
											break 'b33;
										}
									} else {
										(v240, v241) = (v265, v266);
										break 'b33;
									}
								}
							} else {
								(v240, v241) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
								break 'b33;
							}
						}
						if v209 {
							if ((v134 == 2u32)) {
								return ;
							} else {
								if v209 {
									'b56: {
										v323 = v240;
										v324 = and_r(v208, v323);
										v325 = any(&v324);
										if v325 {
											(((v184 as u64)) as *mut u32).write_unaligned(2u32);
											v329 = orr_r(v207, v324);
											v332 = v329;
											break 'b56;
										} else {
											v332 = v207;
											break 'b56;
										}
									}
									v333 = bic_r(v208, v332);
									v334 = any(&v333);
									if v334 {
										'b63: {
											v336 = v178.wrapping_add(364u64);
											v337 = (((v336 as u64)) as *const u32).read_unaligned();
											v339 = splat(if ((v337 == 1u32)) { u32::MAX } else { 0 });
											v340 = and_r(v333, v339);
											v341 = bic_r(v333, v339);
											v342 = any(&v340);
											if v342 {
												'b64: {
													v345 = v178.wrapping_add(372u64);
													v346 = (((v345 as u64)) as *const u32).read_unaligned();
													(((v345 as u64)) as *mut u32).write_unaligned(0u32);
													v349 = splat(if ((v346 != 0u32)) { u32::MAX } else { 0 });
													v350 = and_r(v340, v349);
													v351 = bic_r(v340, v349);
													v352 = any(&v350);
													if v352 {
														v357 = v178.wrapping_add(368u64);
														(((v357 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v346));
														break 'b64;
													} else {
														break 'b64;
													}
												}
												v362 = any(&v351);
												if v362 {
													(((v336 as u64)) as *mut u32).write_unaligned(2u32);
													break 'b63;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										'b71: {
											v355 = any(&v341);
											if v355 {
												(((v336 as u64)) as *mut u32).write_unaligned(0u32);
												v369 = ceq_r(v241, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v341, v369);
												v371 = any(&v370);
												if v371 {
													(((v184 as u64)) as *mut u32).write_unaligned(1u32);
													v379 = orr_r(v332, v370);
													v374 = v379;
													break 'b71;
												} else {
													v374 = v332;
													break 'b71;
												}
											} else {
												v374 = v332;
												break 'b71;
											}
										}
										v375 = bic_r(v333, v374);
										v376 = any(&v375);
										if v376 {
											v382 = (((v179 as u64)) as *const u32).read_unaligned();
											(((v179 as u64)) as *mut u32).write_unaligned(v382.wrapping_add(1u32));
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
}

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a8739055b97d25(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4b1ddc99f05141f(cx: Cx) {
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
	i72867e9ff614e420(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4b9666f03568600(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v243: u64;
	let mut v244: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v240: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	v17 = k;
	v60 = (l64(a3)[first(&v17)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v17, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 39424);
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v17)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v17)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v17, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v17, v74);
		v76 = bic_r(v17, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(16u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b13: {
					v141 = lda_u32(add64(v89, splat64(12u64 as u64)), v137);
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v141);
					v144 = lda_u32(add64(v95, splat64(4u64 as u64)), v137);
					v146 = cne_r(v144, splat(0u32 as u32));
					v147 = and_r(v137, v146);
					v148 = any(&v147);
					if v148 {
						sta_u32(add64(v142, splat64(320u64 as u64)), v147, splat(0u32 as u32));
						sta_u32(add64(v142, splat64(324u64 as u64)), v147, splat(0u32 as u32));
						sta_u64(add64(v142, splat64(328u64 as u64)), v147, splat64(0u64 as u64));
						sta_u64(add64(v142, splat64(336u64 as u64)), v147, splat64(0u64 as u64));
						sta_u64(add64(v142, splat64(344u64 as u64)), v147, splat64(0u64 as u64));
						v161 = add64(v142, splat64(352u64 as u64));
						v163 = lda_u32(add64(v95, splat64(12u64 as u64)), v147);
						v165 = cne_r(v163, splat(0u32 as u32));
						v166 = bic_r(v147, v165);
						sta_u32(v161, v147, bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)));
						sta_u32(add64(v142, splat64(356u64 as u64)), v147, splat(0u32 as u32));
						sta_u32(add64(v142, splat64(360u64 as u64)), v147, splat(0u32 as u32));
						v173 = add64(v142, splat64(364u64 as u64));
						v175 = lda_u32(add64(v95, splat64(8u64 as u64)), v147);
						v177 = ceq_r(v175, splat(1u32 as u32));
						v178 = bic_r(v147, v177);
						sta_u32(v173, v147, bsl_r(v178, splat(1u32 as u32), splat(0u32 as u32)));
						sta_u32(add64(v142, splat64(368u64 as u64)), v147, splat(0u32 as u32));
						sta_u32(add64(v142, splat64(372u64 as u64)), v147, splat(0u32 as u32));
						(v220, v221) = (v147, splat(0u32 as u32));
						'l12: loop {
							v222 = any(&v220);
							if v222 {
								v225 = clt_r(v221, splat(16u32 as u32));
								v226 = and_r(v220, v225);
								v227 = any(&v226);
								if v227 {
									sta_u32(add64(v142, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v221)), R([vdupq_n_u32(0); 1]))), v226, splat(0u32 as u32));
									v235 = bic_r(v226, v136);
									v236 = any(&v235);
									if v236 {
										v240 = bsl_r(v235, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221) = (v235, v240);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v188 = lda_u32(add64(v89, splat64(0u64 as u64)), v137);
				v189 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v188);
				v191 = lda_u32(add64(v95, splat64(8u64 as u64)), v137);
				v193 = lda_u32(add64(v89, splat64(4u64 as u64)), v137);
				v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v193);
				v196 = lda_u32(add64(v89, splat64(20u64 as u64)), v137);
				v197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v196);
				v198 = (l64(v189)[first(&v137)] as u64);
				v199 = (l64(v194)[first(&v137)] as u64);
				v200 = (l64(v142)[first(&v137)] as u64);
				v201 = (l64(v197)[first(&v137)] as u64);
				v202 = (words1(v191)[first(&v137)] as u32);
				v203 = id13e494baf48569e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v198, v199, v200, v201, v202);
				v205 = lda_u32(add64(v189, splat64(496u64 as u64)), v137);
				v206 = add_r(splat(4u32 as u32), v205);
				v210 = cat_w(add_r(splat(384u32 as u32), mul_r(mul_r(splat(4u32 as u32), v206), splat(v203 as u32))), R([vdupq_n_u32(0); 1]));
				v211 = (l64(v105)[first(&v137)] as u64);
				v212 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v211, 2u32, v210);
				v214 = ceq_r(v212, R([vdupq_n_u32(0); 1]));
				v215 = and_r(v137, v214);
				v216 = orr_r(v136, v215);
				v217 = bic_r(v137, v216);
				v218 = any(&v217);
				if v218 {
					v243 = (l64(v105)[first(&v217)] as u64);
					v244 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v217, v243, 4u32, 384u64);
					if ((!v244)) {
						return ;
					} else {
						if v218 {
							v251 = lda_u32(add64(v89, splat64(8u64 as u64)), v217);
							v252 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v217, v66, v251);
							v254 = lda_u32(add64(v89, splat64(16u64 as u64)), v217);
							v255 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v217, v66, v254);
							sta_u32(add64(v252, splat64(320u64 as u64)), v217, splat(v203 as u32));
							sta_u32(add64(v252, splat64(324u64 as u64)), v217, v206);
							sta_u32(add64(v255, splat64(320u64 as u64)), v217, splat(0u32 as u32));
							sta_u32(add64(v255, splat64(324u64 as u64)), v217, v206);
							return ;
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
		ib3bfd2c0fe91d843(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce09ef4e4ca123(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic54616cb27ebf801(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v30: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v61: u32;
	let mut v55: bool;
	let mut v56: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27, v28) = (v1, v23, v16, v7);
	'l1: loop {
		'b4: {
			v30 = a1.wrapping_add(8u32.wrapping_mul(v26));
			v32 = a0.wrapping_add(((v30 as u64)));
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = a0.wrapping_add(((v30.wrapping_add(4u32) as u64)));
			v37 = (((base_on(&v25, (v36 as u64)) as u64)) as *const u32).read_unaligned();
			if ((v33 == 0u32)) {
				if any(&v25) { (((v32 as u64)) as *mut u32).write_unaligned(a3); }
				if any(&v25) { (((v36 as u64)) as *mut u32).write_unaligned(a4); }
				v42 = if any(&v25) { true } else { v27 };
				v43 = orr_r(v28, v25);
				(v47, v48) = (v43, v42);
				break 'b4;
			} else {
				if ((v33 == a3)) {
					if ((v37 == a4)) {
						v55 = if any(&v25) { false } else { v27 };
						v56 = orr_r(v28, v25);
						(v47, v48) = (v56, v55);
						break 'b4;
					} else {
						(v47, v48) = (v28, v27);
						break 'b4;
					}
				} else {
					(v47, v48) = (v28, v27);
					break 'b4;
				}
			}
		}
		v49 = bic_r(v25, v47);
		v50 = any(&v49);
		if v50 {
			v61 = if any(&v49) { ((v26.wrapping_add(1u32) & v22)) } else { v26 };
			if v50 {
				(v25, v26, v27, v28) = (v49, v61, v48, v47);
				continue 'l1;
			} else {
				return v48;
			}
		} else {
			return v48;
		}
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic551e52ca5dde0fe(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v6 = fla(cx.fp as u64 + 6400, 352);
		v7 = fla(cx.fp as u64 + 17664, 352);
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			ife7495b74a6cefd4(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
			v15 = fla(cx.fp as u64 + 57856, 352);
			cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
			break 'b3;
		} else {
			i96ffa2f04516754e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, v8, a1);
			v19 = fla(cx.fp as u64 + 57856, 352);
			cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v23 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic55b8b1c56a9480a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned(a3);
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned(((a3 as i32)));
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5aab574a8154650(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5cd347dba24c255(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 7936, 352);
			v18 = fla(cx.fp as u64 + 19200, 352);
			icdc67787e3ed456a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = fla(cx.fp as u64 + 60928, 352);
			cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v0, 352);
			cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v0, 352);
			v23 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, splat64(a3 as u64));
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, splat64(a4 as u64)), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `phase_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5ee7b6cdc2eca6d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let mut v14: R<1>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v60: u64;
	let mut v64: u8;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u8;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v107: u32;
	let mut v109: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v111: u32;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: bool;
	let mut v192: bool;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v223: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v234: u32;
	let mut v242: u32;
	let mut v250: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v262: u32;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<1>;
	let mut v282: u64;
	let mut v280: bool;
	let mut v288: bool;
	'b4: {
		v14 = k;
		v41 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a1 as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v53 = v50.wrapping_sub(v52);
		if ((0u32 < v48)) {
			v56 = 0u32;
			'l3: loop {
				'b9: {
					v57 = (cx.fp as u64 + 13824);
					v60 = v57.wrapping_add((((v56 as u64)).wrapping_mul(4u64)));
					v64 = (((v41.wrapping_add(((32u32.wrapping_add(v56) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v64 as u32)) == 1u32)) {
						v107 = 8u32;
						break 'b9;
					} else {
						v107 = 65540u32;
						break 'b9;
					}
				}
				(((v60 as u64)) as *mut u32).write_unaligned(v107);
				v109 = any(&v14);
				if v109 {
					v111 = v56.wrapping_add(1u32);
					if v109 {
						if ((v111 < v48)) {
							v56 = v111;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v68 = (cx.fp as u64 + 15872);
	core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 24);
	(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
	v71 = (cx.fp as u64 + 15876);
	(((v71 as u64)) as *mut u32).write_unaligned(8u32);
	v73 = (cx.fp as u64 + 15880);
	(((v73 as u64)) as *mut u32).write_unaligned(4u32);
	v75 = (cx.fp as u64 + 15884);
	(((v75 as u64)) as *mut u32).write_unaligned(4u32);
	v77 = (cx.fp as u64 + 15888);
	(((v77 as u64)) as *mut u32).write_unaligned(4u32);
	v79 = (cx.fp as u64 + 15892);
	(((v79 as u64)) as *mut u32).write_unaligned(4u32);
	v81 = (cx.fp as u64 + 16640);
	core::ptr::write_bytes((v81 as u64) as *mut u8, 0, 8);
	(((v81 as u64)) as *mut u32).write_unaligned(65540u32);
	v84 = (cx.fp as u64 + 16644);
	(((v84 as u64)) as *mut u32).write_unaligned(4u32);
	v86 = (cx.fp as u64 + 13824);
	v88 = (((v41.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v90 = ibfca8730536cb1d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v86, v48, ((v88 as u32)), v52);
	v91 = ibfca8730536cb1d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v68, 6u32, 0u32, v50);
	v92 = ibfca8730536cb1d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v81, 2u32, 0u32, v53);
	v93 = ceq_r(v90, splat(4294967295u32 as u32));
	v95 = orr_r(v93, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = orr_r(v95, ceq_r(v92, splat(4294967295u32 as u32)));
	v99 = and_r(v14, v98);
	v100 = bic_r(v14, v99);
	v101 = any(&v100);
	if v101 {
		'b14: {
			if ((v44 != 4294967295u32)) {
				v122 = fla(cx.fp as u64 + 17664, 80);
				v123 = fla(cx.fp as u64 + 20224, 80);
				idb05026c0fb1dd2d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a0, v44);
				v125 = fla(cx.fp as u64 + 34304, 80);
				cpy(at((cx.fp as u64 + 20224), iota(0), 80), at((cx.fp as u64 + 34304), iota(0), 80), &v100, 80);
				cpy(at((cx.fp as u64 + 17664), iota(0), 80), at((cx.fp as u64 + 20224), iota(0), 80), &v100, 80);
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a0, v44);
				v130 = (((v128.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v131 = (v130 as u32);
				v132 = fla(cx.fp as u64 + 17712, 80);
				v133 = ld_u32(((cx.fp as u64 + 17712)) as *const u8, iota(0), 80);
				v134 = add_r(v90, splat(8u32 as u32));
				{ let i = words1(v134); stj_u32(v100, v133, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v138 = add_r(v90, splat(208u32 as u32));
				{ let i = words1(v138); stj_u32(v100, splat(v44 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v142 = add_r(v90, splat(144u32 as u32));
				v144 = add64(splat64(a2 as u64), cat_w(v142, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v142); stj_u64(v100, splat64(((v131 as i64)) as u64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v147 = add_r(v90, splat(4u32 as u32));
				v149 = add64(splat64(a2 as u64), cat_w(v147, R([vdupq_n_u32(0); 1])));
				v150 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v100, v147), 1);
				{ let i = words1(v147); stj_u32(v100, orr_r(v150, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v155 = fla(cx.fp as u64 + 17664, 216);
			ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a0);
			v157 = fla(cx.fp as u64 + 40960, 216);
			cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 40960), iota(0), 216), &v100, 216);
			v159 = ld_u32(((cx.fp as u64 + 17664)) as *const u8, iota(0), 216);
			v160 = (((cx.fp as u64 + 17664).wrapping_add(first(&v100) as u64 * 216)) as *const u32).read_unaligned();
			v161 = i5f46f7033dbabca5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v100, a2, a5, 1u32, v90, v160, true);
			v162 = ceq_r(v161, R([vdupq_n_u32(0); 1]));
			v163 = v162;
			v164 = bic_r(v100, v163);
			v165 = any(&v164);
			if v165 {
				v167 = i5f46f7033dbabca5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v164, a2, a5, 1u32, v91, 0u32, false);
				v169 = bsl_r(v164, ceq_r(v167, R([vdupq_n_u32(0); 1])), v162);
				v172 = v169;
				break 'b21;
			} else {
				v172 = v162;
				break 'b21;
			}
		}
		'b24: {
			v173 = v172;
			v174 = bic_r(v100, v173);
			v175 = any(&v174);
			if v175 {
				v177 = i5f46f7033dbabca5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v174, a2, a5, 1u32, v92, 0u32, false);
				v179 = bsl_r(v174, ceq_r(v177, R([vdupq_n_u32(0); 1])), v172);
				v182 = v179;
				break 'b24;
			} else {
				v182 = v172;
				break 'b24;
			}
		}
		v183 = v182;
		v184 = and_r(v100, v183);
		v185 = orr_r(v99, v184);
		v186 = bic_r(v100, v185);
		v187 = any(&v186);
		if v187 {
			'b29: {
				v190 = (((v41.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v191 = (v190 != 0u32);
				v192 = (!v191);
				if v192 {
					v195 = ib901185dec0f0b94(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v186, a2, a5, 1u32, v90, v52);
					v197 = bsl_r(v186, ceq_r(v195, R([vdupq_n_u32(0); 1])), splat(if v192 { u32::MAX } else { 0 }));
					v200 = v197;
					break 'b29;
				} else {
					v200 = splat(if v192 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v201 = v200;
				v202 = bic_r(v186, v201);
				v203 = any(&v202);
				if v203 {
					v205 = ib901185dec0f0b94(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v202, a2, a5, 1u32, v92, v53);
					v207 = bsl_r(v202, ceq_r(v205, R([vdupq_n_u32(0); 1])), v200);
					v210 = v207;
					break 'b32;
				} else {
					v210 = v200;
					break 'b32;
				}
			}
			v211 = v210;
			v212 = and_r(v186, v211);
			v213 = orr_r(v185, v212);
			v214 = bic_r(v186, v213);
			v215 = any(&v214);
			if v215 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v223 = a2.wrapping_add(336u64);
					(((v223 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 1])))[last(&v214)] as u64));
					v226 = a2.wrapping_add(344u64);
					(((v226 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 1])))[last(&v214)] as u64));
					v229 = a2.wrapping_add(352u64);
					(((v229 as u64)) as *mut u64).write_unaligned((l64(cat_w(v92, R([vdupq_n_u32(0); 1])))[last(&v214)] as u64));
					if v215 {
						v234 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v234 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v215 {
								v242 = v234.wrapping_add(4u32);
								if v215 {
									if ((v242 < 432u32)) {
										v234 = v242;
										continue 'l37;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							} else {
								break 'b38;
							}
						}
					} else {
						break 'b38;
					}
				}
				'b46: {
					if v215 {
						v250 = 0u32;
						'l45: loop {
							v253 = a2.wrapping_add(((432u32.wrapping_add(v250) as u64)));
							v256 = (((v41.wrapping_add(((v250 as u64))) as u64)) as *const u32).read_unaligned();
							(((v253 as u64)) as *mut u32).write_unaligned(v256);
							if v215 {
								v262 = v250.wrapping_add(4u32);
								if v215 {
									if ((v262 < 128u32)) {
										v250 = v262;
										continue 'l45;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							} else {
								break 'b46;
							}
						}
					} else {
						break 'b46;
					}
				}
				'b57: {
					if v191 {
						v270 = i8ebec3801b6b909f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v214, a0, a2, v52, a5);
						v272 = ceq_r(v270, splat(4294967295u32 as u32));
						v273 = and_r(v214, v272);
						v274 = orr_r(v213, v273);
						v275 = bic_r(v214, v274);
						v276 = any(&v275);
						if v276 {
							v282 = a2.wrapping_add(392u64);
							(((v282 as u64)) as *mut u64).write_unaligned((l64(cat_w(v270, R([vdupq_n_u32(0); 1])))[last(&v275)] as u64));
							v279 = v275;
							break 'b57;
						} else {
							v279 = v275;
							break 'b57;
						}
					} else {
						v279 = v214;
						break 'b57;
					}
				}
				v280 = any(&v279);
				if v280 {
					v288 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v279, a5, a4, ((v46 as u64)));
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
		return ;
	}
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5fb3eab8626de94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 51712);
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla(cx.fp as u64 + 19968, 144);
			v114 = fla(cx.fp as u64 + 24576, 144);
			i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla(cx.fp as u64 + 49152, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v101, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla(cx.fp as u64 + 20100, 144);
			v123 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
			v124 = fla(cx.fp as u64 + 20076, 144);
			v125 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i1ad8c7c19faa572f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 1])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 1]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					iafb448053266864c(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla(cx.fp as u64 + 29440, 144);
					i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v136, 144);
					cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v136, 144);
					v145 = fla(cx.fp as u64 + 20084, 144);
					v146 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = fla(cx.fp as u64 + 20072, 144);
					v150 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
					{ let i = words1(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = fla(cx.fp as u64 + 20064, 144);
					v157 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
					{ let i = words1(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words1(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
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
				v177 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
				v181 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				{ let i = words1(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
				v187 = fla(cx.fp as u64 + 20080, 144);
				v188 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
				{ let i = words1(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla(cx.fp as u64 + 20096, 144);
				v191 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
				{ let i = words1(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words1(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic66f88604f92778c(cx: Cx) {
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
	i63cf965aaa6ce050(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic70fc050466de460(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v308: bool;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v336: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v396: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: i64;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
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
				v62 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
				v65 = cne_r(and_r(v62, splat(65535u32 as u32)), splat(21u32 as u32));
				v66 = and_r(v1, v65);
				v67 = any(&v66);
				if v67 {
					sta_u32(a3, v66, a2);
					(v76, v77) = (v66, 4u32);
					break 'b6;
				} else {
					(v76, v77) = (v6, v8);
					break 'b6;
				}
			}
			v78 = bic_r(v1, v76);
			v79 = any(&v78);
			if v79 {
				v81 = add64(a0, splat64(8u64 as u64));
				v82 = lda_u64(v81, v78);
				v83 = add64(a0, splat64(32u64 as u64));
				v84 = lda_u64(v81, v78);
				v85 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v78, v82, v83, v84, a2);
				(v88, v89, v90, v91, v92, v93) = (v78, v85, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v94 = any(&v88);
						if v94 {
							v104 = cne_r(v89, splat(4294967295u32 as u32));
							v105 = and_r(v88, v104);
							v106 = any(&v105);
							if v106 {
								v109 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v105, a0, v89);
								v113 = bsl_r(v105, R(core::array::from_fn(|r| vshlq_u32(and_r(v109, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v90);
								v115 = ceq_r(v113, splat(26u32 as u32));
								v116 = and_r(v105, v115);
								v118 = ceq_r(v91, splat(0u32 as u32));
								v119 = and_r(v116, v118);
								v120 = bic_r(v116, v118);
								v122 = bsl_r(v120, v93, bsl_r(v119, v89, v92));
								v123 = bsl_r(v116, v122, v93);
								v125 = bsl_r(v116, add_r(v91, splat(1u32 as u32)), v91);
								v126 = bic_r(v105, v76);
								v127 = any(&v126);
								if v127 {
									v130 = i2514b4a18cf984fc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v126, a0, a2, v89);
									v131 = bsl_r(v126, v130, v89);
									(v88, v89, v90, v91, v92, v93) = (v126, v131, v113, v125, v122, v123);
									continue 'l9;
								} else {
									(v96, v97) = (v125, v123);
									break 'b14;
								}
							} else {
								(v96, v97) = (v91, v93);
								break 'b14;
							}
						} else {
							(v96, v97) = (v91, v93);
							break 'b14;
						}
					}
					'b19: {
						v99 = cne_r(v96, splat(1u32 as u32));
						v100 = and_r(v78, v99);
						v101 = any(&v100);
						if v101 {
							sta_u32(a3, v100, a2);
							v135 = bsl_r(v100, splat(5u32 as u32), splat(v77 as u32));
							v136 = orr_r(v76, v100);
							(v139, v140) = (v136, v135);
							break 'b19;
						} else {
							(v139, v140) = (v76, splat(v77 as u32));
							break 'b19;
						}
					}
					v141 = bic_r(v78, v139);
					v142 = any(&v141);
					if v142 {
						'b24: {
							v144 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v141, a0, v97, 29u32);
							v146 = cne_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v141, v146);
							v148 = any(&v147);
							if v148 {
								sta_u32(a3, v147, v97);
								v152 = bsl_r(v147, splat(6u32 as u32), v140);
								v153 = orr_r(v139, v147);
								(v156, v157) = (v153, v152);
								break 'b24;
							} else {
								(v156, v157) = (v139, v140);
								break 'b24;
							}
						}
						v158 = bic_r(v141, v156);
						v159 = any(&v158);
						if v159 {
							'b29: {
								v161 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v158, a0, a2, 28u32);
								v163 = cne_r(v161, splat(4294967295u32 as u32));
								v164 = and_r(v158, v163);
								v165 = any(&v164);
								if v165 {
									sta_u32(a3, v164, a2);
									v169 = bsl_r(v164, splat(7u32 as u32), v157);
									v170 = orr_r(v156, v164);
									(v173, v174) = (v170, v169);
									break 'b29;
								} else {
									(v173, v174) = (v156, v157);
									break 'b29;
								}
							}
							v175 = bic_r(v158, v173);
							v176 = any(&v175);
							if v176 {
								v178 = fla(cx.fp as u64 + 1792, 8);
								v179 = i498a1a5eff90e17d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v175, a0, v97, v178, a3);
								v181 = cne_r(v179, splat(4294967295u32 as u32));
								v182 = and_r(v175, v181);
								v183 = bsl_r(v182, v179, v174);
								v184 = orr_r(v173, v182);
								v185 = bic_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b36: {
										v189 = add64(a0, splat64(168u64 as u64));
										v190 = lda_u64(v189, v185);
										v191 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v192 = ld64n((cx.fp as u64 + 1792) as u64);
										iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v185, a1, 0u32, v190, v191, v192, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v194 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v185, a0, v97, 30u32);
										v196 = cne_r(v194, splat(4294967295u32 as u32));
										v197 = and_r(v185, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i8eb00c3bc3aed650(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v197, a0, a1, a2, splat((-1i64 as i32) as u32), v194, a3);
											v203 = cne_r(v201, splat(4294967295u32 as u32));
											v204 = and_r(v197, v203);
											v205 = bsl_r(v204, v201, v183);
											v206 = orr_r(v184, v204);
											(v209, v210) = (v206, v205);
											break 'b36;
										} else {
											(v209, v210) = (v184, v183);
											break 'b36;
										}
									}
									v211 = bic_r(v185, v209);
									v212 = any(&v211);
									if v212 {
										v214 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v211, a0, a2, 27u32);
										v216 = ceq_r(v214, splat(4294967295u32 as u32));
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(4294967295u32 as u32), v210);
										v219 = orr_r(v209, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											'b43: {
												v224 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, a0, v214);
												v227 = cne_r(and_r(v224, splat(65535u32 as u32)), splat(23u32 as u32));
												v228 = and_r(v220, v227);
												v229 = any(&v228);
												if v229 {
													sta_u32(a3, v228, v214);
													v233 = bsl_r(v228, splat(8u32 as u32), v218);
													v234 = orr_r(v219, v228);
													(v237, v238) = (v234, v233);
													break 'b43;
												} else {
													(v237, v238) = (v219, v218);
													break 'b43;
												}
											}
											v239 = bic_r(v220, v237);
											v240 = any(&v239);
											if v240 {
												v242 = lda_u64(v81, v239);
												v243 = lda_u64(v81, v239);
												v244 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v239, v242, v83, v243, v214);
												(v247, v248, v249, v250, v251, v252, v253, v254) = (v239, v244, v237, splat(v8 as u32), splat((0i64 as i32) as u32), v238, splat(v8 as u32), splat(v8 as u32));
												'l46: loop {
													'b51: {
														v255 = any(&v247);
														if v255 {
															v263 = cne_r(v248, splat(4294967295u32 as u32));
															v264 = and_r(v247, v263);
															v265 = any(&v264);
															if v265 {
																'b56: {
																	v268 = i463bfd845d9171a1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v264, a0, v248);
																	v270 = ceq_r(v268, R([vdupq_n_u32(0); 1]));
																	v271 = and_r(v264, v270);
																	v272 = bic_r(v264, v271);
																	v273 = bic_r(v272, v249);
																	v274 = any(&v273);
																	if v274 {
																		'b57: {
																			v277 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v273, a0, v248);
																			v279 = bsl_r(v273, and_r(v277, splat(65535u32 as u32)), v250);
																			v281 = ceq_r(v279, splat(25u32 as u32));
																			v282 = and_r(v273, v281);
																			v283 = bic_r(v273, v281);
																			v284 = any(&v282);
																			if v284 {
																				v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v282);
																				v298 = i19d9188c066032df(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v282, a0, a1, a2, v251, v297, v248, a3);
																				v300 = cne_r(v298, splat(4294967295u32 as u32));
																				v301 = and_r(v282, v300);
																				v302 = bsl_r(v301, v298, v252);
																				v303 = orr_r(v249, v301);
																				(v306, v307) = (v302, v303);
																				break 'b57;
																			} else {
																				(v306, v307) = (v252, v249);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v308 = any(&v283);
																			if v308 {
																				'b67: {
																					v311 = ceq_r(v279, splat(26u32 as u32));
																					v312 = and_r(v283, v311);
																					v313 = bic_r(v283, v311);
																					v314 = any(&v312);
																					if v314 {
																						'b68: {
																							v326 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v312, a0, v248, 33u32);
																							v328 = ceq_r(v326, splat(4294967295u32 as u32));
																							v329 = and_r(v312, v328);
																							v330 = any(&v329);
																							if v330 {
																								sta_u32(a3, v329, v248);
																								v339 = bsl_r(v329, splat(9u32 as u32), v306);
																								v340 = orr_r(v307, v329);
																								(v343, v344) = (v340, v339);
																								break 'b68;
																							} else {
																								(v343, v344) = (v307, v306);
																								break 'b68;
																							}
																						}
																						v345 = bic_r(v312, v271);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							'b80: {
																								v349 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v346, a0, v326);
																								v351 = bsl_r(v346, and_r(v349, splat(65535u32 as u32)), v253);
																								v353 = cne_r(v351, splat(25u32 as u32));
																								v354 = and_r(v346, v353);
																								v355 = any(&v354);
																								if v355 {
																									sta_u32(a3, v354, v326);
																									v359 = bsl_r(v354, splat(10u32 as u32), v344);
																									v360 = orr_r(v343, v354);
																									(v363, v364) = (v360, v359);
																									break 'b80;
																								} else {
																									(v363, v364) = (v343, v344);
																									break 'b80;
																								}
																							}
																							v365 = bic_r(v346, v271);
																							v366 = bic_r(v365, v363);
																							v367 = any(&v366);
																							if v367 {
																								v370 = lda_u64(add64(a0, splat64(184u64 as u64)), v366);
																								v371 = i19d9188c066032df(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v366, a0, a1, a2, v251, v370, v326, a3);
																								v373 = cne_r(v371, splat(4294967295u32 as u32));
																								v374 = and_r(v366, v373);
																								v375 = bsl_r(v374, v371, v364);
																								v376 = orr_r(v363, v374);
																								(v333, v334, v335) = (v375, v376, v351);
																								break 'b67;
																							} else {
																								(v333, v334, v335) = (v364, v363, v351);
																								break 'b67;
																							}
																						} else {
																							(v333, v334, v335) = (v344, v343, v253);
																							break 'b67;
																						}
																					} else {
																						(v333, v334, v335) = (v306, v307, v253);
																						break 'b67;
																					}
																				}
																				v336 = any(&v313);
																				if v336 {
																					'b79: {
																						v380 = ceq_r(v279, splat(27u32 as u32));
																						v381 = and_r(v313, v380);
																						v382 = bic_r(v313, v380);
																						v383 = any(&v381);
																						if v383 {
																							'b81: {
																								v386 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v381, a0, v248, 35u32);
																								v388 = ceq_r(v386, splat(4294967295u32 as u32));
																								v389 = and_r(v381, v388);
																								v390 = any(&v389);
																								if v390 {
																									sta_u32(a3, v389, v248);
																									v399 = bsl_r(v389, splat(11u32 as u32), v333);
																									v400 = orr_r(v334, v389);
																									(v403, v404) = (v400, v399);
																									break 'b81;
																								} else {
																									(v403, v404) = (v334, v333);
																									break 'b81;
																								}
																							}
																							v405 = bic_r(v381, v271);
																							v406 = bic_r(v405, v403);
																							v407 = any(&v406);
																							if v407 {
																								v409 = lda_u64(v189, v406);
																								v410 = sx64(v251);
																								v411 = ((-1i64 as i32) as i64);
																								v413 = lda_u64(add64(a0, splat64(192u64 as u64)), v406);
																								v414 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v406, a0, v386);
																								iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v406, a1, 1u32, v409, v191, v410, v411, v413, v414);
																								(v418, v419, v420, v421, v422) = (v406, splat(0u32 as u32), v254, v404, v403);
																								'l88: loop {
																									v423 = any(&v418);
																									if v423 {
																										v426 = clt_r(v419, splat(2u32 as u32));
																										v427 = and_r(v418, v426);
																										v428 = any(&v427);
																										if v428 {
																											'b95: {
																												v432 = ceq_r(v419, splat(0u32 as u32));
																												v433 = and_r(v427, v432);
																												v434 = bic_r(v427, v432);
																												v436 = bsl_r(v434, splat(36u32 as u32), bsl_r(v433, splat(34u32 as u32), v420));
																												v437 = (words1(v436)[first(&v427)] as u32);
																												v438 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, v248, v437);
																												v440 = ceq_r(v438, splat(4294967295u32 as u32));
																												v441 = and_r(v427, v440);
																												v442 = any(&v441);
																												if v442 {
																													sta_u32(a3, v441, v248);
																													v446 = bsl_r(v441, splat(12u32 as u32), v421);
																													v447 = orr_r(v422, v441);
																													(v450, v451) = (v447, v446);
																													break 'b95;
																												} else {
																													(v450, v451) = (v422, v421);
																													break 'b95;
																												}
																											}
																											'b98: {
																												v452 = bic_r(v427, v450);
																												v453 = any(&v452);
																												if v453 {
																													v455 = lda_u64(v189, v452);
																													v456 = cat_w(v419, R([vdupq_n_u32(0); 1]));
																													iaa303c286ffb584d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v452, a1, 2u32, v455, v191, v410, v411, v456, cat_w(v438, R([vdupq_n_u32(0); 1])));
																													v459 = i11d1d6da440e70f3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v452, a0, a1, v438, a3);
																													v461 = cne_r(v459, splat(4294967295u32 as u32));
																													v462 = and_r(v452, v461);
																													v463 = bsl_r(v462, v459, v451);
																													v464 = orr_r(v450, v462);
																													(v467, v468) = (v464, v463);
																													break 'b98;
																												} else {
																													(v467, v468) = (v450, v451);
																													break 'b98;
																												}
																											}
																											v469 = bic_r(v427, v467);
																											v470 = any(&v469);
																											if v470 {
																												v473 = bsl_r(v469, add_r(v419, splat(1u32 as u32)), v419);
																												(v418, v419, v420, v421, v422) = (v469, v473, v436, v468, v467);
																												continue 'l88;
																											} else {
																												(v393, v394, v395) = (v468, v467, v436);
																												break 'b79;
																											}
																										} else {
																											(v393, v394, v395) = (v421, v422, v420);
																											break 'b79;
																										}
																									} else {
																										(v393, v394, v395) = (v421, v422, v420);
																										break 'b79;
																									}
																								}
																							} else {
																								(v393, v394, v395) = (v404, v403, v254);
																								break 'b79;
																							}
																						} else {
																							(v393, v394, v395) = (v333, v334, v254);
																							break 'b79;
																						}
																					}
																					v396 = any(&v382);
																					if v396 {
																						sta_u32(a3, v382, v248);
																						v477 = bsl_r(v382, splat(13u32 as u32), v393);
																						v478 = orr_r(v394, v382);
																						(v317, v318, v319, v320) = (v478, v477, v335, v395);
																						break 'b64;
																					} else {
																						(v317, v318, v319, v320) = (v394, v393, v335, v395);
																						break 'b64;
																					}
																				} else {
																					(v317, v318, v319, v320) = (v334, v333, v335, v254);
																					break 'b64;
																				}
																			} else {
																				(v317, v318, v319, v320) = (v307, v306, v253, v254);
																				break 'b64;
																			}
																		}
																		v321 = bic_r(v273, v271);
																		v322 = bic_r(v321, v317);
																		v324 = bsl_r(v322, add_r(v251, splat((1i64 as i32) as u32)), v251);
																		(v287, v288, v289, v290, v291, v292) = (v317, v279, v324, v318, v319, v320);
																		break 'b56;
																	} else {
																		(v287, v288, v289, v290, v291, v292) = (v249, v250, v251, v252, v253, v254);
																		break 'b56;
																	}
																}
																v293 = bic_r(v264, v287);
																v294 = any(&v293);
																if v294 {
																	v481 = i2514b4a18cf984fc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v214, v248);
																	v482 = bsl_r(v293, v481, v248);
																	(v247, v248, v249, v250, v251, v252, v253, v254) = (v293, v482, v287, v288, v289, v290, v291, v292);
																	continue 'l46;
																} else {
																	(v257, v258) = (v287, v290);
																	break 'b51;
																}
															} else {
																(v257, v258) = (v249, v252);
																break 'b51;
															}
														} else {
															(v257, v258) = (v249, v252);
															break 'b51;
														}
													}
													v259 = bic_r(v239, v257);
													v260 = bsl_r(v259, splat(4294967295u32 as u32), v258);
													v71 = v260;
													break 'b5;
												}
											} else {
												v71 = v238;
												break 'b5;
											}
										} else {
											v71 = v218;
											break 'b5;
										}
									} else {
										v71 = v210;
										break 'b5;
									}
								} else {
									v71 = v183;
									break 'b5;
								}
							} else {
								v71 = v174;
								break 'b5;
							}
						} else {
							v71 = v157;
							break 'b5;
						}
					} else {
						v71 = v140;
						break 'b5;
					}
				}
			} else {
				v71 = splat(v77 as u32);
				break 'b5;
			}
		} else {
			v69 = ifbfe8eb2b0e96ba6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v71 = v69;
			break 'b5;
		}
	}
	return v71;
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7475292a0b72b96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic788f6cd1fb316b9(cx: Cx) {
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
	i100125e166929c20(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `row_blob`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a9aab1f281492e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u64) -> R<1> {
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
			v18 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a2 as u64), a3, splat(a4.wrapping_add(v12) as u32));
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
		v22 = i9b056c85b13956bc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a0 as u64), splat(a1 as u32), v13, splat64(a5 as u64));
		return v22;
	}
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b7e489d65a4ba7(cx: Cx) {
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
	i1854f91567e69c3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7fea46aeeb86409(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i6bae8d760afdef2c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8025b78973a4164(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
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
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 1]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = i3f3137b08e7aeadc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i6108f825a12c40bb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

