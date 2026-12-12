//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_open_within`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i076b4608ccdaedff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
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
											v157 = ib340574ab32ddcd3(cx, fp.wrapping_add(6144), v150[0], v150[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v156[0], v156[1], v60[0], v60[1]);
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
												v185 = ib340574ab32ddcd3(cx, fp.wrapping_add(6144), v178[0], v178[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v184[0], v184[1], v60[0], v60[1]);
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
													v213 = ief75dd37d7f8eca2(cx, fp.wrapping_add(6144), v205[0], v205[1], a1[0], a1[1], a1[2], a1[3], v211[0], v211[1], v212[0], v212[1]);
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
														v252 = ief75dd37d7f8eca2(cx, fp.wrapping_add(6144), v244[0], v244[1], a1[0], a1[1], a1[2], a1[3], v250[0], v250[1], v251[0], v251[1]);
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
											v292 = i00d608c2da3e21ef(cx, fp.wrapping_add(6144), v288[0], v288[1], a1[0], a1[1], a1[2], a1[3], v276);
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
															ieefaba0c25e07ca2(cx, fp.wrapping_add(6144), v365[0], v365[1], a0[0], a0[1], a0[2], a0[3], v292[0], v292[1], v292[2], v292[3]);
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
																	v441 = ief75dd37d7f8eca2(cx, fp.wrapping_add(6144), v424[0], v424[1], a1[0], a1[1], a1[2], a1[3], v439[0], v439[1], v440[0], v440[1]);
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
																		v482 = ief75dd37d7f8eca2(cx, fp.wrapping_add(6144), v465[0], v465[1], a1[0], a1[1], a1[2], a1[3], v480[0], v480[1], v481[0], v481[1]);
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
			v55 = i6937377c5c1c9fd1(cx, fp.wrapping_add(0), v9[0], v9[1], v36, v40);
			v57 = splat(if v55 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v57;
}

/// `wv_map_set`, called.
pub(super) unsafe extern "C" fn i07b3dcb1c38e08b5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i80e85392a2f2b15c(cx, fp.wrapping_add(11264), v2[0], v2[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let mut b = bits(&v45); let mut o = [0; 8]; if b != 0 { let a = l64(v43);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = iffa8f1cb01def9c1(cx, fp.wrapping_add(11264), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a4[0], a4[1], v50[0], v50[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let mut b = bits(&v68); if b != 0 { let a = l64(v43); let xs = words2(a8);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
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

/// `rl_cell`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i07d23125b72c4fda(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<4>;
	let mut v54: u64;
	let mut v101: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v102: u64;
	let mut v68: R<4>;
	let mut v103: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i5d2fa4280fb0cc1e(cx, fp.wrapping_add(9216), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a5[0], a5[1]);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i11d3dffd7bfad631(cx, fp.wrapping_add(9216), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a4[0], a4[1], v31[0], v31[1]);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla((fp as u64).wrapping_add(7168), 4);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v101 = v54.wrapping_shl(5u64 as u32);
							v55 = add64(v52, splat64(v101 as u64));
							v57 = { let c0: R<2> = splat(11u32.wrapping_add(v51) as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(9216), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a4[0], a4[1], c0[0], c0[1]) };
							{ let v: R<4> = v57; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v46, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v46, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 4);
				v102 = (fp as u64).wrapping_add(7168);
				v68 = fla((fp as u64).wrapping_add(8192), 4);
				v103 = (fp as u64).wrapping_add(8192);
				v69 = ie1447eafebe94c1f(cx, fp.wrapping_add(9216), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], v66[0], v66[1], v102, v103);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v89 = iac68457e1027d9d1(cx, fp.wrapping_add(9216), v75[0], v75[1], a0[0], a0[1], a0[2], a0[3], v88[0], v88[1]);
					v90 = fla((fp as u64).wrapping_add(8320), 4);
					v91 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 2])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i9176daa2b2179cbc(cx, fp.wrapping_add(0), v1[0], v1[1], v20, v24, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `chains_place_items_inner`, called.
pub(super) unsafe extern "C" fn i080834421e505dee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i8de33ad058794304(cx, fp.wrapping_add(27136), v57[0], v57[1], v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i70257d844742a98a(cx, fp.wrapping_add(28672), v108[0], v108[1], v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v57[0], v57[1], v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v57[0], v57[1]);
		return ;
	} else {
		return ;
	}
}

/// `sk_vput`, called.
pub(super) unsafe extern "C" fn i0815ca63a67e0b8b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `fx_of`, called.
pub(super) unsafe extern "C" fn i081d401539a55405(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	v3 = k;
	v23 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(3584);
	v29 = a7.wrapping_add(v28);
	(((v29.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v29.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v29.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v29.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v29.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v29.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v29.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v23);
	(((v29.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v25);
	(((v29.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v27);
	(((v29.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `probe_order`, called.
pub(super) unsafe extern "C" fn i08263d181d9902d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v7: R<2>;
	let mut v13: R<2>;
	let mut v28: u64;
	let mut v29: i64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v47: i64;
	let mut v50: i32;
	let mut v60: i64;
	let mut v63: i32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: u32;
	let mut v72: u32;
	let mut v92: i64;
	let mut v93: i64;
	let mut v94: bool;
	let mut v97: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v82: u32;
	let mut v86: u32;
	let mut v177: u32;
	let mut v318: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v101: bool;
	let mut v128: i64;
	let mut v129: i64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v184: u64;
	let mut v185: u32;
	let mut v192: u64;
	let mut v328: R<2>;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v343: bool;
	let mut v108: i64;
	let mut v109: i64;
	let mut v110: bool;
	let mut v113: bool;
	let mut v186: i64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v195: i64;
	let mut v198: i32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v117: u32;
	let mut v121: u32;
	let mut v209: u32;
	let mut v217: R<2>;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v228: R<2>;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v118: u32;
	let mut v119: bool;
	let mut v224: u8;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v137: bool;
	let mut v153: u32;
	let mut v156: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v261: R<2>;
	let mut v369: R<2>;
	let mut v144: i64;
	let mut v145: i64;
	let mut v146: bool;
	let mut v149: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v269: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v249: u32;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v287: R<2>;
	let mut v292: bool;
	let mut v170: u32;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	'b5: {
		v7 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (a1 as i64);
		v33 = (v29.wrapping_sub(((v28 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v34 = v33.wrapping_add(40u32);
		v38 = (((v28.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v33.wrapping_add(56u32);
		v43 = (((v28.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = a0.wrapping_add(340u64);
		v47 = (((v34 & ((!3u32)))) as i64);
		v50 = (((v28.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
		(((v44 as u64)) as *mut u32).write_unaligned(((v47.wrapping_add((((v50 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v43 != 0u32)) {
			'b6: {
				v60 = (((v39 & ((!7u32)))) as i64);
				v63 = (((v28.wrapping_add(((v39 as u64))) as u64)) as *const i32).read_unaligned();
				v67 = (v60.wrapping_add((((v63 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v68 = (0u32 < v43);
				if v68 {
					v92 = (((v28.wrapping_add(((v67.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v93 = i6362cfe443918932(cx, fp.wrapping_add(4608), v7[0], v7[1], a0, 0u32);
					v94 = (v92 < v93);
					v97 = v94;
					break 'b6;
				} else {
					v97 = v68;
					break 'b6;
				}
			}
			'b15: {
				if v97 {
					v82 = 0u32;
					'l14: loop {
						v83 = v82.wrapping_add(1u32);
						v84 = any(&v7);
						if v84 {
							'b36: {
								v101 = (v83 < v43);
								if v101 {
									v108 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v83)) as u64))) as u64)) as *const i64).read_unaligned();
									v109 = i6362cfe443918932(cx, fp.wrapping_add(4608), v7[0], v7[1], a0, 0u32);
									v110 = (v108 < v109);
									v113 = v110;
									break 'b36;
								} else {
									v113 = v101;
									break 'b36;
								}
							}
							if v113 {
								v82 = v83;
								continue 'l14;
							} else {
								v86 = v83;
								break 'b15;
							}
						} else {
							v86 = v83;
							break 'b15;
						}
					}
				} else {
					v86 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v87 = (v86 < v43);
				if v87 {
					v128 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v86)) as u64))) as u64)) as *const i64).read_unaligned();
					v129 = i6362cfe443918932(cx, fp.wrapping_add(4608), v7[0], v7[1], a0, 0u32);
					v130 = (v128 == v129);
					v133 = v130;
					break 'b31;
				} else {
					v133 = v87;
					break 'b31;
				}
			}
			'b49: {
				if v133 {
					v117 = v86;
					'l48: loop {
						v118 = v117.wrapping_add(1u32);
						v119 = any(&v7);
						if v119 {
							'b73: {
								v137 = (v118 < v43);
								if v137 {
									v144 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v118)) as u64))) as u64)) as *const i64).read_unaligned();
									v145 = i6362cfe443918932(cx, fp.wrapping_add(4608), v7[0], v7[1], a0, 0u32);
									v146 = (v144 == v145);
									v149 = v146;
									break 'b73;
								} else {
									v149 = v137;
									break 'b73;
								}
							}
							if v149 {
								v117 = v118;
								continue 'l48;
							} else {
								v121 = v118;
								break 'b49;
							}
						} else {
							v121 = v118;
							break 'b49;
						}
					}
				} else {
					v121 = v86;
					break 'b49;
				}
			}
			'b69: {
				if ((v86 > 0u32)) {
					v153 = v86.wrapping_sub(1u32);
					v156 = v153;
					break 'b69;
				} else {
					v156 = 0u32;
					break 'b69;
				}
			}
			'b82: {
				v158 = ((v156 as u64)).wrapping_mul(64u64);
				v160 = ((v121 as u64)).wrapping_mul(64u64);
				v161 = (v38 as u64);
				if ((v158 < v161)) {
					v164 = (v158 as u32);
					v167 = v164;
					break 'b82;
				} else {
					v167 = v38;
					break 'b82;
				}
			}
			if ((v160 < v161)) {
				v170 = (v160 as u32);
				(v71, v72) = (v170, v167);
				break 'b5;
			} else {
				(v71, v72) = (v38, v167);
				break 'b5;
			}
		} else {
			(v71, v72) = (v38, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v33.wrapping_add(72u32);
		v79 = (((v28.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			if ((v71 <= v79)) {
				v177 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				if ((v177 >= v74)) {
					'b33: {
						if ((0u32 < v74)) {
							(v184, v185) = (2685821657736338717u64, 0u32);
							'l32: loop {
								v186 = i6362cfe443918932(cx, fp.wrapping_add(4608), v7[0], v7[1], a0, v185);
								v189 = ((v184 ^ ((v186 as u64)))).wrapping_mul(15485907386658061715u64);
								v190 = any(&v7);
								if v190 {
									v209 = v185.wrapping_add(1u32);
									if v190 {
										if ((v209 < v74)) {
											(v184, v185) = (v189, v209);
											continue 'l32;
										} else {
											v192 = v189;
											break 'b33;
										}
									} else {
										v192 = v189;
										break 'b33;
									}
								} else {
									v192 = v189;
									break 'b33;
								}
							}
						} else {
							v192 = 2685821657736338717u64;
							break 'b33;
						}
					}
					'b53: {
						v195 = (((v75 & ((!0u32)))) as i64);
						v198 = (((v28.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
						v202 = (v195.wrapping_add((((v198 as i64)).wrapping_mul((1i64 as i64)))) as u32);
						v204 = (v192.wrapping_shr(56u64 as u32) as u32);
						if ((v72 < v71)) {
							(v217, v218, v219, v220) = (v7, v72, splat(v71 as u32), v13);
							'l52: loop {
								'b70: {
									v224 = (((base_on(&v217, (v28.wrapping_add(((v202.wrapping_add(v218) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
									v226 = (((v224 as u32)) == v204);
									if v226 {
										v236 = if327c4de200a415d(cx, fp.wrapping_add(4608), v217[0], v217[1], a0, v218, v74);
										v238 = bsl_r(v217, ceq_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
										v241 = v238;
										break 'b70;
									} else {
										v241 = splat(if v226 { u32::MAX } else { 0 });
										break 'b70;
									}
								}
								v242 = v241;
								v243 = and_r(v217, v242);
								v244 = bsl_r(v243, splat(v218 as u32), v219);
								v245 = orr_r(v220, v243);
								v246 = bic_r(v217, v245);
								v247 = any(&v246);
								if v247 {
									v249 = v218.wrapping_add(1u32);
									if v247 {
										if ((v249 < v71)) {
											(v217, v218, v219, v220) = (v246, v249, v244, v245);
											continue 'l52;
										} else {
											v228 = v244;
											break 'b53;
										}
									} else {
										v228 = v244;
										break 'b53;
									}
								} else {
									v228 = v244;
									break 'b53;
								}
							}
						} else {
							v228 = splat(v71 as u32);
							break 'b53;
						}
					}
					'b72: {
						v230 = clt_r(v228, splat(v71 as u32));
						v231 = and_r(v7, v230);
						v232 = any(&v231);
						if v232 {
							v257 = add_r(v228, splat(1u32 as u32));
							v258 = bsl_r(v231, v257, v228);
							(v267, v268) = (v231, v258);
							'l71: loop {
								'b87: {
									v269 = any(&v267);
									if v269 {
										v271 = clt_r(v268, splat(v71 as u32));
										v272 = v271;
										v273 = and_r(v267, v272);
										v274 = add_r(splat(v202 as u32), v268);
										v277 = ld_u8(base_on(&v273, 0u64.wrapping_add((v28 as u64))), ix_on(v273, v274), 1);
										v281 = and_r(v271, ceq_r(v277, splat(v204 as u32)));
										v282 = and_r(v267, v281);
										v283 = any(&v282);
										if v283 {
											v287 = bsl_r(v282, add_r(v268, splat(1u32 as u32)), v268);
											(v267, v268) = (v282, v287);
											continue 'l71;
										} else {
											(v290, v291) = (v231, v268);
											break 'b87;
										}
									} else {
										(v290, v291) = (v231, v268);
										break 'b87;
									}
								}
								'l87: loop {
									v292 = any(&v290);
									if v292 {
										'b96: {
											v294 = cgt_r(v291, v257);
											v295 = v294;
											v296 = and_r(v290, v295);
											v297 = any(&v296);
											if v297 {
												v301 = { let c0: R<2> = sub_r(v291, splat(1u32 as u32)); i7cd009f0c06846dc(cx, fp.wrapping_add(4608), v296[0], v296[1], a0, c0[0], c0[1], v74) };
												v303 = bsl_r(v296, cne_r(v301, splat((0i64 as i32) as u32)), v294);
												v306 = v303;
												break 'b96;
											} else {
												v306 = v294;
												break 'b96;
											}
										}
										v307 = v306;
										v308 = and_r(v290, v307);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, sub_r(v291, splat(1u32 as u32)), v291);
											(v290, v291) = (v308, v312);
											continue 'l87;
										} else {
											v261 = v291;
											break 'b72;
										}
									} else {
										v261 = v291;
										break 'b72;
									}
								}
							}
						} else {
							v261 = v228;
							break 'b72;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v7)] as u32));
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v7)] as u32));
					return ;
				} else {
					(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
					break 'b13;
				}
			} else {
				(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
				break 'b13;
			}
		} else {
			(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v318 = any(&v315);
			if v318 {
				v321 = clt_r(v316, v317);
				v322 = and_r(v315, v321);
				v323 = any(&v322);
				if v323 {
					v328 = add_r(v316, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v317, v316).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v330 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
					v331 = { let c0: R<2> = splat(v330 as u32); i9f1eb8593089541a(cx, fp.wrapping_add(4608), v322[0], v322[1], a0, v328[0], v328[1], c0[0], c0[1]) };
					v333 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v331.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v334 = and_r(v322, v333);
					v335 = bic_r(v322, v333);
					v337 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v316);
					v338 = bsl_r(v335, v328, v317);
					(v315, v316, v317) = (v322, v337, v338);
					continue 'l13;
				} else {
					(v341, v342) = (v7, v316);
					break 'b28;
				}
			} else {
				(v341, v342) = (v7, v316);
				break 'b28;
			}
		}
		'l28: loop {
			'b45: {
				v343 = any(&v341);
				if v343 {
					'b54: {
						v350 = clt_r(v342, splat(v38 as u32));
						v351 = v350;
						v352 = and_r(v341, v351);
						v353 = any(&v352);
						if v353 {
							v357 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v358 = i7cd009f0c06846dc(cx, fp.wrapping_add(4608), v352[0], v352[1], a0, v342[0], v342[1], v357);
							v360 = bsl_r(v352, ceq_r(v358, splat((0i64 as i32) as u32)), v350);
							v363 = v360;
							break 'b54;
						} else {
							v363 = v350;
							break 'b54;
						}
					}
					v364 = v363;
					v365 = and_r(v341, v364);
					v366 = any(&v365);
					if v366 {
						v369 = bsl_r(v365, add_r(v342, splat(1u32 as u32)), v342);
						(v341, v342) = (v365, v369);
						continue 'l28;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v316)[last(&v7)] as u32));
			(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v342)[last(&v7)] as u32));
			return ;
		}
	}
}

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn i085b06046a40101f(cx: Cx) {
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
	i3060a4e21c05da3d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_f16_size`, called.
pub(super) unsafe extern "C" fn i0873da9754c3a787(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = ibe76eef8ba76e637(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, a1, a2, 0u32, a3[0], a3[1]);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `runs_index`, called.
pub(super) unsafe extern "C" fn i089cef7ceae86991(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v154: R<2>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v164: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v213: R<2>;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v133: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v251: bool;
	let mut v217: R<4>;
	let mut v219: R<4>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v347: R<2>;
	let mut v209: u32;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v301: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v321: R<2>;
	let mut v325: u32;
	v16 = k;
	v20 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v16) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v16, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i90f4d47264aaa9f4(cx, fp.wrapping_add(5120), v16[0], v16[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v16);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v16);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		v54 = add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
		(v58, v59, v60, v61, v62, v63) = (v16, splat64(0u64 as u64), v52, splat(if false { u32::MAX } else { 0 }), v20, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v64 = any(&v58);
				if v64 {
					v79 = lt64(v59, v54);
					v80 = and_r(v58, v79);
					v81 = any(&v80);
					if v81 {
						'b13: {
							v86 = add64(v48, mul64(cat_w(v60, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v87 = { let mut b = bits(&v80); let mut o = [0; 8]; if b != 0 { let a = l64(v86);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v89 = ceq_r(v87, splat(0u32 as u32));
							v90 = and_r(v80, v89);
							v91 = any(&v90);
							if v91 {
								v95 = { let mut b = bits(&v90); let mut o = [0; 8]; if b != 0 { let a = l64(v86); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
								v96 = bsl_r(v90, v95, v87);
								v98 = ceq_r(v96, splat(0u32 as u32));
								v99 = and_r(v90, v98);
								v100 = bsl_r(v99, splat(if true { u32::MAX } else { 0 }), v61);
								v101 = orr_r(v62, v99);
								v102 = bic_r(v90, v101);
								v103 = ceq_r(v96, splat(4294967295u32 as u32));
								v106 = and_r(v103, clt_r(v63, splat(64u32 as u32)));
								v107 = and_r(v102, v106);
								v109 = bsl_r(v107, add_r(v63, splat(1u32 as u32)), v63);
								(v112, v113, v114, v115, v116) = (v101, v107, v96, v109, v100);
								break 'b13;
							} else {
								(v112, v113, v114, v115, v116) = (v62, v20, v87, v63, v61);
								break 'b13;
							}
						}
						'b24: {
							v117 = bic_r(v80, v112);
							v118 = bic_r(v117, v113);
							v119 = any(&v118);
							if v119 {
								'b29: {
									v121 = cne_r(v114, splat(0u32 as u32));
									v123 = and_r(v121, cne_r(v114, splat(4294967295u32 as u32)));
									v124 = v123;
									v125 = and_r(v118, v124);
									v126 = any(&v125);
									if v126 {
										v136 = { let c0: R<2> = sub_r(v114, splat(1u32 as u32)); icb92146173107b10(cx, fp.wrapping_add(5120), v125[0], v125[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a1[0], a1[1]) };
										v137 = bsl_r(v125, v136, v123);
										v140 = v137;
										break 'b29;
									} else {
										v140 = v123;
										break 'b29;
									}
								}
								v141 = v140;
								v142 = and_r(v118, v141);
								v143 = orr_r(v112, v142);
								v144 = bic_r(v118, v143);
								v145 = bic_r(v144, v113);
								v148 = bsl_r(v145, and_r(add_r(v60, splat(1u32 as u32)), v50), v60);
								v150 = bsl_w(v145, add64(v59, splat64(1u64 as u64)), v59);
								v151 = bsl_r(v145, splat(0u32 as u32), v115);
								(v129, v130, v131, v132) = (v143, v150, v148, v151);
								break 'b24;
							} else {
								(v129, v130, v131, v132) = (v112, v59, v60, v115);
								break 'b24;
							}
						}
						v133 = bic_r(v80, v129);
						(v58, v59, v60, v61, v62, v63) = (v133, v130, v131, v116, v129, v132);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v67 = lda_u64(add64(a0, splat64(608u64 as u64)), v16);
				v69 = mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
				sta_u32_o(add64(a0, add64(v67, v69)), v16, v60);
				v74 = v61;
				v75 = and_r(v16, v74);
				v76 = any(&v75);
				if v76 {
					v154 = lda_u32(add64(a0, splat64(344u64 as u64)), v75);
					(v162, v163) = (v75, 0u32);
					'l14: loop {
						v164 = any(&v162);
						if v164 {
							v167 = clt_r(splat(v163 as u32), v154);
							v168 = and_r(v162, v167);
							v169 = any(&v168);
							if v169 {
								'b36: {
									v176 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v163)) as u64)) as u64)), v168);
									v178 = eq64(v176, splat64(0u64 as u64));
									v179 = and_r(v168, v178);
									v180 = bic_r(v168, v179);
									v181 = any(&v180);
									if v181 {
										v185 = add64(a0, v176);
										v186 = { let c0: R<2> = splat(v163 as u32); i8cfc09f404f41556(cx, fp.wrapping_add(5120), v180[0], v180[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
										v194 = add64(v185, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v186, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v196 = { let mut b = bits(&v180); let mut o = [0; 8]; if b != 0 { let a = l64(v194); let xs = words2(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), v54)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v69)), v180, v196);
										break 'b36;
									} else {
										break 'b36;
									}
								}
								if v169 {
									v209 = v163.wrapping_add(1u32);
									(v162, v163) = (v168, v209);
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			'b28: {
				v158 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v159 = and_r(v16, v158);
				v160 = any(&v159);
				if v160 {
					v213 = lda_u32(add64(a0, splat64(344u64 as u64)), v159);
					(v249, v250) = (v159, 0u32);
					'l27: loop {
						v251 = any(&v249);
						if v251 {
							v254 = clt_r(splat(v250 as u32), v213);
							v255 = and_r(v249, v254);
							v256 = any(&v255);
							if v256 {
								'b44: {
									v259 = { let c0: R<2> = splat(v250 as u32); i8cfc09f404f41556(cx, fp.wrapping_add(5120), v255[0], v255[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
									v260 = v259;
									v264 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v250) as u64)) as u64)), v255);
									v266 = ceq_r(v264, splat(1u32 as u32));
									v267 = v260;
									v269 = eor_r(v267, splat64(9223372036854775808u64 as u64));
									v270 = v266;
									v271 = bic_r(v255, v270);
									v272 = lo::<2, 4>(v269);
									v276 = bsl_r(v271, eor_r(((lo::<2, 4>(v267))), splat(2147483648u32 as u32)), v272);
									v279 = bsl_r(v271, splat(0u32 as u32), (lo::<2, 4>(shr64(v269, (32u64 as u32) % 64))));
									v280 = add64(a0, splat64(776u64 as u64));
									v283 = add64(v280, splat64(((16u32.wrapping_mul(v250) as u64)) as u64));
									v284 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v283);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v286 = clt_r(v276, v284);
									v287 = and_r(v255, v286);
									v288 = any(&v287);
									if v288 {
										{ let mut b = bits(&v287); if b != 0 { let a = l64(v283); let xs = words2(v276);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
										break 'b44;
									} else {
										break 'b44;
									}
								}
								'b47: {
									v294 = add64(v283, splat64(4u64 as u64));
									v295 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v294);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v297 = cgt_r(v276, v295);
									v298 = and_r(v255, v297);
									v299 = any(&v298);
									if v299 {
										{ let mut b = bits(&v298); if b != 0 { let a = l64(v294); let xs = words2(v276);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b47;
									} else {
										break 'b47;
									}
								}
								'b50: {
									v304 = add64(v283, splat64(8u64 as u64));
									v305 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v304);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v307 = clt_r(v279, v305);
									v308 = and_r(v255, v307);
									v309 = any(&v308);
									if v309 {
										{ let mut b = bits(&v308); if b != 0 { let a = l64(v304); let xs = words2(v279);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
										break 'b50;
									} else {
										break 'b50;
									}
								}
								'b53: {
									v314 = add64(v283, splat64(12u64 as u64));
									v315 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v314);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v317 = cgt_r(v279, v315);
									v318 = and_r(v255, v317);
									v319 = any(&v318);
									if v319 {
										{ let mut b = bits(&v318); if b != 0 { let a = l64(v314); let xs = words2(v279);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b53;
									} else {
										break 'b53;
									}
								}
								if v256 {
									v325 = v250.wrapping_add(1u32);
									(v249, v250) = (v255, v325);
									continue 'l27;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						} else {
							break 'b28;
						}
					}
				} else {
					break 'b28;
				}
			}
			'b39: {
				v217 = lda_u64(add64(a0, splat64(624u64 as u64)), v16);
				v219 = add64(a0, v217);
				v222 = add64(v219, mul64(cat_w(v60, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v224 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = l64(v222); let xs = words2(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v227 = v224;
				v228 = ceq_r(v227, splat((0i64 as i32) as u32));
				v231 = and_r(v228, cne_r(a2, splat((0i64 as i32) as u32)));
				v232 = bic_r(v16, v231);
				v233 = bsl_r(v232, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v234 = cne_r(v227, splat((0i64 as i32) as u32));
				v238 = and_r(v234, ceq_r(add_r(v227, a2), splat((0i64 as i32) as u32)));
				v239 = bic_r(v16, v238);
				v243 = sub_r(v233, bsl_r(v239, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v245 = cne_r(v243, splat((0i64 as i32) as u32));
				v246 = and_r(v16, v245);
				v247 = any(&v246);
				if v247 {
					v328 = add64(a0, splat64(644u64 as u64));
					{ let mut b = bits(&v246); if b != 0 { let a = l64(v328); let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b39;
				} else {
					break 'b39;
				}
			}
			v334 = mul64(v44, sx64(a2));
			v335 = add64(a0, splat64(636u64 as u64));
			v336 = lo::<2, 4>(v334);
			v337 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = l64(v335); let xs = words2(v336);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v340 = clt_r(add_r(v337, v336), v337);
			v341 = bic_r(v16, v340);
			v342 = bsl_r(v341, splat(0u32 as u32), splat(1u32 as u32));
			v343 = add64(a0, splat64(640u64 as u64));
			{ let mut b = bits(&v16); if b != 0 { let a = l64(v343); let xs = words2(add_r((lo::<2, 4>(shr64(v334, (32u64 as u32) % 64))), v342));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			return ;
		}
	} else {
		i63df5cde2b985d64(cx, fp.wrapping_add(0), v16[0], v16[1], v38, a1[0], a1[1], a2[0], a2[1]);
		return ;
	}
}

