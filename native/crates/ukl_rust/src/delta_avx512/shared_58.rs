//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc0d880ad30aafa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v60: bool;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v158: bool;
	let mut v164: u32;
	let mut v165: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v192: u32;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v211: u32;
	let mut v213: u32;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v262: u32;
	let mut v264: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v291: R<1>;
	let mut v295: R<1>;
	let mut v293: R<1>;
	let mut v270: R<1>;
	let mut v272: u32;
	let mut v274: R<1>;
	let mut v276: u32;
	let mut v279: u64;
	let mut v280: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v304: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v296: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v349: u64;
	let mut v346: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v347: bool;
	let mut v360: R<1>;
	let mut v362: u32;
	v18 = k;
	v48 = 0u32;
	v50 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(24064), v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (fp as u64).wrapping_add(40960);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = ibe6d247a837ab50d(cx, fp.wrapping_add(24064), v18, a5, a3, a27);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v83 = iac6657bd4d719089(cx, fp.wrapping_add(24064), v18, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v83).wrapping_mul(16u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v18, v120);
			v122 = bic_r(v18, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b19: {
						'b14: {
							v134 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v136 == 4u32)) {
								break 'b14;
							} else {
								if ((v136 == 3u32)) {
									break 'b14;
								} else {
									(v156, v157) = (v129, v128);
									break 'b19;
								}
							}
						}
						v141 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v129, v73, v141);
						v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v148 = i26bf367cc1e72c2e(cx, fp.wrapping_add(24064), v129, v98, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v144)) as u64)));
						if ((!v148)) {
							v160 = orr_r(v128, v129);
							(v156, v157) = (v50, v160);
							break 'b19;
						} else {
							if v130 {
								v164 = (((v87.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v165 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v129, v73, v164);
								(((v165.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v136 == 3u32)) {
									return ;
								} else {
									(v156, v157) = (v129, v128);
									break 'b19;
								}
							} else {
								(v156, v157) = (v129, v128);
								break 'b19;
							}
						}
					}
					v158 = any(&v156);
					if v158 {
						v174 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v175 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v156, v73, v174);
						v177 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v178 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v156, v73, v177);
						v179 = v178.wrapping_add(352u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						if ((v180 == 0u32)) {
							return ;
						} else {
							v185 = v178.wrapping_add(356u64);
							v186 = (((v185 as u64)) as *const u32).read_unaligned();
							if ((v186 != 0u32)) {
								return ;
							} else {
								if v158 {
									v192 = (((v178.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									if ((v192 != 0u32)) {
										(((v185 as u64)) as *mut u32).write_unaligned(1u32);
										return ;
									} else {
										if v158 {
											'b39: {
												if v158 {
													(v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v156, 0u32, splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l38: loop {
														'b46: {
															v211 = v134.wrapping_mul(8u32).wrapping_add(v202);
															v213 = (((base_on(&v201, (v175.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v219 = (((base_on(&v201, (v175.wrapping_add(((v213.wrapping_add(128u32.wrapping_mul(v211)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v221 = bsl_r(v201, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }), v203);
															v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
															v224 = and_r(v201, v223);
															v225 = bic_r(v201, v224);
															v226 = bic_r(v225, v157);
															v227 = any(&v226);
															if v227 {
																'b51: {
																	v240 = (((v87.wrapping_add((((2u32.wrapping_add(v202) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v241 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v226, v73, v240);
																	v243 = (((v241.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																	v245 = bsl_r(v226, splat(if ((v243 == 810440018u32)) { u32::MAX } else { 0 }), v204);
																	v246 = v245;
																	v247 = and_r(v226, v246);
																	v248 = bic_r(v226, v246);
																	v249 = any(&v247);
																	if v249 {
																		'b56: {
																			v262 = (((v241.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v264 = (((v241.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v262 < v264)) {
																				v291 = bsl_r(v247, splat(v262 as u32), v205);
																				v295 = v291;
																				break 'b56;
																			} else {
																				v293 = bsl_r(v247, splat(v264 as u32), v205);
																				v295 = v293;
																				break 'b56;
																			}
																		}
																		v296 = bsl_r(v247, v295, v206);
																		(v268, v269) = (v296, v295);
																		break 'b51;
																	} else {
																		(v268, v269) = (v206, v205);
																		break 'b51;
																	}
																}
																v270 = bsl_r(v248, splat(0u32 as u32), v268);
																v272 = (((base_on(&v247, (v241.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
																v274 = bsl_r(v248, splat(0u32 as u32), bsl_r(v247, splat(v272 as u32), v207));
																v276 = 384u32.wrapping_add(8u32.wrapping_mul(v202));
																v279 = v178.wrapping_add(((v276.wrapping_add(4u32) as u64)));
																v280 = (((v279 as u64)) as *const u32).read_unaligned();
																v282 = cgt_r(v274, splat(0u32 as u32));
																v283 = and_r(v226, v282);
																v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v208);
																v286 = cgt_r(v270, splat(v280 as u32));
																v287 = and_r(v226, v286);
																v288 = bsl_r(v287, splat(if true { u32::MAX } else { 0 }), v209);
																if ((v136 == 2u32)) {
																	(((v178.wrapping_add(((v276 as u64))) as u64)) as *mut u32).write_unaligned(v280);
																	(((v279 as u64)) as *mut u32).write_unaligned((words1(v270)[last(&v226)] as u32));
																	(v252, v253, v254, v255, v256, v257) = (v245, v269, v270, v274, v284, v288);
																	break 'b46;
																} else {
																	(v252, v253, v254, v255, v256, v257) = (v245, v269, v270, v274, v284, v288);
																	break 'b46;
																}
															} else {
																(v252, v253, v254, v255, v256, v257) = (v204, v205, v206, v207, v208, v209);
																break 'b46;
															}
														}
														v258 = bic_r(v201, v157);
														v259 = any(&v258);
														if v259 {
															v304 = v202.wrapping_add(1u32);
															if v259 {
																if ((v304 < 8u32)) {
																	(v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v258, v304, v221, v252, v253, v254, v255, v256, v257);
																	continue 'l38;
																} else {
																	(v229, v230) = (v256, v257);
																	break 'b39;
																}
															} else {
																(v229, v230) = (v256, v257);
																break 'b39;
															}
														} else {
															(v229, v230) = (v256, v257);
															break 'b39;
														}
													}
												} else {
													(v229, v230) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b39;
												}
											}
											v231 = bic_r(v156, v157);
											v232 = any(&v231);
											if v232 {
												if ((v136 == 2u32)) {
													return ;
												} else {
													if v232 {
														'b65: {
															v317 = v229;
															v318 = and_r(v231, v317);
															v319 = any(&v318);
															if v319 {
																(((v185 as u64)) as *mut u32).write_unaligned(2u32);
																v323 = orr_r(v157, v318);
																v326 = v323;
																break 'b65;
															} else {
																v326 = v157;
																break 'b65;
															}
														}
														v327 = bic_r(v231, v326);
														v328 = any(&v327);
														if v328 {
															'b74: {
																v330 = v178.wrapping_add(364u64);
																v331 = (((v330 as u64)) as *const u32).read_unaligned();
																if ((v331 == 1u32)) {
																	v335 = v178.wrapping_add(372u64);
																	v336 = (((v335 as u64)) as *const u32).read_unaligned();
																	(((v335 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v336 != 0u32)) {
																		v349 = v178.wrapping_add(368u64);
																		(((v349 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v336));
																		v346 = v327;
																		break 'b74;
																	} else {
																		(((v330 as u64)) as *mut u32).write_unaligned(2u32);
																		v346 = v327;
																		break 'b74;
																	}
																} else {
																	'b75: {
																		(((v330 as u64)) as *mut u32).write_unaligned(0u32);
																		v342 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
																		v343 = and_r(v327, v342);
																		v344 = any(&v343);
																		if v344 {
																			(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																			v356 = orr_r(v326, v343);
																			v359 = v356;
																			break 'b75;
																		} else {
																			v359 = v326;
																			break 'b75;
																		}
																	}
																	v360 = bic_r(v327, v359);
																	v346 = v360;
																	break 'b74;
																}
															}
															v347 = any(&v346);
															if v347 {
																v362 = (((v179 as u64)) as *const u32).read_unaligned();
																(((v179 as u64)) as *mut u32).write_unaligned(v362.wrapping_add(1u32));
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
		}
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffca8d49e85449d8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(7936), 352);
			v19 = fla((fp as u64).wrapping_add(19200), 352);
			i6b4740961ec64ecd(cx, fp.wrapping_add(31232), v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((fp as u64).wrapping_add(60928), 352);
			cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i85411455be2e16af(cx, fp.wrapping_add(31232), v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((fp as u64).wrapping_add(37632), 80);
							i13449615d9048c8f(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), v41);
							v44 = fla((fp as u64).wrapping_add(49664), 80);
							cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, splat64(a3 as u64));
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), splat(v14 as u32), v29);
								i13449615d9048c8f(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), v54);
								cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, splat64(a4 as u64)), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i85411455be2e16af(cx, fp.wrapping_add(31232), v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffe804554919a6ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(200u64);
				v44 = (fp as u64).wrapping_add(9728);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (fp as u64).wrapping_add(9760);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(9764);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i753f2b4988a3368c(cx, fp.wrapping_add(9728), v40, v17, a2, a3, a4);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffe82cead25286f4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib582be49547bf9c8(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i392b203d27d2c689(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i12746b5246067b80(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

