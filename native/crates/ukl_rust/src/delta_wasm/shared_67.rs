//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibfa978a021d1c0b7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v9: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v142: bool;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v279: bool;
	let mut v171: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v307: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: u32;
	let mut v320: R<2>;
	let mut v199: bool;
	let mut v321: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v323: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v201: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v339: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v348: u64;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v229: bool;
	let mut v358: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v378: bool;
	let mut v495: u32;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v393: R<2>;
	let mut v401: R<4>;
	let mut v405: R<2>;
	let mut v409: R<4>;
	let mut v410: R<2>;
	let mut v411: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v430: R<2>;
	let mut v432: R<4>;
	let mut v434: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v471: R<2>;
	let mut v473: R<4>;
	let mut v475: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<4>;
	let mut v484: R<4>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	'b5: {
		v9 = k;
		v36 = (l64(a0)[first(&v9) & 7] as u64);
		v38 = eq64(a0, splat64(v36 as u64));
		v39 = bic_r(v9, v38);
		v40 = (l64(a1)[first(&v9) & 7] as u64);
		v42 = eq64(a1, splat64(v40 as u64));
		v43 = bic_r(v9, v42);
		v44 = orr_r(v39, v43);
		v45 = any(&v44);
		if v45 {
			v47 = add64(a0, splat64(360u64 as u64));
			v48 = lda_u32(v47, v9);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v9, v50);
			v52 = bic_r(v9, v51);
			v53 = any(&v52);
			if v53 {
				v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v52);
				(v63, v64) = (v52, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v65 = any(&v63);
						if v65 {
							'b12: {
								v89 = clt_r(v64, v60);
								v90 = v89;
								v91 = and_r(v63, v90);
								v93 = lda_u32(add64(a1, splat64(56u64 as u64)), v91);
								v95 = and_r(v89, clt_r(v64, v93));
								v96 = v95;
								v97 = and_r(v63, v96);
								v98 = any(&v97);
								if v98 {
									v102 = lda_u64(add64(a1, splat64(24u64 as u64)), v97);
									v105 = lda_u8(add64(v102, cat_w(v64, R([vdupq_n_u32(0); 2]))), v97);
									v106 = v105;
									v108 = lda_u64(add64(a0, splat64(280u64 as u64)), v97);
									v115 = bsl_r(v97, ceq_r(v106, and_r((lo::<2, 4>(shrv64(v108, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v64), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v95);
									v118 = v115;
									break 'b12;
								} else {
									v118 = v95;
									break 'b12;
								}
							}
							v119 = v118;
							v120 = and_r(v63, v119);
							v121 = any(&v120);
							if v121 {
								v124 = bsl_r(v120, add_r(v64, splat(1u32 as u32)), v64);
								v125 = bic_r(v120, v51);
								(v63, v64) = (v125, v124);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v67 = ceq_r(v64, v60);
						v68 = v67;
						v69 = and_r(v52, v68);
						v71 = lda_u32(add64(a1, splat64(56u64 as u64)), v69);
						v73 = and_r(v67, clt_r(v60, v71));
						v74 = v73;
						v75 = and_r(v52, v74);
						v77 = lda_u64(add64(a1, splat64(24u64 as u64)), v75);
						v80 = lda_u8_o(add64(v77, cat_w(v60, R([vdupq_n_u32(0); 2]))), v75);
						v81 = v80;
						v82 = lda_u32(v47, v75);
						v85 = and_r(v73, ceq_r(v81, v82));
						v86 = and_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v129 = lda_u32(add64(a1, splat64(44u64 as u64)), v86);
							v130 = add64(a1, splat64(48u64 as u64));
							v131 = lda_u32(v130, v86);
							(v139, v140, v141) = (v86, v129, v131);
							'l17: loop {
								'b25: {
									v142 = any(&v139);
									if v142 {
										v149 = clt_r(v140, v141);
										v150 = and_r(v139, v149);
										v151 = any(&v150);
										if v151 {
											v156 = add_r(v140, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v141, v140).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
											v157 = i2a16a128ad0708d9(cx, fp.wrapping_add(6144), v150, a0, a1, v156, v60);
											v159 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v157.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v160 = and_r(v150, v159);
											v161 = bic_r(v150, v159);
											v163 = bsl_r(v160, add_r(v156, splat(1u32 as u32)), v140);
											v164 = bsl_r(v161, v156, v141);
											v165 = bic_r(v150, v51);
											(v139, v140, v141) = (v165, v163, v164);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v144 = bic_r(v86, v51);
								v145 = lda_u32(v130, v144);
								v146 = bsl_r(v144, v145, v141);
								(v168, v169, v170) = (v144, v140, v146);
								'l27: loop {
									'b37: {
										v171 = any(&v168);
										if v171 {
											v177 = clt_r(v169, v170);
											v178 = and_r(v168, v177);
											v179 = any(&v178);
											if v179 {
												v184 = add_r(v169, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v170, v169).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												v185 = i2a16a128ad0708d9(cx, fp.wrapping_add(6144), v178, a0, a1, v184, v60);
												v187 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v188 = and_r(v178, v187);
												v189 = bic_r(v178, v187);
												v191 = bsl_r(v188, add_r(v184, splat(1u32 as u32)), v169);
												v192 = bsl_r(v189, v184, v170);
												v193 = bic_r(v178, v51);
												(v168, v169, v170) = (v193, v191, v192);
												continue 'l27;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									}
									v173 = bsl_r(v144, v140, v169);
									v174 = bsl_r(v144, v169, v170);
									(v196, v197, v198) = (v144, v173, v174);
									'l40: loop {
										'b48: {
											v199 = any(&v196);
											if v199 {
												v204 = clt_r(v197, v198);
												v205 = and_r(v196, v204);
												v206 = any(&v205);
												if v206 {
													v211 = add_r(v197, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v198, v197).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v212 = lda_u32(v47, v205);
													v213 = i1020574035d2dcf3(cx, fp.wrapping_add(6144), v205, a1, v211, v212);
													v215 = lda_u64(add64(a0, splat64(368u64 as u64)), v205);
													v217 = lt64s(v213, v215);
													v218 = and_r(v205, v217);
													v219 = bic_r(v205, v217);
													v221 = bsl_r(v218, add_r(v211, splat(1u32 as u32)), v197);
													v222 = bsl_r(v219, v211, v198);
													v223 = bic_r(v205, v51);
													(v196, v197, v198) = (v223, v221, v222);
													continue 'l40;
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
										v201 = bsl_r(v144, v169, v198);
										(v226, v227, v228) = (v144, v197, v201);
										'l52: loop {
											'b64: {
												v229 = any(&v226);
												if v229 {
													v243 = clt_r(v227, v228);
													v244 = and_r(v226, v243);
													v245 = any(&v244);
													if v245 {
														v250 = add_r(v227, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v228, v227).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v251 = lda_u32(v47, v244);
														v252 = i1020574035d2dcf3(cx, fp.wrapping_add(6144), v244, a1, v250, v251);
														v254 = lda_u64(add64(a0, splat64(376u64 as u64)), v244);
														v256 = ge64s(v254, v252);
														v257 = and_r(v244, v256);
														v258 = bic_r(v244, v256);
														v260 = bsl_r(v257, add_r(v250, splat(1u32 as u32)), v227);
														v261 = bsl_r(v258, v250, v228);
														v262 = bic_r(v244, v51);
														(v226, v227, v228) = (v262, v260, v261);
														continue 'l52;
													} else {
														break 'b64;
													}
												} else {
													break 'b64;
												}
											}
											sta_u32(add64(a0, splat64(320u64 as u64)), v144, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v144, v60);
											sta_u32(add64(a0, splat64(328u64 as u64)), v144, v197);
											sta_u32(add64(a0, splat64(332u64 as u64)), v144, v227);
											v239 = bsl_r(v144, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
											v240 = orr_r(v51, v144);
											(v134, v135) = (v240, v239);
											break 'b18;
										}
									}
								}
							}
						} else {
							(v134, v135) = (v51, splat(if false { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					v136 = bic_r(v52, v134);
					v137 = any(&v136);
					if v137 {
						v266 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v136), R([vdupq_n_u32(0); 2]));
						v267 = v266;
						v268 = bic_r(v136, v267);
						v269 = lda_u64(a1, v268);
						v271 = lda_u32_o(add64(v269, splat64(36u64 as u64)), v268);
						v272 = bsl_r(v268, v271, splat(0u32 as u32));
						(v275, v276, v277, v278) = (v136, 0u32, v134, v135);
						'l26: loop {
							'b34: {
								v279 = any(&v275);
								if v279 {
									v287 = clt_r(splat(v276 as u32), v272);
									v288 = and_r(v275, v287);
									v289 = any(&v288);
									if v289 {
										'b41: {
											v292 = ib737ef52a56dbd2f(cx, fp.wrapping_add(6144), v288, a1, v276);
											v294 = lda_u32(add64(v292, splat64(4u64 as u64)), v288);
											v295 = ceq_r(v294, splat(2u32 as u32));
											v296 = v295;
											v297 = and_r(v288, v296);
											v299 = lda_u32(add64(v292, splat64(0u64 as u64)), v297);
											v301 = and_r(v295, cgt_r(v299, v60));
											v302 = v301;
											v303 = and_r(v288, v302);
											v304 = any(&v303);
											if v304 {
												v307 = add64(v292, splat64(8u64 as u64));
												v311 = lda_u16(add64(v307, cat_w(mul_r(splat(2u32 as u32), v60), R([vdupq_n_u32(0); 2]))), v303);
												v312 = v311;
												v313 = lda_u32(v47, v303);
												v315 = bsl_r(v303, ceq_r(v312, v313), v301);
												(v318, v319, v320) = (v288, 0u32, v315);
												break 'b41;
											} else {
												(v318, v319, v320) = (v288, 0u32, v301);
												break 'b41;
											}
										}
										'l41: loop {
											'b51: {
												v321 = any(&v318);
												if v321 {
													v334 = and_r(clt_r(splat(v319 as u32), v60), v320);
													v335 = and_r(v318, v334);
													v336 = any(&v335);
													if v336 {
														v339 = add64(v292, splat64(8u64 as u64));
														v343 = lda_u16(add64(v339, splat64(((2u32.wrapping_mul(v319) as u64)) as u64)), v335);
														v344 = v343;
														v346 = lda_u64(add64(a0, splat64(280u64 as u64)), v335);
														v348 = (4u32.wrapping_mul(v319) as u64);
														v353 = bsl_r(v335, ceq_r(v344, and_r((lo::<2, 4>(shr64(v346, (v348 as u32) % 64))), splat(15u32 as u32))), v320);
														v354 = bic_r(v335, v277);
														v355 = any(&v354);
														if v355 {
															v358 = v319.wrapping_add(1u32);
															(v318, v319, v320) = (v354, v358, v353);
															continue 'l41;
														} else {
															v323 = v353;
															break 'b51;
														}
													} else {
														v323 = v320;
														break 'b51;
													}
												} else {
													v323 = v320;
													break 'b51;
												}
											}
											'b61: {
												v324 = bic_r(v288, v277);
												v326 = ceq_r(v323, R([vdupq_n_u32(0); 2]));
												v327 = and_r(v324, v326);
												v328 = bic_r(v324, v327);
												v329 = bic_r(v328, v277);
												v330 = any(&v329);
												if v330 {
													'b65: {
														sta_u32(add64(a0, splat64(320u64 as u64)), v329, splat(4u32 as u32));
														v364 = cne_r(v60, splat(0u32 as u32));
														v365 = and_r(v329, v364);
														v366 = bic_r(v329, v364);
														v367 = any(&v365);
														if v367 {
															iddc8788510e8c1d4(cx, fp.wrapping_add(6144), v365, a0, v292);
															break 'b65;
														} else {
															break 'b65;
														}
													}
													'b70: {
														v378 = any(&v366);
														if v378 {
															v380 = lda_u64(a1, v366);
															v381 = v292;
															v383 = sub64(v381, v380);
															v385 = lo::<2, 4>(({ let w0 = l64(v383); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
															v386 = add64(a0, splat64(340u64 as u64));
															v387 = add_r(v385, splat(40u32 as u32));
															v390 = cat_w(and_r(v387, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
															v393 = lda_u32(add64(v380, cat_w(v387, R([vdupq_n_u32(0); 2]))), v366);
															sta_u32(v386, v366, (lo::<2, 4>(add64(v390, mul64(sx64(v393), splat64((4i64 as i64) as u64))))));
															sta_u32(add64(a0, splat64(328u64 as u64)), v366, splat(0u32 as u32));
															v401 = add64(a0, splat64(332u64 as u64));
															v405 = lda_u32(add64(v380, cat_w(add_r(v387, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v366);
															sta_u32(v401, v366, v405);
															break 'b70;
														} else {
															break 'b70;
														}
													}
													v409 = add64(a0, splat64(328u64 as u64));
													v410 = lda_u32(v409, v329);
													v411 = add64(a0, splat64(332u64 as u64));
													v412 = lda_u32(v411, v329);
													v413 = lda_u32(v411, v329);
													(v415, v416, v417) = (v329, v410, v412);
													'l71: loop {
														'b76: {
															v418 = any(&v415);
															if v418 {
																v423 = clt_r(v416, v417);
																v424 = and_r(v415, v423);
																v425 = any(&v424);
																if v425 {
																	v430 = add_r(v416, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v417, v416).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v432 = lda_u64(add64(a0, splat64(184u64 as u64)), v424);
																	v434 = lda_u32(add64(a0, splat64(340u64 as u64)), v424);
																	v439 = lda_u32(add64(v432, cat_w(add_r(v434, mul_r(splat(4u32 as u32), v430)), R([vdupq_n_u32(0); 2]))), v424);
																	v440 = lda_u32(v47, v424);
																	v441 = i1020574035d2dcf3(cx, fp.wrapping_add(6144), v424, a1, v439, v440);
																	v443 = lda_u64(add64(a0, splat64(368u64 as u64)), v424);
																	v445 = lt64s(v441, v443);
																	v446 = and_r(v424, v445);
																	v447 = bic_r(v424, v445);
																	v449 = bsl_r(v446, add_r(v430, splat(1u32 as u32)), v416);
																	v450 = bsl_r(v447, v430, v417);
																	v451 = bic_r(v424, v277);
																	(v415, v416, v417) = (v451, v449, v450);
																	continue 'l71;
																} else {
																	break 'b76;
																}
															} else {
																break 'b76;
															}
														}
														sta_u32(v409, v329, v416);
														(v454, v455, v456) = (v329, v416, v413);
														'l77: loop {
															'b82: {
																v457 = any(&v454);
																if v457 {
																	v464 = clt_r(v455, v456);
																	v465 = and_r(v454, v464);
																	v466 = any(&v465);
																	if v466 {
																		v471 = add_r(v455, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v456, v455).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																		v473 = lda_u64(add64(a0, splat64(184u64 as u64)), v465);
																		v475 = lda_u32(add64(a0, splat64(340u64 as u64)), v465);
																		v480 = lda_u32(add64(v473, cat_w(add_r(v475, mul_r(splat(4u32 as u32), v471)), R([vdupq_n_u32(0); 2]))), v465);
																		v481 = lda_u32(v47, v465);
																		v482 = i1020574035d2dcf3(cx, fp.wrapping_add(6144), v465, a1, v480, v481);
																		v484 = lda_u64(add64(a0, splat64(376u64 as u64)), v465);
																		v486 = ge64s(v484, v482);
																		v487 = and_r(v465, v486);
																		v488 = bic_r(v465, v486);
																		v490 = bsl_r(v487, add_r(v471, splat(1u32 as u32)), v455);
																		v491 = bsl_r(v488, v471, v456);
																		v492 = bic_r(v465, v277);
																		(v454, v455, v456) = (v492, v490, v491);
																		continue 'l77;
																	} else {
																		break 'b82;
																	}
																} else {
																	break 'b82;
																}
															}
															sta_u32(v411, v329, v455);
															v460 = bsl_r(v329, splat(if true { u32::MAX } else { 0 }), v278);
															v461 = orr_r(v277, v329);
															(v370, v371) = (v461, v460);
															break 'b61;
														}
													}
												} else {
													(v370, v371) = (v277, v278);
													break 'b61;
												}
											}
											v372 = bic_r(v288, v370);
											v373 = any(&v372);
											if v373 {
												v495 = v276.wrapping_add(1u32);
												(v275, v276, v277, v278) = (v372, v495, v370, v371);
												continue 'l26;
											} else {
												(v281, v282) = (v370, v371);
												break 'b34;
											}
										}
									} else {
										(v281, v282) = (v277, v278);
										break 'b34;
									}
								} else {
									(v281, v282) = (v277, v278);
									break 'b34;
								}
							}
							v283 = bic_r(v136, v281);
							v284 = bsl_r(v283, splat(if false { u32::MAX } else { 0 }), v282);
							v57 = v284;
							break 'b5;
						}
					} else {
						v57 = v135;
						break 'b5;
					}
				}
			} else {
				v57 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v55 = i84b45719cea8cd43(cx, fp.wrapping_add(0), v9, v36, v40);
			v57 = splat(if v55 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v57;
}

/// `wv_dvalue`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibfaedb8ba4d85e73(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	'b5: {
		v1 = k;
		v18 = (l64(a0)[first(&v1) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = (l64(a1)[first(&v1) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v1) & 7] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v1, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = and_r(a5, splat(255u32 as u32));
			v36 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			v38 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			v40 = ceq_r(v36, splat(255u32 as u32));
			v41 = and_r(v1, v40);
			v42 = bic_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v50 = ceq_r(v36, splat(253u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						v56 = lda_u64_o(add64(a1, splat64(32u64 as u64)), v51);
						v57 = add_r(splat(4u32 as u32), v34);
						v59 = lda_u32(add64(a3, splat64(324u64 as u64)), v51);
						v66 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v59, a4), v57))), R([vdupq_n_u32(0); 2]))), v51);
						v71 = lda_u64_o(add64(v56, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v66)), R([vdupq_n_u32(0); 2]))), v51);
						v73 = bsl_w(v51, v71, a2);
						v74 = orr_r(v41, v51);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v41, a2);
						break 'b8;
					}
				}
				v79 = bic_r(v42, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v83 = ceq_r(v36, splat(252u32 as u32));
						v84 = and_r(v79, v83);
						v85 = any(&v84);
						if v85 {
							v88 = add_r(splat(4u32 as u32), v34);
							v90 = lda_u32(add64(a3, splat64(324u64 as u64)), v84);
							v97 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v90, a4), v88))), R([vdupq_n_u32(0); 2]))), v84);
							v99 = bsl_w(v84, cat_w(v97, R([vdupq_n_u32(0); 2])), v78);
							v100 = orr_r(v77, v84);
							(v103, v104) = (v100, v99);
							break 'b13;
						} else {
							(v103, v104) = (v77, v78);
							break 'b13;
						}
					}
					v105 = bic_r(v79, v103);
					v106 = any(&v105);
					if v106 {
						'b18: {
							v108 = ceq_r(v36, splat(6u32 as u32));
							v111 = orr_r(v108, ceq_r(v34, splat(255u32 as u32)));
							v112 = bic_r(v105, v111);
							v113 = any(&v112);
							if v113 {
								v116 = add_r(splat(4u32 as u32), v34);
								v118 = lda_u32(add64(a3, splat64(324u64 as u64)), v112);
								v125 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v118, a4), v116))), R([vdupq_n_u32(0); 2]))), v112);
								v126 = bsl_r(v112, v125, splat(0u32 as u32));
								v129 = v126;
								break 'b18;
							} else {
								v129 = splat(0u32 as u32);
								break 'b18;
							}
						}
						v130 = i65bad624e08db9d6(cx, fp.wrapping_add(3072), v105, a0, a1, a2, v36, v129, v38);
						v131 = bsl_w(v105, v130, v104);
						v47 = v131;
						break 'b5;
					} else {
						v47 = v104;
						break 'b5;
					}
				} else {
					v47 = v78;
					break 'b5;
				}
			} else {
				v47 = a2;
				break 'b5;
			}
		} else {
			v45 = i21a9685448353ef8(cx, fp.wrapping_add(0), v1, v18, v22, a2, v27, a4, a5);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibfbe3b2cc27315de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i9c899bf8822149c1(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = clt_r(v17, splat(v22 as u32));
			v25 = bic_r(v0, v24);
			v26 = bsl_r(v25, splat(v22 as u32), v17);
			v39 = v26;
			break 'b3;
		} else {
			v28 = ia4b5bd51a351f64b(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a3);
			v33 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v35 = clt_r(v28, splat(v33 as u32));
			v36 = bic_r(v0, v35);
			v37 = bsl_r(v36, splat(v33 as u32), v28);
			v39 = v37;
			break 'b3;
		}
	}
	return v39;
}

