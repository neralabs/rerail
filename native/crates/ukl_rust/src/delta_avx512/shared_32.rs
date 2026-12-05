//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89b7e6168bd688d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v207: u32;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v218: u32;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v203: R<1>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u32;
	let mut v224: u32;
	let mut v229: u64;
	let mut v230: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v242: u64;
	let mut v243: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v368: u64;
	let mut v369: R<2>;
	let mut v370: u64;
	let mut v373: u64;
	let mut v374: R<2>;
	let mut v375: u64;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v338: bool;
	let mut v357: R<1>;
	let mut v340: u32;
	let mut v341: R<1>;
	let mut v346: R<1>;
	let mut v348: R<2>;
	let mut v353: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148, v149, v150) = (v126, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v151 = any(&v144);
						if v151 {
							v158 = clt_r(v145, splat(v137 as u32));
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								'b23: {
									v164 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = bsl_r(v159, splat(v164 as u32), v146);
									v170 = bsl_r(v159, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v165, v145), splat(3u32 as u32)))), v147);
									v173 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v159, v170), 1);
									v176 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
									v177 = and_r(v159, v176);
									v178 = bic_r(v159, v177);
									v179 = bic_r(v178, v125);
									v180 = any(&v179);
									if v180 {
										v183 = idd004fd239ef7469(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v179, splat64(v132 as u64), splat64(v135 as u64), v145, v141);
										v184 = v183;
										v185 = and_r(v179, v184);
										v186 = bic_r(v179, v184);
										v187 = and_r(v173, splat(268435455u32 as u32));
										v189 = bsl_r(v185, add_r(v148, v187), v148);
										v191 = bsl_r(v186, add_r(v149, v187), v149);
										v193 = bsl_r(v186, add_r(v150, splat(1u32 as u32)), v150);
										(v196, v197, v198) = (v189, v191, v193);
										break 'b23;
									} else {
										(v196, v197, v198) = (v148, v149, v150);
										break 'b23;
									}
								}
								v199 = bic_r(v159, v125);
								v200 = any(&v199);
								if v200 {
									v203 = bsl_r(v199, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149, v150) = (v199, v203, v165, v170, v196, v197, v198);
									continue 'l13;
								} else {
									(v153, v154, v155) = (v197, v196, v198);
									break 'b18;
								}
							} else {
								(v153, v154, v155) = (v149, v148, v150);
								break 'b18;
							}
						} else {
							(v153, v154, v155) = (v149, v148, v150);
							break 'b18;
						}
					}
					if v127 {
						'b28: {
							v207 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v207 != 0u32)) {
								v218 = 0u32;
								break 'b28;
							} else {
								v213 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v213);
								v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v218 = v216;
								break 'b28;
							}
						}
						v219 = v77.wrapping_add(28u64);
						v220 = (((v219 as u64)) as *const u32).read_unaligned();
						v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v220);
						v223 = (((v221.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v224 = 4u32.wrapping_mul(v140);
						v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v224 as u32), add_r(splat(v218 as u32), v153))), R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
						v230 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v229);
						v232 = splat(if ((!v230)) { u32::MAX } else { 0 });
						v233 = and_r(v126, v232);
						v234 = orr_r(v125, v233);
						v235 = bic_r(v126, v234);
						v236 = any(&v235);
						if v236 {
							v242 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v224 as u32), add_r(splat(v223 as u32), v154))), R([vdupq_n_u32(0); 1])))[first(&v235) & 15] as u64);
							v243 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v235, v88, 7u32, v242);
							v245 = splat(if ((!v243)) { u32::MAX } else { 0 });
							v246 = and_r(v235, v245);
							v247 = orr_r(v234, v246);
							v248 = bic_r(v235, v247);
							v249 = any(&v248);
							if v249 {
								v253 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v63, v253);
								v255 = (((v219 as u64)) as *const u32).read_unaligned();
								v256 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v63, v255);
								v258 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v63, v258);
								(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v248, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v223 as u32), splat(v43 as u32), splat(v43 as u32), splat(v218 as u32));
								'l33: loop {
									'b38: {
										v272 = any(&v262);
										if v272 {
											v278 = clt_r(v263, splat(v137 as u32));
											v279 = and_r(v262, v278);
											v280 = any(&v279);
											if v280 {
												'b45: {
													v283 = v135.wrapping_add(324u64);
													v284 = (((v283 as u64)) as *const u32).read_unaligned();
													v285 = bsl_r(v279, splat(v284 as u32), v264);
													v290 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v285, v263), splat(3u32 as u32)))), v265);
													v293 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v279, v290), 1);
													v296 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v293.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
													v297 = and_r(v279, v296);
													v298 = bic_r(v279, v297);
													v299 = bic_r(v298, v247);
													v300 = any(&v299);
													if v300 {
														'b46: {
															v303 = idd004fd239ef7469(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v299, splat64(v132 as u64), splat64(v135 as u64), v263, v141);
															v304 = v303;
															v305 = and_r(v299, v304);
															v306 = bic_r(v299, v304);
															v307 = any(&v305);
															if v307 {
																v319 = (((v283 as u64)) as *const u32).read_unaligned();
																v320 = bsl_r(v305, splat(v319 as u32), v266);
																v325 = bsl_r(v305, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v320, v263), splat(3u32 as u32)))), v267);
																v327 = add64(splat64(v135 as u64), cat_w(v325, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v325); stj_u32(v305, orr_r(splat(268435456u32 as u32), v268), |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v332 = bsl_r(v305, add_r(v268, and_r(v293, splat(268435455u32 as u32))), v268);
																(v335, v336, v337) = (v320, v325, v332);
																break 'b46;
															} else {
																(v335, v336, v337) = (v266, v267, v268);
																break 'b46;
															}
														}
														v338 = any(&v306);
														if v338 {
															v340 = (((v283 as u64)) as *const u32).read_unaligned();
															v341 = bsl_r(v306, splat(v340 as u32), v269);
															v346 = bsl_r(v306, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v341, v263), splat(3u32 as u32)))), v270);
															v348 = add64(splat64(v135 as u64), cat_w(v346, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v346); stj_u32(v306, orr_r(splat(268435456u32 as u32), v271), |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v353 = bsl_r(v306, add_r(v271, and_r(v293, splat(268435455u32 as u32))), v271);
															(v310, v311, v312, v313, v314, v315) = (v335, v336, v337, v341, v346, v353);
															break 'b45;
														} else {
															(v310, v311, v312, v313, v314, v315) = (v335, v336, v337, v269, v270, v271);
															break 'b45;
														}
													} else {
														(v310, v311, v312, v313, v314, v315) = (v266, v267, v268, v269, v270, v271);
														break 'b45;
													}
												}
												v316 = bic_r(v279, v247);
												v317 = any(&v316);
												if v317 {
													v357 = bsl_r(v316, add_r(v263, splat(1u32 as u32)), v263);
													(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v316, v357, v285, v290, v310, v311, v312, v313, v314, v315);
													continue 'l33;
												} else {
													(v274, v275) = (v315, v312);
													break 'b38;
												}
											} else {
												(v274, v275) = (v271, v268);
												break 'b38;
											}
										} else {
											(v274, v275) = (v271, v268);
											break 'b38;
										}
									}
									if v249 {
										(((v254.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v274)[last(&v248)] as u32));
										(((v254.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
										(((v256.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v275)[last(&v248)] as u32));
										(((v256.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
										v368 = v259.wrapping_add(336u64);
										v369 = cat_w(v155, R([vdupq_n_u32(0); 1]));
										v370 = (((v368 as u64)) as *const u64).read_unaligned();
										(((v368 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v370 as u64), v369))[last(&v248)] as u64));
										v373 = v259.wrapping_add(328u64);
										v374 = cat_w(v153, R([vdupq_n_u32(0); 1]));
										v375 = (((v373 as u64)) as *const u64).read_unaligned();
										(((v373 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v375 as u64), v374))[last(&v248)] as u64));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a2ad692ef5ac081(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i5f7573fa10d53ad1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i8f5937760f64d02c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i25baaf68e3c33a80(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a47e84ddc0105dd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i807796a8657b18d5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a6ac52f621631a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			idf42c7c789694004(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			if4836547989d1d1f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i651a88b0bcede0d0(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a8cb64f4301a7da(cx: Cx) {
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
	i67bf3f5edbb79e76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ac5eb1baa3ad7bc(cx: Cx) {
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
	ia785837f98e3b712(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ae4293c3e994615(cx: Cx) {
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
	ibd2af5c8166b91c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b695bead5d2a914(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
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
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(16u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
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
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8be282090c499752(cx: Cx) {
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
	i78e1071d32ec5ac1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c291037aac9f3db(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = (l64(a0)[first(&v0) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla((cx.fp as u64).wrapping_add(9728), 48);
					cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla((cx.fp as u64).wrapping_add(9760), 48);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla((cx.fp as u64).wrapping_add(9764), 48);
					v63 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = icf4b386c694f1739(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = ifbc742b084b836ab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c446570876f54dd(cx: Cx) {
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
	i5e49993096d32bc3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c49fb08b3a185cb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v192: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v176: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: u64;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v327: R<2>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: u64;
	let mut v340: R<1>;
	let mut v188: R<1>;
	let mut v280: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v313: R<1>;
	let mut v318: R<1>;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = ia536c1f5f0036439(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ia21a83d9c86aa1e1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v126, v127, v128, v129, v130) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v131 = any(&v126);
						if v131 {
							v134 = clt_r(v127, splat(v118 as u32));
							v135 = and_r(v126, v134);
							v136 = any(&v135);
							if v136 {
								'b28: {
									v140 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v127));
									v143 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v140), 1);
									v145 = eq64(v143, splat64(0u64 as u64));
									v146 = and_r(v135, v145);
									v147 = bic_r(v135, v146);
									v148 = any(&v147);
									if v148 {
										v151 = v143;
										v152 = add64(splat64(a0 as u64), v151);
										v153 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, splat64(a0 as u64), a1, v127);
										v161 = bsl_r(v147, and_r((lo::<1, 2>(shr64(mul64(v153, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v128);
										v164 = add64(v152, mul64(cat_w(v161, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v166 = { let a = l64(v164); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v147); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v167 = bsl_r(v147, v166, v129);
										v168 = v151;
										v176 = bsl_w(v147, mul64(shr64(add64(add64(v168, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v130);
										sta_u32(add64(splat64(a0 as u64), add64(v176, v108)), v147, v167);
										(v183, v184, v185) = (v161, v167, v176);
										break 'b28;
									} else {
										(v183, v184, v185) = (v128, v129, v130);
										break 'b28;
									}
								}
								if v136 {
									v188 = bsl_r(v135, add_r(v127, splat(1u32 as u32)), v127);
									(v126, v127, v128, v129, v130) = (v135, v188, v183, v184, v185);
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
			'b21: {
				v122 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v123 = and_r(v18, v122);
				v124 = any(&v123);
				if v124 {
					v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v228, v229, v230, v231, v232, v233, v234, v235) = (v123, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
					'l20: loop {
						v236 = any(&v228);
						if v236 {
							v239 = clt_r(v229, splat(v192 as u32));
							v240 = and_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								'b36: {
									v244 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, splat64(a0 as u64), a1, v229);
									v245 = v244;
									v246 = add_r(splat(376u32 as u32), v229);
									v249 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v240, v246), 1);
									v251 = ceq_r(v249, splat(1u32 as u32));
									v252 = v245;
									v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
									v255 = v251;
									v256 = and_r(v240, v255);
									v257 = bic_r(v240, v255);
									v259 = bsl_r(v256, (lo::<1, 2>(v254)), v230);
									v263 = bsl_r(v257, eor_r(((lo::<1, 2>(v252))), splat(2147483648u32 as u32)), v259);
									v267 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, (lo::<1, 2>(shr64(v254, (32u64 as u32) % 64))), v231));
									v268 = a0.wrapping_add(776u64);
									v269 = mul_r(splat(16u32 as u32), v229);
									v271 = add64(splat64(v268 as u64), cat_w(v269, R([vdupq_n_u32(0); 1])));
									v272 = { let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v273 = bsl_r(v240, v272, v232);
									v275 = clt_r(v263, v273);
									v276 = and_r(v240, v275);
									v277 = any(&v276);
									if v277 {
										{ let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = words1(v263); let ys = [0; 16]; let b = bits(&v276); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								'b39: {
									v283 = add64(v271, splat64(4u64 as u64));
									v284 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v285 = bsl_r(v240, v284, v233);
									v287 = cgt_r(v263, v285);
									v288 = and_r(v240, v287);
									v289 = any(&v288);
									if v289 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = words1(v263); let ys = [0; 16]; let b = bits(&v288); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b39;
									} else {
										break 'b39;
									}
								}
								'b42: {
									v294 = add64(v271, splat64(8u64 as u64));
									v295 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v296 = bsl_r(v240, v295, v234);
									v298 = clt_r(v267, v296);
									v299 = and_r(v240, v298);
									v300 = any(&v299);
									if v300 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = words1(v267); let ys = [0; 16]; let b = bits(&v299); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b42;
									} else {
										break 'b42;
									}
								}
								'b45: {
									v305 = add64(v271, splat64(12u64 as u64));
									v306 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v307 = bsl_r(v240, v306, v235);
									v309 = cgt_r(v267, v307);
									v310 = and_r(v240, v309);
									v311 = any(&v310);
									if v311 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = words1(v267); let ys = [0; 16]; let b = bits(&v310); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b45;
									} else {
										break 'b45;
									}
								}
								if v241 {
									v318 = bsl_r(v240, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v318, v263, v267, v273, v285, v296, v307);
									continue 'l20;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
				} else {
					break 'b21;
				}
			}
			'b31: {
				v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v198 = a0.wrapping_add(((v196 as u64)));
				v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v206 = v203;
				v207 = ceq_r(v206, splat((0i64 as i32) as u32));
				v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
				v211 = bic_r(v18, v210);
				v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v213 = cne_r(v206, splat((0i64 as i32) as u32));
				v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
				v218 = bic_r(v18, v217);
				v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v224 = cne_r(v222, splat((0i64 as i32) as u32));
				v225 = and_r(v18, v224);
				v226 = any(&v225);
				if v226 {
					v321 = a0.wrapping_add(644u64);
					{ let a = [(v321 as u64); 16]; let xs = words1(v222); let ys = [0; 16]; let b = bits(&v225); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v327 = mul64(v40, sx64(a2));
			v328 = a0.wrapping_add(636u64);
			v329 = lo::<1, 2>(v327);
			v330 = { let a = [(v328 as u64); 16]; let xs = words1(v329); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v333 = clt_r(add_r(v330, v329), v330);
			v334 = bic_r(v18, v333);
			v335 = bsl_r(v334, splat(0u32 as u32), splat(1u32 as u32));
			v336 = a0.wrapping_add(640u64);
			{ let a = [(v336 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v327, (32u64 as u32) % 64))), v335)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		}
	}
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c65c000d64d22d1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v14: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla((cx.fp as u64).wrapping_add(7424), 80);
						v24 = fla((cx.fp as u64).wrapping_add(9984), 80);
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, a0, v9);
						v26 = fla((cx.fp as u64).wrapping_add(22016), 80);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v19, 80);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v19, 80);
						v29 = i9a292a1005aea4ec(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = ie0fd432986720e59(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ca83d814a587733(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33296), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v130 = i7c937c999f07b7c7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cad0203a40fc250(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v7 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v9 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v1, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v1, 208);
	v12 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v17 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v18 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v1, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v1, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = fla((cx.fp as u64).wrapping_add(20748), 64);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(20748)) as *const u8, iota(0), 64);
	return v26;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d06c08f4ea0c26c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v29: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v72: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v23);
					if v29 {
						v38 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v40 = clt_r(v24, v38);
						v41 = and_r(v23, v40);
						v42 = any(&v41);
						if v42 {
							v46 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v49 = lda_u32(add64(a0, cat_w(v46, R([vdupq_n_u32(0); 1]))), v41);
							v50 = bsl_r(v41, v49, v25);
							v51 = ceq_r(v50, splat(32u32 as u32));
							v52 = v51;
							v53 = and_r(v41, v52);
							v55 = bsl_r(v53, sub_r(v26, splat(1u32 as u32)), v26);
							v58 = bsl_r(v53, ceq_r(v26, splat(0u32 as u32)), v51);
							v59 = and_r(v41, v58);
							v63 = lda_u8(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v59);
							v65 = bsl_r(v59, v63, v27);
							v66 = orr_r(v28, v59);
							v67 = bic_r(v41, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27, v28) = (v67, v72, v50, v55, v65, v66);
								continue 'l3;
							} else {
								(v31, v32, v33) = (v66, v55, v65);
								break 'b9;
							}
						} else {
							(v31, v32, v33) = (v28, v26, v27);
							break 'b9;
						}
					} else {
						(v31, v32, v33) = (v28, v26, v27);
						break 'b9;
					}
				}
				v34 = bic_r(v1, v31);
				v35 = bsl_r(v34, v32, v33);
				v21 = v35;
				break 'b4;
			}
		} else {
			v19 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d37d9a6afe84918(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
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
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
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
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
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
				id06f5cd2c346a518(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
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

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dc8fd0c988b76a7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v69: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v80: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v145: bool;
	let mut v132: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v210: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v234: bool;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v224: R<1>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	'b3: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v38.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v46 == 0u32)) {
			v69 = splat(a6 as u32);
			break 'b3;
		} else {
			v50 = a0.wrapping_add(208u64);
			v51 = (cx.fp as u64).wrapping_add(18944);
			core::ptr::copy((v50 as u64) as *const u8, (v51 as u64) as *mut u8, 48);
			v53 = (((v51 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(18968);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(v55 as u32), a2);
			v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v4, v56), 4);
			v61 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v60);
			v62 = i974d3c2388322481(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v42, a1);
			v64 = 328u32.wrapping_add(4u32.wrapping_mul(v46));
			v67 = (((v40.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
			(v71, v72, v73, v74, v75, v76, v77) = (v4, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l4: loop {
				'b9: {
					v78 = any(&v71);
					if v78 {
						v87 = clt_r(v72, splat(v67 as u32));
						v90 = and_r(v87, ceq_r(v73, splat(4294967295u32 as u32)));
						v91 = and_r(v71, v90);
						v92 = any(&v91);
						if v92 {
							'b14: {
								v95 = bsl_r(v91, splat(v64 as u32), v74);
								v96 = add_r(v95, splat(4u32 as u32));
								v97 = mul_r(splat(5u32 as u32), v72);
								v100 = add_r(v96, mul_r(splat(4u32 as u32), add_r(v97, splat(0u32 as u32))));
								v103 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v91, v100), 1);
								v104 = bsl_r(v91, v103, v75);
								v105 = ceq_r(v104, a2);
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = bsl_r(v107, splat(v64 as u32), v76);
									v112 = add_r(v111, splat(4u32 as u32));
									v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v97, splat(1u32 as u32))));
									v118 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v107, v115), 1);
									v119 = bsl_r(v107, v118, v77);
									v121 = bsl_r(v107, ceq_r(v119, v62), v105);
									(v124, v125, v126) = (v121, v111, v119);
									break 'b14;
								} else {
									(v124, v125, v126) = (v105, v76, v77);
									break 'b14;
								}
							}
							v127 = v124;
							v128 = and_r(v91, v127);
							v129 = bsl_r(v128, v72, v73);
							if v92 {
								v132 = bsl_r(v91, add_r(v72, splat(1u32 as u32)), v72);
								(v71, v72, v73, v74, v75, v76, v77) = (v91, v132, v129, v95, v104, v125, v126);
								continue 'l4;
							} else {
								v80 = v129;
								break 'b9;
							}
						} else {
							v80 = v73;
							break 'b9;
						}
					} else {
						v80 = v73;
						break 'b9;
					}
				}
				v82 = ceq_r(v80, splat(4294967295u32 as u32));
				v83 = and_r(v4, v82);
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v137 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v140, v141, v142, v143, v144) = (v84, splat(0u32 as u32), splat(v13 as u32), v137, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v145 = any(&v140);
							if v145 {
								v181 = add_r(a1, splat(8u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v140, v181), 1);
								v185 = bsl_r(v140, v184, v142);
								v187 = clt_r(v141, v185);
								v188 = and_r(v140, v187);
								v189 = any(&v188);
								if v189 {
									'b26: {
										v195 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v196 = and_r(v188, v195);
										v197 = any(&v196);
										if v197 {
											v204 = bsl_r(v196, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), v144);
											v205 = i2ad0365e76329f0a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v196, a0, v204);
											v206 = v205;
											v210 = bsl_r(v196, mul_r(eor_r(v143, (lo::<1, 2>(v206))), splat(2246822519u32 as u32)), v143);
											v215 = bsl_r(v196, mul_r(eor_r(v210, (lo::<1, 2>(shr64(v206, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v143);
											(v218, v219) = (v215, v204);
											break 'b26;
										} else {
											(v218, v219) = (v143, v144);
											break 'b26;
										}
									}
									v220 = bic_r(v188, v83);
									v221 = any(&v220);
									if v221 {
										v224 = bsl_r(v220, add_r(v141, splat(1u32 as u32)), v141);
										(v140, v141, v142, v143, v144) = (v220, v224, v185, v218, v219);
										continue 'l15;
									} else {
										v147 = v218;
										break 'b22;
									}
								} else {
									v147 = v143;
									break 'b22;
								}
							} else {
								v147 = v143;
								break 'b22;
							}
						}
						v149 = eor_r(v147, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v151 = lda_u32(add64(v61, splat64(344u64 as u64)), v84);
						v152 = sub_r(v151, splat(1u32 as u32));
						v153 = v64.wrapping_add(4u32);
						v154 = mul_r(splat(5u32 as u32), v80);
						v157 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(4u32 as u32))));
						v160 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v157), 1);
						v163 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(3u32 as u32))));
						v166 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v163), 1);
						v169 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(2u32 as u32))));
						v172 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v169), 1);
						v176 = add_r(v166, mul_r(splat(4u32 as u32), and_r(v149, sub_r(v172, splat(1u32 as u32)))));
						v179 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v176), 1);
						(v227, v228, v229, v230, v231, v232, v233) = (v84, v179, splat(v35 as u32), v83, splat(if v36 { u32::MAX } else { 0 }), splat(a6 as u32), splat(a6 as u32));
						'l25: loop {
							'b33: {
								v234 = any(&v227);
								if v234 {
									v243 = cne_r(v228, splat(0u32 as u32));
									v244 = and_r(v227, v243);
									v245 = any(&v244);
									if v245 {
										'b38: {
											v248 = sub_r(v228, splat(1u32 as u32));
											v250 = lda_u64(add64(v61, splat64(600u64 as u64)), v244);
											v251 = mul_r(splat(4u32 as u32), v248);
											v256 = lda_u32(add64(v61, add64(v250, cat_w(v251, R([vdupq_n_u32(0); 1])))), v244);
											v257 = bsl_r(v244, v256, v229);
											v259 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v257.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v260 = and_r(v244, v259);
											v261 = bic_r(v244, v260);
											v262 = bic_r(v261, v230);
											v263 = any(&v262);
											if v263 {
												'b39: {
													v266 = fla((cx.fp as u64).wrapping_add(13312), 48);
													cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), [(v50 as u64); 16], &v262, 48);
													v268 = fla((cx.fp as u64).wrapping_add(13356), 48);
													v269 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
													v270 = ceq_r(v269, splat(4u32 as u32));
													v271 = v270;
													v272 = and_r(v262, v271);
													v273 = fla((cx.fp as u64).wrapping_add(13348), 48);
													v274 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
													v277 = bsl_r(v262, and_r(v270, ceq_r(v274, splat(1u32 as u32))), v231);
													v278 = v277;
													v279 = and_r(v262, v278);
													v280 = any(&v279);
													if v280 {
														v290 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v279, v61, v248, v152);
														v293 = bsl_r(v279, ge64s(v290, splat64(((v44 as i64)) as u64)), v277);
														v296 = v293;
														break 'b39;
													} else {
														v296 = v277;
														break 'b39;
													}
												}
												v297 = v296;
												v298 = and_r(v262, v297);
												v299 = orr_r(v260, v298);
												v300 = bic_r(v262, v299);
												v301 = bic_r(v300, v230);
												v302 = any(&v301);
												if v302 {
													v304 = i75b747454ab31603(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v301, splat64(a0 as u64), a1, v61, v248);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 1]));
													v307 = and_r(v301, v306);
													v308 = orr_r(v299, v307);
													v309 = bic_r(v301, v308);
													v310 = bic_r(v309, v230);
													v311 = any(&v310);
													if v311 {
														v315 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v310, splat64(a0 as u64), a1, orr_r(v248, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v232);
														v316 = bsl_r(v310, v315, v232);
														if a3 {
															v319 = bsl_r(v310, v315, v233);
															v320 = orr_r(v230, v310);
															(v283, v284, v285, v286) = (v320, v277, v316, v319);
															break 'b38;
														} else {
															(v283, v284, v285, v286) = (v230, v277, v316, v233);
															break 'b38;
														}
													} else {
														(v283, v284, v285, v286) = (v230, v277, v232, v233);
														break 'b38;
													}
												} else {
													(v283, v284, v285, v286) = (v230, v277, v232, v233);
													break 'b38;
												}
											} else {
												(v283, v284, v285, v286) = (v230, v231, v232, v233);
												break 'b38;
											}
										}
										v287 = bic_r(v244, v283);
										v288 = any(&v287);
										if v288 {
											v323 = add_r(v160, v251);
											v326 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v287, v323), 1);
											v327 = bsl_r(v287, v326, v228);
											(v227, v228, v229, v230, v231, v232, v233) = (v287, v327, v257, v283, v284, v285, v286);
											continue 'l25;
										} else {
											(v236, v237, v238) = (v283, v285, v286);
											break 'b33;
										}
									} else {
										(v236, v237, v238) = (v230, v232, v233);
										break 'b33;
									}
								} else {
									(v236, v237, v238) = (v230, v232, v233);
									break 'b33;
								}
							}
							v239 = bic_r(v84, v236);
							v240 = bsl_r(v239, v237, v238);
							v69 = v240;
							break 'b3;
						}
					}
				} else {
					v69 = splat(a6 as u32);
					break 'b3;
				}
			}
		}
	}
	return v69;
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e3211e560709fda(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, splat(a2 as u32));
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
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