/// `text_hex`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibfcfce43adfc8433(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibffcd7d91d235dc5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: u32;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v22 = (l64(a0)[first(&v1) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1) & 7] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1) & 7] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1) & 7] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1) & 7] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1) & 7] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1) & 7] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32_o(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = ia252a619826eb232(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, 0u32, v67, splat(v21 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(splat(v74 as u32), v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = i2e88c4837d09f96a(cx, fp.wrapping_add(11776), v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v125 = v74.wrapping_add(1u32);
								(v73, v74, v75, v76, v77) = (v122, v125, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = i15eb6ae4d683c463(cx, fp.wrapping_add(0), v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0058df40d695e66(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i78476a7e0142fe47(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0562e9490e8d59d(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i9db3dabbd19fe5b4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic07582859f682a39(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i308631ac078b794e(cx, fp.wrapping_add(17408), v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = ib63457bd003d313e(cx, fp.wrapping_add(17408), v4, a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

/// `po_range`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic10965976e765ff6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v306: R<4>;
	let mut v307: u64;
	let mut v308: u64;
	let mut v309: R<4>;
	let mut v13: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v310: u64;
	let mut v58: R<4>;
	let mut v311: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v159: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v303: u32;
	let mut v170: R<4>;
	let mut v174: u64;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v237: R<2>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v244: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v278: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v285: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	'b3: {
		v5 = k;
		v306 = fla((fp as u64).wrapping_add(0), 4);
		v307 = (fp as u64).wrapping_add(0);
		v308 = a4.wrapping_sub(v307);
		v309 = add64(v306, splat64(v308 as u64));
		v13 = 0u32;
		v23 = lda_u64(a1, v5);
		v24 = add64(a1, splat64(72u64 as u64));
		v25 = i65ed8f504013bd8e(cx, fp.wrapping_add(15360), v5, a0, a1, a2);
		v26 = ie736ec6738840d0c(cx, fp.wrapping_add(15360), v5, a0, v23, v24, v25);
		v27 = v26;
		v28 = and_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i1d9b969c58726a52(cx, fp.wrapping_add(15360), v28, a0, a1, a2, a3);
			v33 = bsl_r(v28, ceq_r(v31, splat(1u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	'b6: {
		v37 = ifb1bb7b2351f4d7a(cx, fp.wrapping_add(15360), v5, a0, a1, a2);
		v39 = orr_r(ceq_r(v37, R([vdupq_n_u32(0); 2])), v36);
		v40 = v39;
		v41 = bic_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = fla((fp as u64).wrapping_add(11776), 4);
			v45 = ic5464bd4619416a3(cx, fp.wrapping_add(15360), v41, a0, a1, a2, a3, v44);
			v46 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v45.0[r]); r += 1; } R(_o) };
			v48 = bsl_r(v41, cgt_r(v46, splat(2u32 as u32)), v39);
			v51 = v48;
			break 'b6;
		} else {
			v51 = v39;
			break 'b6;
		}
	}
	'b11: {
		v52 = v51;
		v53 = and_r(v5, v52);
		v54 = bic_r(v5, v53);
		v55 = any(&v54);
		if v55 {
			'b12: {
				v57 = fla((fp as u64).wrapping_add(12032), 4);
				v310 = (fp as u64).wrapping_add(12032);
				v58 = fla((fp as u64).wrapping_add(12288), 4);
				v311 = (fp as u64).wrapping_add(12288);
				v59 = id5c8f1fb1d342935(cx, fp.wrapping_add(15360), v54, a0, a1, a2, v310, v311);
				v60 = ceq_r(v59, splat(4294967295u32 as u32));
				v61 = v60;
				v62 = bic_r(v54, v61);
				v63 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v62, v65);
				v67 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v70 = orr_r(v60, and_r(v64, ceq_r(v67, splat(4294967295u32 as u32))));
				v71 = v70;
				v72 = bic_r(v54, v71);
				v73 = any(&v72);
				if v73 {
					v78 = ie82672801ebbe45b(cx, fp.wrapping_add(15360), v72, a0, a1, a2);
					v79 = bsl_r(v72, v78, v70);
					v82 = v79;
					break 'b12;
				} else {
					v82 = v70;
					break 'b12;
				}
			}
			v83 = v82;
			v84 = and_r(v54, v83);
			v85 = orr_r(v53, v84);
			v86 = bic_r(v54, v85);
			v87 = any(&v86);
			if v87 {
				(v91, v92, v93, v94) = (v86, 0u32, v85, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v95 = any(&v91);
						if v95 {
							v103 = lda_u32(add64(a1, splat64(52u64 as u64)), v91);
							v105 = clt_r(splat(v92 as u32), v103);
							v106 = and_r(v91, v105);
							v107 = any(&v106);
							if v107 {
								'b23: {
									v110 = (v92 as u64);
									v113 = ne64(and_r(shr64(a3, (v110 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v114 = v113;
									v115 = bic_r(v106, v114);
									v116 = any(&v115);
									if v116 {
										v119 = ida3fdbdcf150a21a(cx, fp.wrapping_add(15360), v115, a0, a1, splat(v92 as u32));
										v120 = lda_u64(a1, v115);
										v122 = lda_u32(add64(v120, splat64(424u64 as u64)), v115);
										v125 = bsl_r(v115, ne64(v119, cat_w(v122, R([vdupq_n_u32(0); 2]))), v113);
										v128 = v125;
										break 'b23;
									} else {
										v128 = v113;
										break 'b23;
									}
								}
								'b26: {
									v129 = v128;
									v130 = bic_r(v106, v129);
									v131 = any(&v130);
									if v131 {
										v133 = ie385ffde54c3d04e(cx, fp.wrapping_add(15360), v130, a0, a1, splat(v92 as u32));
										v135 = bsl_r(v130, cne_r(v133, splat(2u32 as u32)), v128);
										v138 = v135;
										break 'b26;
									} else {
										v138 = v128;
										break 'b26;
									}
								}
								'b31: {
									v139 = v138;
									v140 = and_r(v106, v139);
									v141 = bic_r(v106, v140);
									v142 = bic_r(v141, v93);
									v143 = any(&v142);
									if v143 {
										'b33: {
											v145 = i986ab6fba379ee10(cx, fp.wrapping_add(15360), v142, a0, a1, splat(v92 as u32));
											if v143 {
												(v153, v154) = (splat(if false { u32::MAX } else { 0 }), 2u32);
												'l32: loop {
													'b42: {
														v155 = v153;
														v156 = bic_r(v142, v155);
														v157 = any(&v156);
														if v157 {
															'b45: {
																v170 = lda_u64(a1, v156);
																v174 = (320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v154))) as u64);
																v176 = lda_u32(add64(v170, splat64(v174 as u64)), v156);
																v178 = ne64(cat_w(v176, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																v179 = v178;
																v180 = and_r(v156, v179);
																v181 = any(&v180);
																if v181 {
																	v186 = lda_u64(a1, v180);
																	v188 = lda_u32(add64(v186, splat64(v174 as u64)), v180);
																	v191 = bsl_r(v180, eq64(cat_w(v188, R([vdupq_n_u32(0); 2])), v145), v178);
																	v194 = v191;
																	break 'b45;
																} else {
																	v194 = v178;
																	break 'b45;
																}
															}
															v195 = bsl_r(v156, v194, v153);
															v184 = v195;
															break 'b42;
														} else {
															v184 = v153;
															break 'b42;
														}
													}
													if v143 {
														v197 = v154.wrapping_add(1u32);
														if v143 {
															if ((v197 < 6u32)) {
																(v153, v154) = (v184, v197);
																continue 'l32;
															} else {
																v159 = v184;
																break 'b33;
															}
														} else {
															v159 = v184;
															break 'b33;
														}
													} else {
														v159 = v184;
														break 'b33;
													}
												}
											} else {
												v159 = splat(if false { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v161 = ceq_r(v159, R([vdupq_n_u32(0); 2]));
										v162 = and_r(v142, v161);
										v163 = orr_r(v140, v162);
										v164 = bic_r(v142, v163);
										v165 = bic_r(v164, v93);
										v166 = any(&v165);
										if v166 {
											'b50: {
												v205 = fla((fp as u64).wrapping_add(13568), 8);
												v206 = i7921a975c3451c9f(cx, fp.wrapping_add(15360), v165, a0, a1, splat(v92 as u32), 0u32, v205);
												v207 = fla((fp as u64).wrapping_add(13824), 8);
												v208 = i7921a975c3451c9f(cx, fp.wrapping_add(15360), v165, a0, a1, splat(v92 as u32), 1u32, v207);
												v209 = ceq_r(v206, splat(1u32 as u32));
												v210 = v209;
												v211 = and_r(v165, v210);
												v212 = any(&v211);
												if v212 {
													'b55: {
														v215 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v216 = ceq_r(v208, splat(4u32 as u32));
														v218 = orr_r(v216, ceq_r(v208, splat(5u32 as u32)));
														v219 = v218;
														v220 = bic_r(v211, v219);
														v221 = any(&v220);
														if v221 {
															'b60: {
																v230 = ceq_r(v208, splat(1u32 as u32));
																v231 = v230;
																v232 = and_r(v220, v231);
																v233 = any(&v232);
																if v233 {
																	v239 = i1bdec4c2c97f54c6(cx, fp.wrapping_add(27648), v232, a0, a1, v215, a3);
																	v240 = bsl_r(v232, v239, v230);
																	v243 = v240;
																	break 'b60;
																} else {
																	v243 = v230;
																	break 'b60;
																}
															}
															v244 = bsl_r(v220, v243, v218);
															v236 = v244;
															break 'b55;
														} else {
															v236 = v218;
															break 'b55;
														}
													}
													v237 = bsl_r(v211, v236, v209);
													v224 = v237;
													break 'b50;
												} else {
													v224 = v209;
													break 'b50;
												}
											}
											'b61: {
												v225 = v224;
												v226 = and_r(v165, v225);
												v227 = bic_r(v165, v225);
												v228 = any(&v226);
												if v228 {
													v246 = ld64n((fp as u64).wrapping_add(13568) as u64);
													v247 = i1ff0ea05c4cba890(cx, fp.wrapping_add(15360), v226, a0, a1, a2, v246, a3);
													v250 = v247;
													break 'b61;
												} else {
													v250 = splat(v13 as u32);
													break 'b61;
												}
											}
											'b66: {
												v251 = bsl_r(v227, splat(4294967295u32 as u32), v250);
												v252 = ceq_r(v251, splat(4294967295u32 as u32));
												v254 = and_r(v252, ceq_r(v208, splat(1u32 as u32)));
												v255 = v254;
												v256 = and_r(v165, v255);
												v257 = any(&v256);
												if v257 {
													'b69: {
														v259 = ld64n((fp as u64).wrapping_add(13568) as u64);
														v260 = ceq_r(v206, splat(4u32 as u32));
														v262 = orr_r(v260, ceq_r(v206, splat(5u32 as u32)));
														v263 = v262;
														v264 = bic_r(v256, v263);
														v265 = any(&v264);
														if v265 {
															'b72: {
																v273 = and_r(v264, v210);
																v274 = any(&v273);
																if v274 {
																	v280 = i1bdec4c2c97f54c6(cx, fp.wrapping_add(27648), v273, a0, a1, v259, a3);
																	v281 = bsl_r(v273, v280, v209);
																	v284 = v281;
																	break 'b72;
																} else {
																	v284 = v209;
																	break 'b72;
																}
															}
															v285 = bsl_r(v264, v284, v262);
															v277 = v285;
															break 'b69;
														} else {
															v277 = v262;
															break 'b69;
														}
													}
													v278 = bsl_r(v256, v277, v254);
													v268 = v278;
													break 'b66;
												} else {
													v268 = v254;
													break 'b66;
												}
											}
											'b73: {
												v269 = v268;
												v270 = and_r(v165, v269);
												v271 = any(&v270);
												if v271 {
													v287 = ld64n((fp as u64).wrapping_add(13824) as u64);
													v288 = i1ff0ea05c4cba890(cx, fp.wrapping_add(15360), v270, a0, a1, a2, v287, a3);
													v289 = bsl_r(v270, v288, v251);
													v292 = v289;
													break 'b73;
												} else {
													v292 = v251;
													break 'b73;
												}
											}
											v294 = cne_r(v292, splat(4294967295u32 as u32));
											v295 = and_r(v165, v294);
											v296 = any(&v295);
											if v296 {
												{ let v = v292; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v308 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v295, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v308 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v299 = bsl_r(v295, splat(v92 as u32), v94);
												v300 = orr_r(v93, v295);
												(v148, v149) = (v300, v299);
												break 'b31;
											} else {
												(v148, v149) = (v93, v94);
												break 'b31;
											}
										} else {
											(v148, v149) = (v93, v94);
											break 'b31;
										}
									} else {
										(v148, v149) = (v93, v94);
										break 'b31;
									}
								}
								v150 = bic_r(v106, v148);
								v151 = any(&v150);
								if v151 {
									v303 = v92.wrapping_add(1u32);
									(v91, v92, v93, v94) = (v150, v303, v148, v149);
									continue 'l15;
								} else {
									(v97, v98) = (v148, v149);
									break 'b20;
								}
							} else {
								(v97, v98) = (v93, v94);
								break 'b20;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b20;
						}
					}
					v99 = bic_r(v86, v97);
					v100 = bsl_r(v99, splat(4294967295u32 as u32), v98);
					v76 = v100;
					break 'b11;
				}
			} else {
				v76 = splat(4294967295u32 as u32);
				break 'b11;
			}
		} else {
			v76 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v76;
}

/// `wave_head_room_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic128d0613e6ed612(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic15d50d113f2cb08(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v9 = i84889dff9703e1c8(cx, fp.wrapping_add(6656), v0, a0, a1);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (fp as u64).wrapping_add(2560);
		v14 = (fp as u64).wrapping_add(7168);
		icf0afbc823540127(cx, fp.wrapping_add(5632), v0, a0, a1, v13.wrapping_sub(v14));
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v18 = fla((fp as u64).wrapping_add(817), 56);
		v19 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v19, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(816), 56);
		v24 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v25 = v24;
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cge_r(v10, splat(51u32 as u32));
				v30 = v29;
				v31 = and_r(v26, v30);
				v32 = any(&v31);
				if v32 {
					v45 = i95262f01340e7cc4(cx, fp.wrapping_add(5632), v31, a0, a1);
					v46 = bsl_r(v31, v45, v29);
					v49 = v46;
					break 'b6;
				} else {
					v49 = v29;
					break 'b6;
				}
			}
			v50 = bsl_r(v26, v49, v24);
			v35 = v50;
			break 'b5;
		} else {
			v35 = v24;
			break 'b5;
		}
	}
	stj_u8(v0, and_r(v35, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(818), 56);
	v39 = i6d3768a4bc54d7b4(cx, fp.wrapping_add(5632), v0, splat64(a0 as u64), a1, add64(v11, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v39, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v41 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `po_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic178b44e5cff8453(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = clt_r(a2, splat(64u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = any(&v18);
		if v20 {
			v22 = v14.wrapping_add(1712u32);
			v24 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			v27 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v24), 1);
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = any(&v19);
		if v31 {
			v34 = ia9da2eb509384b3e(cx, fp.wrapping_add(11776), v19, a0, v15, a1.wrapping_add(72u64), a2);
			v35 = bsl_r(v19, v34, v30);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v30;
			break 'b6;
		}
	}
	return v38;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1a7e98e2bbd7970(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v13: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v13 = lda_u32_o(add64(splat64(v7 as u64), add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v1);
	return cat_w(v13, R([vdupq_n_u32(0); 2]));
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1b83dcd42307d80(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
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
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v134: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(41472);
	ifda0216f638d56dc(cx, fp.wrapping_add(24576), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(24576), v7, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(24576), v7, v60);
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
			v102 = and_r(v7, v101);
			v103 = bic_r(v7, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v103, v53, v107);
				v110 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v71 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(19968);
				v113 = (fp as u64).wrapping_add(28160);
				id5cf771a2a6cc491(cx, fp.wrapping_add(24576), v103, v68, v108, 0u64, 2u32, v110, v111, 0u64, v112.wrapping_sub(v113));
				v116 = fla((fp as u64).wrapping_add(19968), 56);
				v117 = (l64(v116)[first(&v103) & 7] as u64);
				core::ptr::copy((v117 as u64) as *const u8, (v112 as u64) as *mut u8, 56);
				v119 = i15e2f0ce7cf9b4fc(cx, fp.wrapping_add(24576), v103, v112, v94);
				v121 = ceq_r(v119, R([vdupq_n_u32(0); 2]));
				v122 = and_r(v103, v121);
				v123 = orr_r(v102, v122);
				v124 = bic_r(v103, v123);
				v125 = any(&v124);
				if v125 {
					v129 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v130 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v124, v53, v129);
					v132 = { let b = bits(&v124); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					v134 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v132));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v134, 1, v124, v94);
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

/// `clif_tape_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1b9c918e9554465(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i9e6ce920d6b42897(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i9e869b4871a9c426(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1bed894072d07a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v11: R<2>;
	let mut v34: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: bool;
	let mut v77: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v104: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: u64;
	let mut v112: u64;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v118: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v175: R<2>;
	let mut v134: u32;
	let mut v136: u64;
	let mut v145: i64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: bool;
	let mut v184: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v232: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v233: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v239: bool;
	let mut v235: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v255: u32;
	let mut v473: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: bool;
	let mut v298: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v266: u64;
	let mut v270: u64;
	let mut v313: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v275: i64;
	let mut v276: u64;
	let mut v277: u64;
	let mut v281: u64;
	let mut v283: i64;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v457: u32;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: bool;
	let mut v330: bool;
	let mut v332: bool;
	let mut v337: u32;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v345: u32;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v343: R<2>;
	let mut v334: R<2>;
	let mut v351: R<2>;
	let mut v335: R<2>;
	let mut v353: R<2>;
	let mut v354: u32;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v367: u32;
	let mut v368: bool;
	let mut v358: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v403: R<2>;
	let mut v379: u64;
	let mut v383: u16;
	let mut v384: u32;
	let mut v386: u64;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v409: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v398: u32;
	let mut v449: u32;
	let mut v434: u32;
	let mut v420: R<4>;
	let mut v414: R<4>;
	let mut v415: u32;
	let mut v421: R<4>;
	let mut v428: u32;
	let mut v432: R<2>;
	let mut v416: i64;
	let mut v418: R<4>;
	let mut v440: u32;
	let mut v443: u32;
	v11 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(17920);
	i9fb269cff1ab29a1(cx, fp.wrapping_add(9216), v11, a0, a1, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(512), 80);
	v57 = (l64(v56)[first(&v11) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v60 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = (((v52.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v64 = (((v52.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v66 = (((v52.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v68 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v70 = (((v52.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v72 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v74 = (((v52.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v76 = ((((v52.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v77 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v77 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v72);
	v83 = a0.wrapping_add(328u64);
	(((v83 as u64)) as *mut u32).write_unaligned(v68);
	v85 = a0.wrapping_add(332u64);
	(((v85 as u64)) as *mut u32).write_unaligned(v70);
	v87 = a0.wrapping_add(320u64);
	(((v87 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v70 == v68)) {
		return ;
	} else {
		'b7: {
			v92 = a0.wrapping_add(304u64);
			v93 = (((v92 as u64)) as *const u32).read_unaligned();
			if ((v93 == 0u32)) {
				v97 = (((a0.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				if ((v97 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v76 {
			v104 = (((v92 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				return ;
			} else {
				'b17: {
					v111 = a0.wrapping_add(280u64);
					v112 = (((v111 as u64)) as *const u64).read_unaligned();
					if ((((((v112.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v118 = (((v111 as u64)) as *const u64).read_unaligned();
						v126 = (((v60.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v118.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v129 = v126;
						break 'b17;
					} else {
						v129 = 0u64;
						break 'b17;
					}
				}
				if ((v129 == 0u64)) {
					return ;
				} else {
					v134 = (((v60.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v87 as u64)) as *mut u32).write_unaligned(3u32);
					v136 = a0.wrapping_add(352u64);
					(((v136 as u64)) as *mut u64).write_unaligned(v129.wrapping_add(4u64.wrapping_mul((((v134 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v145 = ie346babcab6553d9(cx, fp.wrapping_add(9216), v11, a0, 0u32);
					v156 = (((v60.wrapping_add(((v129.wrapping_add(4u64.wrapping_mul(((((((((((v145 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v134)) as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v156);
					v159 = (((v60.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v159);
					return ;
				}
			}
		} else {
			'b16: {
				v107 = (((v92 as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				if v108 {
					v162 = i237f033a5c2330f4(cx, fp.wrapping_add(9216), v11, a0, a1);
					v163 = ceq_r(v162, R([vdupq_n_u32(0); 2]));
					v166 = v163;
					break 'b16;
				} else {
					v166 = splat(if v108 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
			'b22: {
				v167 = v166;
				v168 = and_r(v11, v167);
				v169 = any(&v168);
				if v169 {
					v171 = (((v83 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v171);
					v175 = v168;
					break 'b22;
				} else {
					v175 = v34;
					break 'b22;
				}
			}
			v176 = bic_r(v11, v175);
			v177 = any(&v176);
			if v177 {
				v179 = i84b45719cea8cd43(cx, fp.wrapping_add(9216), v176, a0, v52);
				if v179 {
					return ;
				} else {
					if v177 {
						v184 = (((v92 as u64)) as *const u32).read_unaligned();
						if ((v184 == 0u32)) {
							return ;
						} else {
							if v177 {
								(v192, v193) = (v176, splat(0u32 as u32));
								'l33: loop {
									'b38: {
										v194 = any(&v192);
										if v194 {
											'b39: {
												v196 = (((v92 as u64)) as *const u32).read_unaligned();
												v197 = clt_r(v193, splat(v196 as u32));
												v199 = and_r(v197, clt_r(v193, splat(v74 as u32)));
												v200 = v199;
												v201 = and_r(v192, v200);
												v202 = any(&v201);
												if v202 {
													v207 = ld_u8((0u64.wrapping_add((v62 as u64))) as *const u8, ix_on(v201, v193), 1);
													v208 = v207;
													v210 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
													v217 = bsl_r(v201, ceq_r(v208, and_r((lo::<2, 4>(shrv64(splat64(v210 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v193), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v199);
													v220 = v217;
													break 'b39;
												} else {
													v220 = v199;
													break 'b39;
												}
											}
											v221 = v220;
											v222 = and_r(v192, v221);
											v223 = any(&v222);
											if v223 {
												v226 = bsl_r(v222, add_r(v193, splat(1u32 as u32)), v193);
												v227 = bic_r(v222, v175);
												(v192, v193) = (v227, v226);
												continue 'l33;
											} else {
												(v230, v231, v232) = (v176, 0u32, v175);
												break 'b38;
											}
										} else {
											(v230, v231, v232) = (v176, 0u32, v175);
											break 'b38;
										}
									}
									'l38: loop {
										'b46: {
											v233 = any(&v230);
											if v233 {
												'b47: {
													v239 = (v231 < 2u32);
													if v239 {
														v242 = (((v92 as u64)) as *const u32).read_unaligned();
														v244 = bsl_r(v230, clt_r(v193, splat(v242 as u32)), splat(if v239 { u32::MAX } else { 0 }));
														v247 = v244;
														break 'b47;
													} else {
														v247 = splat(if v239 { u32::MAX } else { 0 });
														break 'b47;
													}
												}
												v248 = v247;
												v249 = and_r(v230, v248);
												v250 = any(&v249);
												if v250 {
													'b73: {
														'b59: {
															if ((v231 == 1u32)) {
																v255 = (((v92 as u64)) as *const u32).read_unaligned();
																if ((v255 == 1u32)) {
																	if ((v64 != 0u64)) {
																		if ((v66 != 2u32)) {
																			v266 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v270 = id8beeaa530abdc1f(cx, fp.wrapping_add(9216), v249, v64, ((((v266.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			if ((v270 != 0u64)) {
																				v275 = ie346babcab6553d9(cx, fp.wrapping_add(9216), v249, a0, 0u32);
																				v276 = (fp as u64).wrapping_add(6400);
																				v277 = (fp as u64).wrapping_add(10752);
																				i98d8fdf18246df79(cx, fp.wrapping_add(9216), v249, v270, v275, v276.wrapping_sub(v277));
																				(((v87 as u64)) as *mut u32).write_unaligned(5u32);
																				v281 = a0.wrapping_add(340u64);
																				v283 = (v270.wrapping_add(136u64) as i64);
																				(((v281 as u64)) as *mut u32).write_unaligned(((v283.wrapping_sub(((v64 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
																				v289 = fla((fp as u64).wrapping_add(6400), 8);
																				v290 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
																				(((v83 as u64)) as *mut u32).write_unaligned((words2(v290)[last(&v249)] as u32));
																				v292 = fla((fp as u64).wrapping_add(6404), 8);
																				v293 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
																				(((v85 as u64)) as *mut u32).write_unaligned((words2(v293)[last(&v249)] as u32));
																				v295 = orr_r(v232, v249);
																				v298 = v295;
																				break 'b73;
																			} else {
																				break 'b59;
																			}
																		} else {
																			break 'b59;
																		}
																	} else {
																		break 'b59;
																	}
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														if v250 {
															'b76: {
																v302 = (fp as u64).wrapping_add(9216);
																core::ptr::copy((v52 as u64) as *const u8, (v302 as u64) as *mut u8, 80);
																v304 = (fp as u64).wrapping_add(9280);
																v305 = ((((v304 as u64)) as *const u8).read_unaligned() != 0);
																if v305 {
																	v313 = 0u32;
																	break 'b76;
																} else {
																	v309 = (((v302 as u64)) as *const u64).read_unaligned();
																	v311 = (((v309.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v313 = v311;
																	break 'b76;
																}
															}
															if v250 {
																if ((0u32 < v313)) {
																	(v315, v316, v317) = (v249, 0u32, v232);
																	'l83: loop {
																		'b92: {
																			v318 = i1e69263c0adb85d7(cx, fp.wrapping_add(9216), v315, v52, v316);
																			v320 = (((base_on(&v315, (v318.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
																			v322 = (((base_on(&v315, (v318.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
																			v323 = (v231 == 0u32);
																			if v323 {
																				'b90: {
																					v330 = (v322 == 2u32);
																					if v330 {
																						v337 = (((base_on(&v315, (v92 as u64)) as u64)) as *const u32).read_unaligned();
																						v339 = bsl_r(v315, splat(if ((v320 >= v337)) { u32::MAX } else { 0 }), splat(if v330 { u32::MAX } else { 0 }));
																						v342 = v339;
																						break 'b90;
																					} else {
																						v342 = splat(if v330 { u32::MAX } else { 0 });
																						break 'b90;
																					}
																				}
																				v343 = and_r(v342, splat(1));
																				v334 = v343;
																				break 'b92;
																			} else {
																				'b91: {
																					v332 = (v322 == 0u32);
																					if v332 {
																						v345 = (((base_on(&v315, (v92 as u64)) as u64)) as *const u32).read_unaligned();
																						v347 = bsl_r(v315, splat(if ((v320 == v345)) { u32::MAX } else { 0 }), splat(if v332 { u32::MAX } else { 0 }));
																						v350 = v347;
																						break 'b91;
																					} else {
																						v350 = splat(if v332 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v351 = and_r(v350, splat(1));
																				v334 = v351;
																				break 'b92;
																			}
																		}
																		v335 = cne_r(v334, R([vdupq_n_u32(0); 2]));
																		(v353, v354, v355) = (v315, 0u32, v335);
																		'l93: loop {
																			'b98: {
																				v356 = any(&v353);
																				if v356 {
																					'b99: {
																						v367 = (((v92 as u64)) as *const u32).read_unaligned();
																						v368 = (v354 < v367);
																						if v368 {
																							v371 = bsl_r(v353, v355, splat(if v368 { u32::MAX } else { 0 }));
																							v374 = v371;
																							break 'b99;
																						} else {
																							v374 = splat(if v368 { u32::MAX } else { 0 });
																							break 'b99;
																						}
																					}
																					v375 = v374;
																					v376 = and_r(v353, v375);
																					v377 = any(&v376);
																					if v377 {
																						v379 = v318.wrapping_add(8u64);
																						v383 = (((v379.wrapping_add(((2u32.wrapping_mul(v354) as u64))) as u64)) as *const u16).read_unaligned();
																						v384 = (v383 as u32);
																						v386 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v393 = bsl_r(v376, splat(if ((v384 == ((((v386.wrapping_shr(((4u32.wrapping_mul(v354) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v355);
																						v394 = bic_r(v376, v317);
																						v395 = any(&v394);
																						if v395 {
																							v398 = v354.wrapping_add(1u32);
																							(v353, v354, v355) = (v394, v398, v393);
																							continue 'l93;
																						} else {
																							v358 = v393;
																							break 'b98;
																						}
																					} else {
																						v358 = v355;
																						break 'b98;
																					}
																				} else {
																					v358 = v355;
																					break 'b98;
																				}
																			}
																			'b106: {
																				v359 = bic_r(v315, v317);
																				v361 = ceq_r(v358, R([vdupq_n_u32(0); 2]));
																				v362 = and_r(v359, v361);
																				v363 = bic_r(v359, v362);
																				v364 = bic_r(v363, v317);
																				v365 = any(&v364);
																				if v365 {
																					if v323 {
																						(((v87 as u64)) as *mut u32).write_unaligned(4u32);
																						i9365d35c17e8f036(cx, fp.wrapping_add(9216), v364, a0, v318);
																						v409 = orr_r(v317, v364);
																						v403 = v409;
																						break 'b106;
																					} else {
																						if v365 {
																							'b119: {
																								if v365 {
																									v434 = (((v92 as u64)) as *const u32).read_unaligned();
																									if ((0u32 < v434)) {
																										(v414, v415) = (splat64(2611923443488327891u64 as u64), 0u32);
																										'l122: loop {
																											v416 = ie346babcab6553d9(cx, fp.wrapping_add(9216), v364, a0, v415);
																											v418 = i5f71c87a360e750d(cx, fp.wrapping_add(9216), v364, v60, 0u32, v414, ((v416 as u64)));
																											if v365 {
																												v440 = v415.wrapping_add(1u32);
																												if v365 {
																													v443 = (((v92 as u64)) as *const u32).read_unaligned();
																													if ((v440 < v443)) {
																														(v414, v415) = (v418, v440);
																														continue 'l122;
																													} else {
																														v420 = v418;
																														break 'b119;
																													}
																												} else {
																													v420 = v418;
																													break 'b119;
																												}
																											} else {
																												v420 = v418;
																												break 'b119;
																											}
																										}
																									} else {
																										v420 = splat64(2611923443488327891u64 as u64);
																										break 'b119;
																									}
																								} else {
																									v420 = splat64(2611923443488327891u64 as u64);
																									break 'b119;
																								}
																							}
																							v421 = i67a8d0f39222a9ba(cx, fp.wrapping_add(9216), v364, v60, 0u32, v316, v420);
																							(((v87 as u64)) as *mut u32).write_unaligned(1u32);
																							(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v316);
																							(((v83 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v421, (32u64 as u32) % 64))))[last(&v364)] as u32));
																							v428 = (((v83 as u64)) as *const u32).read_unaligned();
																							(((v85 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v428 as u32), (lo::<2, 4>(v421))))[last(&v364)] as u32));
																							v432 = orr_r(v317, v364);
																							v403 = v432;
																							break 'b106;
																						} else {
																							v403 = v317;
																							break 'b106;
																						}
																					}
																				} else {
																					v403 = v317;
																					break 'b106;
																				}
																			}
																			v404 = bic_r(v315, v403);
																			v405 = any(&v404);
																			if v405 {
																				v449 = v316.wrapping_add(1u32);
																				if v405 {
																					if ((v449 < v313)) {
																						(v315, v316, v317) = (v404, v449, v403);
																						continue 'l83;
																					} else {
																						v298 = v403;
																						break 'b73;
																					}
																				} else {
																					v298 = v403;
																					break 'b73;
																				}
																			} else {
																				v298 = v403;
																				break 'b73;
																			}
																		}
																	}
																} else {
																	v298 = v232;
																	break 'b73;
																}
															} else {
																v298 = v232;
																break 'b73;
															}
														} else {
															v298 = v232;
															break 'b73;
														}
													}
													v299 = bic_r(v249, v298);
													v300 = any(&v299);
													if v300 {
														v457 = v231.wrapping_add(1u32);
														(v230, v231, v232) = (v299, v457, v298);
														continue 'l38;
													} else {
														v235 = v298;
														break 'b46;
													}
												} else {
													v235 = v232;
													break 'b46;
												}
											} else {
												v235 = v232;
												break 'b46;
											}
										}
										v236 = bic_r(v176, v235);
										v237 = any(&v236);
										if v237 {
											v461 = ceq_r(v193, splat(0u32 as u32));
											v462 = and_r(v236, v461);
											v463 = orr_r(v235, v462);
											v464 = bic_r(v236, v463);
											v465 = any(&v464);
											if v465 {
												(v470, v471, v472) = (v464, splat(v68 as u32), splat(v70 as u32));
												'l56: loop {
													'b68: {
														v473 = any(&v470);
														if v473 {
															v481 = clt_r(v471, v472);
															v482 = and_r(v470, v481);
															v483 = any(&v482);
															if v483 {
																v488 = add_r(v471, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v472, v471).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																v489 = i10016b5923642eab(cx, fp.wrapping_add(9216), v482, a0, v52, v488, v193);
																v491 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v489.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																v492 = and_r(v482, v491);
																v493 = bic_r(v482, v491);
																v495 = bsl_r(v492, add_r(v488, splat(1u32 as u32)), v471);
																v496 = bsl_r(v493, v488, v472);
																v497 = bic_r(v482, v463);
																(v470, v471, v472) = (v497, v495, v496);
																continue 'l56;
															} else {
																break 'b68;
															}
														} else {
															break 'b68;
														}
													}
													(((v87 as u64)) as *mut u32).write_unaligned(0u32);
													(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v193)[last(&v464)] as u32));
													(((v83 as u64)) as *mut u32).write_unaligned((words2(v471)[last(&v464)] as u32));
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
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1d28c938607e448(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i01a66ca8b14e4e38(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `same_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1d6e4a3e592ffc4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: u32;
	'b5: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			'b7: {
				if ((0u32 < a5)) {
					(v25, v26, v27, v28) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v29 = i623357a786526f15(cx, fp.wrapping_add(7680), v25, a0, splat(a1 as u32), a2, splat(v26 as u32));
						v30 = i1b6830a70e336d8d(cx, fp.wrapping_add(7680), v25, a3, a4, v26);
						v32 = ne64(v29, v30);
						v33 = and_r(v25, v32);
						v34 = bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v27);
						v35 = orr_r(v28, v33);
						v36 = bic_r(v25, v35);
						v37 = any(&v36);
						if v37 {
							v46 = v26.wrapping_add(1u32);
							if v37 {
								if ((v46 < a5)) {
									(v25, v26, v27, v28) = (v36, v46, v34, v35);
									continue 'l6;
								} else {
									(v39, v40) = (v35, v34);
									break 'b7;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b7;
							}
						} else {
							(v39, v40) = (v35, v34);
							break 'b7;
						}
					}
				} else {
					(v39, v40) = (v9, splat(if v12 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
			v23 = v42;
			break 'b5;
		} else {
			v21 = i5567a7794820c958(cx, fp.wrapping_add(0), v2, v13, a1, a2, a3, a4, a5);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

