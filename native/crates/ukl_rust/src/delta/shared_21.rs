//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_open`, called.
pub(super) unsafe fn i43f237734ba94b33(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v13: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: u64;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v141: R<4>;
	let mut v150: R<4>;
	let mut v151: i64;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v183: u32;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: u64;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v255: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v257: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v295: R<4>;
	let mut v297: u64;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v308: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v312: R<4>;
	let mut v313: i64;
	let mut v314: R<4>;
	let mut v315: u64;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v323: R<4>;
	let mut v327: R<4>;
	let mut v348: R<4>;
	let mut v350: R<4>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v360: R<2>;
	let mut v529: bool;
	let mut v332: u64;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v337: R<4>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v367: bool;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v511: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v375: u32;
	let mut v376: R<4>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: u32;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v408: R<2>;
	let mut v425: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: u64;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v452: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v507: R<2>;
	let mut v491: u32;
	let mut v475: R<4>;
	let mut v468: R<4>;
	let mut v469: u32;
	let mut v476: R<4>;
	let mut v477: u32;
	let mut v478: R<4>;
	let mut v485: u32;
	let mut v489: R<2>;
	let mut v470: R<4>;
	let mut v471: i64;
	let mut v473: R<4>;
	let mut v497: u32;
	let mut v500: u32;
	'b3: {
		v13 = k;
		v43 = fla((cx.fp as u64).wrapping_add(512), 80);
		v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
		ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 7] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v13)] as u32));
		v53 = a0.wrapping_add(316u64);
		v54 = fla((cx.fp as u64).wrapping_add(564), 80);
		v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words2(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla((cx.fp as u64).wrapping_add(556), 80);
		v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words2(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla((cx.fp as u64).wrapping_add(560), 80);
		v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla((cx.fp as u64).wrapping_add(576), 80);
			v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v151 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 2])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words2(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = ia9f6f4cef8dd5b28(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v175 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
					v178 = v175;
					break 'b20;
				} else {
					v178 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v179 = v178;
				v180 = and_r(v101, v179);
				v181 = any(&v180);
				if v181 {
					v183 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v183);
					v185 = orr_r(v100, v180);
					v188 = v185;
					break 'b25;
				} else {
					v188 = v100;
					break 'b25;
				}
			}
			v189 = bic_r(v101, v188);
			v190 = any(&v189);
			if v190 {
				v192 = ic8e0b9254de75a89(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v189, splat64(a0 as u64), v43);
				v193 = v192;
				v194 = and_r(v189, v193);
				v195 = orr_r(v188, v194);
				v196 = bic_r(v189, v195);
				v197 = any(&v196);
				if v197 {
					v200 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v200 == 0u32)) {
						return ;
					} else {
						if v197 {
							(v208, v209) = (v196, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v210 = any(&v208);
									if v210 {
										'b40: {
											v212 = (((v72 as u64)) as *const u32).read_unaligned();
											v213 = clt_r(v209, splat(v212 as u32));
											v214 = v213;
											v215 = and_r(v208, v214);
											v216 = fla((cx.fp as u64).wrapping_add(568), 80);
											v217 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
											v219 = and_r(v213, clt_r(v209, v217));
											v220 = v219;
											v221 = and_r(v208, v220);
											v222 = any(&v221);
											if v222 {
												v225 = fla((cx.fp as u64).wrapping_add(536), 80);
												v226 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
												v229 = lda_u8(add64(v226, cat_w(v209, R([vdupq_n_u32(0); 2]))), v221);
												v230 = v229;
												v232 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v239 = bsl_r(v221, ceq_r(v230, and_r((lo::<2, 4>(shrv64(splat64(v232 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v209), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v219);
												v242 = v239;
												break 'b40;
											} else {
												v242 = v219;
												break 'b40;
											}
										}
										v243 = v242;
										v244 = and_r(v208, v243);
										v245 = any(&v244);
										if v245 {
											v248 = bsl_r(v244, add_r(v209, splat(1u32 as u32)), v209);
											v249 = bic_r(v244, v195);
											(v208, v209) = (v249, v248);
											continue 'l34;
										} else {
											(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
											break 'b39;
										}
									} else {
										(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v255 = any(&v252);
										if v255 {
											v261 = clt_r(v253, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v252, v262);
											v264 = (((base_on(&v263, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v267 = and_r(v261, clt_r(v209, splat(v264 as u32)));
											v268 = and_r(v252, v267);
											v269 = any(&v268);
											if v269 {
												'b54: {
													v272 = ceq_r(v253, splat(1u32 as u32));
													v273 = v272;
													v274 = and_r(v268, v273);
													v275 = (((base_on(&v274, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v277 = and_r(v272, splat(if ((v275 == 1u32)) { u32::MAX } else { 0 }));
													v278 = v277;
													v279 = and_r(v268, v278);
													v280 = fla((cx.fp as u64).wrapping_add(544), 80);
													v281 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v283 = and_r(v277, ne64(v281, splat64(0u64 as u64)));
													v284 = v283;
													v285 = and_r(v268, v284);
													v286 = fla((cx.fp as u64).wrapping_add(552), 80);
													v287 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
													v290 = and_r(v283, cne_r(v287, splat(2u32 as u32)));
													v291 = and_r(v268, v290);
													v292 = any(&v291);
													if v292 {
														v295 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
														v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v301 = ibe85655c711fee99(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v291, v295, splat(((((v297.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v303 = ne64(v301, splat64(0u64 as u64));
														v304 = and_r(v291, v303);
														v305 = any(&v304);
														if v305 {
															'b62: {
																v312 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v313 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, a0, 0u32);
																v314 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v315 = (l64(v301)[first(&v304) & 7] as u64);
																v317 = eq64(v301, splat64(v315 as u64));
																v318 = bic_r(v304, v317);
																v319 = any(&v318);
																if v319 {
																	i9068ca621a4b61de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v301, splat64(v313 as u64));
																	v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																} else {
																	i6aa93d630b3c1e19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v315, v313);
																	v327 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v304, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v332 = a0.wrapping_add(340u64);
															v334 = add64(v301, splat64(136u64 as u64));
															v335 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
															v337 = sub64(v334, v335);
															(((v332 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(({ let w0 = l64(v337); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v304)] as u32));
															v341 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words2(v341)[last(&v304)] as u32));
															v343 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v344 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words2(v344)[last(&v304)] as u32));
															v346 = orr_r(v254, v304);
															v308 = v346;
															break 'b54;
														} else {
															v308 = v254;
															break 'b54;
														}
													} else {
														v308 = v254;
														break 'b54;
													}
												}
												'b64: {
													v309 = bic_r(v268, v308);
													v310 = any(&v309);
													if v310 {
														v348 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v309, 80);
														v350 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v351 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v352 = v351;
														v353 = bic_r(v309, v352);
														v354 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v356 = lda_u32(add64(v354, splat64(36u64 as u64)), v353);
														v357 = bsl_r(v353, v356, splat(0u32 as u32));
														(v364, v365, v366) = (v309, splat(0u32 as u32), v308);
														'l63: loop {
															v367 = any(&v364);
															if v367 {
																v370 = clt_r(v365, v357);
																v371 = and_r(v364, v370);
																v372 = any(&v371);
																if v372 {
																	v375 = (words2(v365)[first(&v371) & 7] as u32);
																	v376 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v371, v43, v375);
																	v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v371);
																	v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v371);
																	v382 = ceq_r(v253, splat(0u32 as u32));
																	v383 = and_r(v371, v382);
																	v384 = bic_r(v371, v382);
																	v385 = ceq_r(v380, splat(2u32 as u32));
																	v386 = v385;
																	v387 = and_r(v383, v386);
																	v388 = (((base_on(&v387, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v391 = and_r(and_r(v385, cge_r(v378, splat(v388 as u32))), splat(1));
																	v392 = ceq_r(v380, splat(0u32 as u32));
																	v393 = v392;
																	v394 = and_r(v384, v393);
																	v395 = (((base_on(&v394, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v400 = cne_r(bsl_r(v384, and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1)), v391), R([vdupq_n_u32(0); 2]));
																	(v403, v404, v405) = (v371, splat(0u32 as u32), v400);
																	'l76: loop {
																		'b81: {
																			v406 = any(&v403);
																			if v406 {
																				v417 = (((v72 as u64)) as *const u32).read_unaligned();
																				v420 = and_r(clt_r(v404, splat(v417 as u32)), v405);
																				v421 = and_r(v403, v420);
																				v422 = any(&v421);
																				if v422 {
																					v425 = add64(v376, splat64(8u64 as u64));
																					v429 = lda_u16(add64(v425, cat_w(mul_r(splat(2u32 as u32), v404), R([vdupq_n_u32(0); 2]))), v421);
																					v430 = v429;
																					v432 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v439 = bsl_r(v421, ceq_r(v430, and_r((lo::<2, 4>(shrv64(splat64(v432 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v404), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v405);
																					v440 = bic_r(v421, v366);
																					v441 = any(&v440);
																					if v441 {
																						v445 = bsl_r(v440, add_r(v404, splat(1u32 as u32)), v404);
																						(v403, v404, v405) = (v440, v445, v439);
																						continue 'l76;
																					} else {
																						v408 = v439;
																						break 'b81;
																					}
																				} else {
																					v408 = v405;
																					break 'b81;
																				}
																			} else {
																				v408 = v405;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v409 = bic_r(v371, v366);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 2]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v366);
																			v415 = any(&v414);
																			if v415 {
																				'b89: {
																					v448 = and_r(v414, v382);
																					v449 = any(&v448);
																					if v449 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i5e65e7ad03410ddc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v448, splat64(a0 as u64), v376);
																						v458 = orr_r(v366, v448);
																						v461 = v458;
																						break 'b89;
																					} else {
																						v461 = v366;
																						break 'b89;
																					}
																				}
																				v462 = bic_r(v414, v412);
																				v463 = bic_r(v462, v461);
																				v464 = any(&v463);
																				if v464 {
																					'b98: {
																						if v464 {
																							v491 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v491)) {
																								(v468, v469) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																									v471 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, a0, v469);
																									v473 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v470, 0u32, v468, splat64(((v471 as u64)) as u64));
																									if v464 {
																										v497 = v469.wrapping_add(1u32);
																										if v464 {
																											v500 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v497 < v500)) {
																												(v468, v469) = (v473, v497);
																												continue 'l99;
																											} else {
																												v475 = v473;
																												break 'b98;
																											}
																										} else {
																											v475 = v473;
																											break 'b98;
																										}
																									} else {
																										v475 = v473;
																										break 'b98;
																									}
																								}
																							} else {
																								v475 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v475 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v476 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																					v477 = (words2(v365)[first(&v463) & 7] as u32);
																					v478 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v476, 0u32, v477, v475);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v365)[last(&v463)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v478, (32u64 as u32) % 64))))[last(&v463)] as u32));
																					v485 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v485 as u32), (lo::<2, 4>(v478))))[last(&v463)] as u32));
																					v489 = orr_r(v461, v463);
																					v452 = v489;
																					break 'b88;
																				} else {
																					v452 = v461;
																					break 'b88;
																				}
																			} else {
																				v452 = v366;
																				break 'b88;
																			}
																		}
																		v453 = bic_r(v371, v452);
																		v454 = any(&v453);
																		if v454 {
																			v507 = bsl_r(v453, add_r(v365, splat(1u32 as u32)), v365);
																			(v364, v365, v366) = (v453, v507, v452);
																			continue 'l63;
																		} else {
																			v360 = v452;
																			break 'b64;
																		}
																	}
																} else {
																	v360 = v366;
																	break 'b64;
																}
															} else {
																v360 = v366;
																break 'b64;
															}
														}
													} else {
														v360 = v308;
														break 'b64;
													}
												}
												v361 = bic_r(v268, v360);
												v362 = any(&v361);
												if v362 {
													v511 = bsl_r(v361, add_r(v253, splat(1u32 as u32)), v253);
													(v252, v253, v254) = (v361, v511, v360);
													continue 'l39;
												} else {
													v257 = v360;
													break 'b47;
												}
											} else {
												v257 = v254;
												break 'b47;
											}
										} else {
											v257 = v254;
											break 'b47;
										}
									}
									v258 = bic_r(v196, v257);
									v259 = any(&v258);
									if v259 {
										v515 = ceq_r(v209, splat(0u32 as u32));
										v516 = and_r(v258, v515);
										v517 = orr_r(v257, v516);
										v518 = bic_r(v258, v517);
										v519 = any(&v518);
										if v519 {
											v522 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
											v523 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
											(v526, v527, v528) = (v518, v522, v523);
											'l61: loop {
												'b73: {
													v529 = any(&v526);
													if v529 {
														v537 = clt_r(v527, v528);
														v538 = and_r(v526, v537);
														v539 = any(&v538);
														if v539 {
															v543 = R(core::array::from_fn(|r| vshlq_u32(add_r(v527, v528).0[r], vdupq_n_s32(-1))));
															v544 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v538, splat64(a0 as u64), v43, v543, v209);
															v546 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v544.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v547 = and_r(v538, v546);
															v548 = bic_r(v538, v546);
															v550 = bsl_r(v547, add_r(v543, splat(1u32 as u32)), v527);
															v551 = bsl_r(v548, v543, v528);
															v552 = bic_r(v538, v517);
															(v526, v527, v528) = (v552, v550, v551);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v209)[last(&v518)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words2(v527)[last(&v518)] as u32));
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

/// `ord_rank`, called.
pub(super) unsafe fn i442b38e1df815926(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i9ea89687498ac90a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v52 = bsl_r(v28, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21) = (v28, v52, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `merge_digests_items_inner`, called.
pub(super) unsafe fn i4451b93e5b63608d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i6a15df3795872f8f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_names_inner`, called.
pub(super) unsafe fn i4459710cb4a29523(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v26: R<2>;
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
	let mut v101: R<2>;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: u32;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v129: R<2>;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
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
	let mut v165: R<4>;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v190: u32;
	let mut v198: u32;
	let mut v211: R<2>;
	let mut v243: u32;
	let mut v207: u64;
	let mut v215: u64;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v244: R<4>;
	let mut v245: u64;
	let mut v246: u32;
	let mut v249: u32;
	let mut v250: R<4>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v258: u32;
	let mut v260: u64;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v222: u32;
	let mut v226: u32;
	let mut v224: u32;
	let mut v235: u32;
	let mut v303: u32;
	let mut v227: u64;
	let mut v229: u64;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v304: u32;
	let mut v308: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v321: u32;
	let mut v323: u32;
	let mut v325: u32;
	let mut v332: u32;
	let mut v337: u32;
	let mut v345: u32;
	v26 = k;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v26, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v26, a5, a3, v82);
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
					v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v76, v141);
					v144 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v76, v144);
					v146 = (cx.fp as u64).wrapping_add(20480);
					v148 = (((v90.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v76, v148);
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
							v165 = fla((cx.fp as u64).wrapping_add(21760), 24);
							v167 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v169 = v167.wrapping_sub(31u32).wrapping_add(v164);
							v170 = fla((cx.fp as u64).wrapping_add(22528), 24);
							i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v145, splat(v169 as u32));
							v172 = fla((cx.fp as u64).wrapping_add(27136), 24);
							cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(27136), &v136, 24);
							cpyb((cx.fp as u64).wrapping_add(21760), (cx.fp as u64).wrapping_add(22528), &v136, 24);
							v175 = i3aa9bb5c617f52e3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v165);
							v176 = i6794eca82e809689(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, splat64(v146 as u64), v165, v175);
							v180 = v142.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v164)) as u64)));
							v182 = ceq_r(v176, splat(4294967295u32 as u32));
							v183 = bic_r(v136, v182);
							(((v180 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v183, v176, splat(0u32 as u32)))[last(&v136)] as u32));
							if v137 {
								v190 = v164.wrapping_add(1u32);
								if v137 {
									if ((v190 < 31u32)) {
										v164 = v190;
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
				'b24: {
					if v137 {
						v198 = 0u32;
						'l23: loop {
							'b33: {
								if ((v198 != 0u32)) {
									if ((v198 != 111u32)) {
										'b42: {
											v207 = (cx.fp as u64).wrapping_add(22016);
											if ((v198 < 111u32)) {
												v222 = v198.wrapping_sub(1u32);
												v226 = v222;
												break 'b42;
											} else {
												v224 = v198.wrapping_sub(2u32);
												v226 = v224;
												break 'b42;
											}
										}
										v227 = (cx.fp as u64).wrapping_add(22784);
										ic710499a32bcc07a(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v145, v226);
										v229 = (cx.fp as u64).wrapping_add(27136);
										core::ptr::copy((v229 as u64) as *const u8, (v227 as u64) as *mut u8, 24);
										core::ptr::copy((v227 as u64) as *const u8, (v207 as u64) as *mut u8, 24);
										v232 = i04b1f26ec7e44ba7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v207);
										v233 = ibbf527c03d35298d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v146, v207, v232);
										v211 = v233;
										break 'b33;
									} else {
										v211 = splat(4294967295u32 as u32);
										break 'b33;
									}
								} else {
									v211 = splat(4294967295u32 as u32);
									break 'b33;
								}
							}
							v215 = v142.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v198)) as u64)));
							v217 = ceq_r(v211, splat(4294967295u32 as u32));
							v218 = bic_r(v136, v217);
							(((v215 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v218, v211, splat(0u32 as u32)))[last(&v136)] as u32));
							if v137 {
								v235 = v198.wrapping_add(1u32);
								if v137 {
									if ((v235 < 156u32)) {
										v198 = v235;
										continue 'l23;
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
					} else {
						break 'b24;
					}
				}
				'b35: {
					if v137 {
						v243 = 0u32;
						'l34: loop {
							'b46: {
								v244 = fla((cx.fp as u64).wrapping_add(21760), 24);
								v245 = v145.wrapping_add(332u64);
								v246 = (((v245 as u64)) as *const u32).read_unaligned();
								v249 = v246.wrapping_sub(31u32).wrapping_sub(91u32).wrapping_add(v243);
								v250 = fla((cx.fp as u64).wrapping_add(22528), 24);
								i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v145, splat(v249 as u32));
								v252 = fla((cx.fp as u64).wrapping_add(27136), 24);
								cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(27136), &v136, 24);
								cpyb((cx.fp as u64).wrapping_add(21760), (cx.fp as u64).wrapping_add(22528), &v136, 24);
								v255 = i3aa9bb5c617f52e3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, v244);
								v256 = i6794eca82e809689(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v136, splat64(v146 as u64), v244, v255);
								v258 = 1200u32.wrapping_add(16u32.wrapping_mul(v243));
								v260 = v142.wrapping_add(((v258 as u64)));
								v262 = ceq_r(v256, splat(4294967295u32 as u32));
								v263 = bic_r(v136, v262);
								(((v260 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v263, v256, splat(0u32 as u32)))[last(&v136)] as u32));
								if v137 {
									v303 = 0u32;
									'l45: loop {
										v304 = v258.wrapping_add(4u32);
										v308 = v142.wrapping_add(((v304.wrapping_add(4u32.wrapping_mul(v303)) as u64)));
										v310 = (((v145.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v311 = (((v245 as u64)) as *const u32).read_unaligned();
										v313 = 336u32.wrapping_add(4u32.wrapping_mul(v310));
										v315 = v313.wrapping_add(4u32.wrapping_mul(v311));
										v321 = (((v145.wrapping_add(((v313.wrapping_add(4u32.wrapping_mul(v311.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v323 = v315.wrapping_add(v321).wrapping_add(3u32);
										v325 = (v323 & ((!3u32)));
										v332 = (((v145.wrapping_add(((v325.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v243).wrapping_add(v303))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v308 as u64)) as *mut u32).write_unaligned(v332);
										if v137 {
											v337 = v303.wrapping_add(1u32);
											if v137 {
												if ((v337 < 3u32)) {
													v303 = v337;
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
							if v137 {
								v345 = v243.wrapping_add(1u32);
								if v137 {
									if ((v345 < 91u32)) {
										v243 = v345;
										continue 'l34;
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							} else {
								break 'b35;
							}
						}
					} else {
						break 'b35;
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

/// `xt_full`, called.
pub(super) unsafe fn i4461587622214df5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `wave_head_header_items_inner`, called.
pub(super) unsafe fn i44758a48e4fb59f4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_count_items_inner`, called.
pub(super) unsafe fn i44836f48dd673ba1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_put`, called.
pub(super) unsafe fn i44c7b24fdeec7162(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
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
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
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
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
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
				id71ba27a09c47594(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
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

/// `wv_ends_here`, called.
pub(super) unsafe fn i44c8b7749dbb4dc5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `rx_feed`, called.
pub(super) unsafe fn i44dbab53b71fb0ad(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) {
	let mut v9: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v175: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v201: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v220: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v243: bool;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v293: bool;
	v9 = k;
	v31 = (l64(a0)[first(&v9) & 7] as u64);
	v33 = eq64(a0, splat64(v31 as u64));
	v34 = bic_r(v9, v33);
	v35 = (l64(a2)[first(&v9) & 7] as u64);
	v37 = eq64(a2, splat64(v35 as u64));
	v38 = bic_r(v9, v37);
	v39 = orr_r(v34, v38);
	v40 = any(&v39);
	if v40 {
		'b5: {
			v42 = add64(a0, splat64(40u64 as u64));
			v43 = lda_u32(v42, v9);
			v45 = ceq_r(v43, splat(0u32 as u32));
			v46 = and_r(v9, v45);
			v47 = bic_r(v9, v45);
			v48 = any(&v46);
			if v48 {
				i3260711e7be80d77(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, a0, a1);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v55 = any(&v47);
		if v55 {
			'b10: {
				v58 = ceq_r(v43, splat(1u32 as u32));
				v59 = and_r(v47, v58);
				v60 = bic_r(v47, v58);
				v61 = any(&v59);
				if v61 {
					sta_u32(v42, v59, splat(0u32 as u32));
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v67 = any(&v60);
			if v67 {
				'b15: {
					v69 = ceq_r(v43, splat(2u32 as u32));
					v72 = and_r(v69, ceq_r(a1, splat(63u32 as u32)));
					v73 = and_r(v60, v72);
					v74 = bic_r(v60, v72);
					v75 = any(&v73);
					if v75 {
						sta_u32(v42, v73, splat(3u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v81 = any(&v74);
				if v81 {
					'b20: {
						v83 = ceq_r(v43, splat(3u32 as u32));
						v86 = and_r(v83, ceq_r(a1, splat(80u32 as u32)));
						v87 = and_r(v74, v86);
						v88 = bic_r(v74, v86);
						v89 = any(&v87);
						if v89 {
							sta_u32(v42, v87, splat(4u32 as u32));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v95 = any(&v88);
					if v95 {
						'b25: {
							v97 = ceq_r(v43, splat(4u32 as u32));
							v98 = orr_r(v83, v97);
							v101 = and_r(v98, ceq_r(a1, splat(60u32 as u32)));
							v102 = and_r(v88, v101);
							v103 = bic_r(v88, v101);
							v104 = any(&v102);
							if v104 {
								sta_u32(v42, v102, splat(5u32 as u32));
								break 'b25;
							} else {
								break 'b25;
							}
						}
						v110 = any(&v103);
						if v110 {
							'b30: {
								v114 = orr_r(orr_r(v69, v83), v97);
								v115 = and_r(v103, v114);
								v116 = bic_r(v103, v114);
								v117 = any(&v115);
								if v117 {
									i3260711e7be80d77(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v115, a0, a1);
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v123 = any(&v116);
							if v123 {
								'b35: {
									v125 = ceq_r(v43, splat(5u32 as u32));
									v126 = ceq_r(a1, splat(61u32 as u32));
									v128 = orr_r(v126, ceq_r(a1, splat(33u32 as u32)));
									v129 = ceq_r(a1, splat(62u32 as u32));
									v132 = and_r(v125, orr_r(v128, v129));
									v133 = and_r(v116, v132);
									v134 = bic_r(v116, v132);
									v135 = any(&v133);
									if v135 {
										sta_u32(v42, v133, splat(0u32 as u32));
										break 'b35;
									} else {
										break 'b35;
									}
								}
								v141 = any(&v134);
								if v141 {
									'b42: {
										v143 = v125;
										v144 = and_r(v134, v143);
										v145 = bic_r(v134, v143);
										v146 = any(&v144);
										if v146 {
											'b43: {
												sta_u32(v42, v144, splat(6u32 as u32));
												v150 = fla((cx.fp as u64).wrapping_add(4352), 40);
												cpy(at((cx.fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v144, 24);
												v152 = fla((cx.fp as u64).wrapping_add(4376), 40);
												v154 = lda_u32(add64(a2, splat64(8u64 as u64)), v144);
												{ let i = words2(iota(0)); stj_u32(v144, v154, |j| (((cx.fp as u64).wrapping_add(4376)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
												v156 = fla((cx.fp as u64).wrapping_add(4380), 40);
												{ let i = words2(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4380)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
												v158 = fla((cx.fp as u64).wrapping_add(4384), 40);
												{ let i = words2(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4384)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
												v160 = fla((cx.fp as u64).wrapping_add(4388), 40);
												{ let i = words2(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4388)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
												v162 = fla((cx.fp as u64).wrapping_add(5632), 40);
												cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4352), &v144, 40);
												v164 = fla((cx.fp as u64).wrapping_add(1536), 40);
												cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v144, 40);
												cpy(l64(a0), at((cx.fp as u64).wrapping_add(1536), iota(0), 40), &v144, 40);
												v167 = add64(a0, splat64(56u64 as u64));
												sta_u8(v167, v144, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)));
												v169 = cne_r(lda_u8(v167, v144), R([vdupq_n_u32(0); 2]));
												v170 = v169;
												v171 = and_r(v144, v170);
												v172 = any(&v171);
												if v172 {
													v177 = i45ac0265c50c875c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v171, a0);
													v180 = bsl_r(v171, ceq_r(v177, a1), v169);
													v183 = v180;
													break 'b43;
												} else {
													v183 = v169;
													break 'b43;
												}
											}
											sta_u8(v167, v144, and_r(v183, splat(1)));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									v175 = any(&v145);
									if v175 {
										'b50: {
											v186 = ceq_r(v43, splat(6u32 as u32));
											v188 = and_r(v186, v129);
											v189 = and_r(v145, v188);
											v190 = bic_r(v145, v188);
											v191 = any(&v189);
											if v191 {
												'b51: {
													v195 = cne_r(lda_u8(add64(a0, splat64(56u64 as u64)), v189), R([vdupq_n_u32(0); 2]));
													v196 = v195;
													v197 = and_r(v189, v196);
													v198 = any(&v197);
													if v198 {
														v203 = i45ac0265c50c875c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v197, a0);
														v205 = bsl_r(v197, ceq_r(v203, splat((-1i64 as i32) as u32)), v195);
														v208 = v205;
														break 'b51;
													} else {
														v208 = v195;
														break 'b51;
													}
												}
												'b58: {
													v209 = v208;
													v210 = and_r(v189, v209);
													v211 = add64(a0, splat64(52u64 as u64));
													v212 = lda_u32(v211, v210);
													v215 = and_r(v208, ceq_r(v212, splat(4294967295u32 as u32)));
													v216 = and_r(v189, v215);
													v217 = any(&v216);
													if v217 {
														v220 = lda_u32(add64(a0, splat64(48u64 as u64)), v216);
														sta_u32(v211, v216, v220);
														break 'b58;
													} else {
														break 'b58;
													}
												}
												v224 = add64(a0, splat64(48u64 as u64));
												v225 = lda_u32(v224, v189);
												sta_u32(v224, v189, add_r(v225, splat(1u32 as u32)));
												sta_u32(v42, v189, splat(0u32 as u32));
												break 'b50;
											} else {
												break 'b50;
											}
										}
										v201 = any(&v190);
										if v201 {
											'b61: {
												v230 = v186;
												v231 = and_r(v190, v230);
												v232 = bic_r(v190, v230);
												v233 = any(&v231);
												if v233 {
													'b62: {
														v236 = add64(a0, splat64(56u64 as u64));
														v237 = cne_r(lda_u8(v236, v231), R([vdupq_n_u32(0); 2]));
														v238 = v237;
														v239 = and_r(v231, v238);
														v240 = any(&v239);
														if v240 {
															v245 = i45ac0265c50c875c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v239, a0);
															v248 = bsl_r(v239, ceq_r(v245, a1), v237);
															v251 = v248;
															break 'b62;
														} else {
															v251 = v237;
															break 'b62;
														}
													}
													sta_u8(v236, v231, and_r(v251, splat(1)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v243 = any(&v232);
											if v243 {
												'b67: {
													v254 = ceq_r(v43, splat(7u32 as u32));
													v257 = and_r(v254, ceq_r(a1, splat(94u32 as u32)));
													v258 = and_r(v232, v257);
													v259 = bic_r(v232, v257);
													v260 = any(&v258);
													if v260 {
														sta_u32(v42, v258, splat(8u32 as u32));
														break 'b67;
													} else {
														break 'b67;
													}
												}
												v266 = any(&v259);
												if v266 {
													'b72: {
														v269 = orr_r(v254, ceq_r(v43, splat(8u32 as u32)));
														v272 = and_r(v269, ceq_r(a1, splat(93u32 as u32)));
														v273 = and_r(v259, v272);
														v274 = bic_r(v259, v272);
														v275 = any(&v273);
														if v275 {
															sta_u32(v42, v273, splat(9u32 as u32));
															break 'b72;
														} else {
															break 'b72;
														}
													}
													v281 = any(&v274);
													if v281 {
														'b77: {
															v284 = ceq_r(v43, splat(10u32 as u32));
															v285 = and_r(v274, v284);
															v286 = bic_r(v274, v284);
															v287 = any(&v285);
															if v287 {
																sta_u32(v42, v285, splat(9u32 as u32));
																break 'b77;
															} else {
																break 'b77;
															}
														}
														v293 = any(&v286);
														if v293 {
															i4fc761c7481c19b9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v286, a0, a1);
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
		i0aca759c46c8aa3f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v31, a1, v35);
		return ;
	}
}

/// `ch_term`, called.
pub(super) unsafe fn i4515d7d834329d36(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v58: u32;
	let mut v60: R<4>;
	let mut v63: u32;
	let mut v65: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v88: R<4>;
	let mut v92: R<4>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v122: u32;
	let mut v124: R<4>;
	let mut v127: u32;
	let mut v129: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v188: u32;
	let mut v190: R<4>;
	let mut v193: u32;
	let mut v195: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v225: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: u64;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v257: u32;
	let mut v259: R<4>;
	let mut v262: u32;
	let mut v264: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a3)[first(&v1) & 7] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b8: {
				sta_u64(a3, v1, splat64((0i64 as i64) as u64));
				v31 = add64(a0, splat64(188u64 as u64));
				v32 = lda_u32(v31, v1);
				v34 = ceq_r(v32, splat(4294967295u32 as u32));
				v35 = and_r(v1, v34);
				v36 = bic_r(v1, v35);
				v37 = any(&v36);
				if v37 {
					'b9: {
						v43 = fla((cx.fp as u64).wrapping_add(15104), 368);
						v44 = fla((cx.fp as u64).wrapping_add(26880), 368);
						v45 = (l64(a0)[first(&v36) & 7] as u64);
						v47 = eq64(a0, splat64(v45 as u64));
						v48 = bic_r(v36, v47);
						v49 = any(&v48);
						if v49 {
							v58 = (words2(v32)[first(&v36) & 7] as u32);
							i86cec2aef3dffb70(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, a0, v58, 0u32, a1, 1u32, a2);
							v60 = fla((cx.fp as u64).wrapping_add(70144), 368);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v36, 368);
							break 'b9;
						} else {
							v63 = (words2(v32)[first(&v36) & 7] as u32);
							i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v45, v63, 0u32, a1, 1u32, a2);
							v65 = fla((cx.fp as u64).wrapping_add(70144), 368);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v36, 368);
							break 'b9;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v36, 368);
					v69 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v43);
					v70 = bsl_r(v36, v69, splat(4294967295u32 as u32));
					v52 = v70;
					break 'b8;
				} else {
					v52 = splat(4294967295u32 as u32);
					break 'b8;
				}
			}
			'b14: {
				v54 = cne_r(v52, splat(4294967295u32 as u32));
				v55 = and_r(v1, v54);
				v56 = any(&v55);
				if v56 {
					'b15: {
						v72 = lda_u32(v31, v55);
						v73 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, a0, v72, v52);
						v74 = fla((cx.fp as u64).wrapping_add(15104), 80);
						v75 = (l64(a0)[first(&v55) & 7] as u64);
						v77 = eq64(a0, splat64(v75 as u64));
						v78 = bic_r(v55, v77);
						v79 = any(&v78);
						if v79 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, a0, v73);
							v88 = fla((cx.fp as u64).wrapping_add(27136), 80);
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v55, 80);
							break 'b15;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, v75, v73);
							v92 = fla((cx.fp as u64).wrapping_add(27136), 80);
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v55, 80);
							break 'b15;
						}
					}
					v95 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, v74, v52, splat(2u32 as u32));
					sta_u64(a3, v55, v95);
					(v82, v83) = (v55, 1u32);
					break 'b14;
				} else {
					(v82, v83) = (v6, v9);
					break 'b14;
				}
			}
			v84 = bic_r(v1, v82);
			v85 = any(&v84);
			if v85 {
				'b22: {
					v98 = add64(a0, splat64(192u64 as u64));
					v99 = lda_u32(v98, v84);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v84, v101);
					v103 = bic_r(v84, v102);
					v104 = any(&v103);
					if v104 {
						'b23: {
							v107 = fla((cx.fp as u64).wrapping_add(15104), 368);
							v108 = fla((cx.fp as u64).wrapping_add(26880), 368);
							v109 = (l64(a0)[first(&v103) & 7] as u64);
							v111 = eq64(a0, splat64(v109 as u64));
							v112 = bic_r(v103, v111);
							v113 = any(&v112);
							if v113 {
								v122 = (words2(v99)[first(&v103) & 7] as u32);
								i86cec2aef3dffb70(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v103, a0, v122, 0u32, a1, 1u32, a2);
								v124 = fla((cx.fp as u64).wrapping_add(70144), 368);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v103, 368);
								break 'b23;
							} else {
								v127 = (words2(v99)[first(&v103) & 7] as u32);
								i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v103, v109, v127, 0u32, a1, 1u32, a2);
								v129 = fla((cx.fp as u64).wrapping_add(70144), 368);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v103, 368);
								break 'b23;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v103, 368);
						v133 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v103, v107);
						v134 = bsl_r(v103, v133, splat(4294967295u32 as u32));
						v116 = v134;
						break 'b22;
					} else {
						v116 = splat(4294967295u32 as u32);
						break 'b22;
					}
				}
				'b28: {
					v118 = cne_r(v116, splat(4294967295u32 as u32));
					v119 = and_r(v84, v118);
					v120 = any(&v119);
					if v120 {
						'b29: {
							v136 = lda_u32(v98, v119);
							v137 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, a0, v136, v116);
							v138 = fla((cx.fp as u64).wrapping_add(15104), 80);
							v139 = (l64(a0)[first(&v119) & 7] as u64);
							v141 = eq64(a0, splat64(v139 as u64));
							v142 = bic_r(v119, v141);
							v143 = any(&v142);
							if v143 {
								i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, a0, v137);
								v152 = fla((cx.fp as u64).wrapping_add(27136), 80);
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v119, 80);
								break 'b29;
							} else {
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, v139, v137);
								v156 = fla((cx.fp as u64).wrapping_add(27136), 80);
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v119, 80);
								break 'b29;
							}
						}
						v159 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, v138, v116, splat(2u32 as u32));
						sta_u64(a3, v119, v159);
						v161 = bsl_r(v119, splat(4u32 as u32), splat(v83 as u32));
						v162 = orr_r(v82, v119);
						(v146, v147) = (v162, v161);
						break 'b28;
					} else {
						(v146, v147) = (v82, splat(v83 as u32));
						break 'b28;
					}
				}
				v148 = bic_r(v84, v146);
				v149 = any(&v148);
				if v149 {
					'b36: {
						v164 = add64(a0, splat64(196u64 as u64));
						v165 = lda_u32(v164, v148);
						v167 = ceq_r(v165, splat(4294967295u32 as u32));
						v168 = and_r(v148, v167);
						v169 = bic_r(v148, v168);
						v170 = any(&v169);
						if v170 {
							'b37: {
								v173 = fla((cx.fp as u64).wrapping_add(15104), 368);
								v174 = fla((cx.fp as u64).wrapping_add(26880), 368);
								v175 = (l64(a0)[first(&v169) & 7] as u64);
								v177 = eq64(a0, splat64(v175 as u64));
								v178 = bic_r(v169, v177);
								v179 = any(&v178);
								if v179 {
									v188 = (words2(v165)[first(&v169) & 7] as u32);
									i86cec2aef3dffb70(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v169, a0, v188, 0u32, a1, 1u32, a2);
									v190 = fla((cx.fp as u64).wrapping_add(70144), 368);
									cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v169, 368);
									break 'b37;
								} else {
									v193 = (words2(v165)[first(&v169) & 7] as u32);
									i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v169, v175, v193, 0u32, a1, 1u32, a2);
									v195 = fla((cx.fp as u64).wrapping_add(70144), 368);
									cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v169, 368);
									break 'b37;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v169, 368);
							v199 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v169, v173);
							v200 = bsl_r(v169, v199, splat(4294967295u32 as u32));
							v182 = v200;
							break 'b36;
						} else {
							v182 = splat(4294967295u32 as u32);
							break 'b36;
						}
					}
					'b42: {
						v184 = cne_r(v182, splat(4294967295u32 as u32));
						v185 = and_r(v148, v184);
						v186 = any(&v185);
						if v186 {
							'b43: {
								v202 = lda_u32(v164, v185);
								v203 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, a0, v202, v182);
								v204 = fla((cx.fp as u64).wrapping_add(15104), 80);
								v205 = (l64(a0)[first(&v185) & 7] as u64);
								v207 = eq64(a0, splat64(v205 as u64));
								v208 = bic_r(v185, v207);
								v209 = any(&v208);
								if v209 {
									i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, a0, v203);
									v218 = fla((cx.fp as u64).wrapping_add(27136), 80);
									cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v185, 80);
									break 'b43;
								} else {
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, v205, v203);
									v222 = fla((cx.fp as u64).wrapping_add(27136), 80);
									cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v185, 80);
									break 'b43;
								}
							}
							v225 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, v204, v182, splat(2u32 as u32));
							sta_u64(a3, v185, v225);
							v227 = bsl_r(v185, splat(5u32 as u32), v147);
							v228 = orr_r(v146, v185);
							(v212, v213) = (v228, v227);
							break 'b42;
						} else {
							(v212, v213) = (v146, v147);
							break 'b42;
						}
					}
					v214 = bic_r(v148, v212);
					v215 = any(&v214);
					if v215 {
						'b50: {
							v231 = lda_u32(add64(a0, splat64(200u64 as u64)), v214);
							v233 = ceq_r(v231, splat(4294967295u32 as u32));
							v234 = and_r(v214, v233);
							v235 = bic_r(v214, v234);
							v236 = any(&v235);
							if v236 {
								'b51: {
									v239 = fla((cx.fp as u64).wrapping_add(15104), 368);
									v240 = fla((cx.fp as u64).wrapping_add(26880), 368);
									v241 = (l64(a0)[first(&v235) & 7] as u64);
									v243 = eq64(a0, splat64(v241 as u64));
									v244 = bic_r(v235, v243);
									v245 = any(&v244);
									if v245 {
										v257 = (words2(v231)[first(&v235) & 7] as u32);
										i86cec2aef3dffb70(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v235, a0, v257, 0u32, a1, 1u32, a2);
										v259 = fla((cx.fp as u64).wrapping_add(70144), 368);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v235, 368);
										break 'b51;
									} else {
										v262 = (words2(v231)[first(&v235) & 7] as u32);
										i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v235, v241, v262, 0u32, a1, 1u32, a2);
										v264 = fla((cx.fp as u64).wrapping_add(70144), 368);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v235, 368);
										break 'b51;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v235, 368);
								v268 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v235, v239);
								v269 = bsl_r(v235, v268, splat(4294967295u32 as u32));
								v248 = v269;
								break 'b50;
							} else {
								v248 = splat(4294967295u32 as u32);
								break 'b50;
							}
						}
						v250 = cne_r(v248, splat(4294967295u32 as u32));
						v251 = and_r(v214, v250);
						v252 = bsl_r(v251, splat(6u32 as u32), v213);
						v253 = orr_r(v212, v251);
						v254 = bic_r(v214, v253);
						v255 = bsl_r(v254, splat(0u32 as u32), v252);
						v41 = v255;
						break 'b5;
					} else {
						v41 = v213;
						break 'b5;
					}
				} else {
					v41 = v147;
					break 'b5;
				}
			} else {
				v41 = splat(v83 as u32);
				break 'b5;
			}
		} else {
			v39 = i3da91c926eeadd0e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, a1, a2, v23);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `own_get`, called.
pub(super) unsafe fn i452f447f6e40886a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i4704ce96438e6424(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = ibbdf1f54222c09ef(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `probe_of_words`, called.
pub(super) unsafe fn i454fd75f0b4dbc4b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v37: R<4>;
	let mut v57: R<2>;
	'b3: {
		v0 = k;
		v9 = fla((cx.fp as u64).wrapping_add(6656), 368);
		v10 = fla((cx.fp as u64).wrapping_add(18432), 368);
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v18 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v11, a1);
			v22 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v26 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v33, v34) = (v0, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v35 = any(&v33);
			if v35 {
				v41 = clt_r(v34, a4);
				v42 = and_r(v33, v41);
				v43 = any(&v42);
				if v43 {
					v46 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v47 = cat_w(v34, R([vdupq_n_u32(0); 2]));
					v50 = shlv64(v47, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v34), R([vdupq_n_u32(0); 2]))), splat(63)));
					v51 = ld_u64(((cx.fp as u64).wrapping_add(6936)) as *const u8, iota(0), 368);
					{ let i = words2(iota(0)); stj_u64(v42, orr_r(v51, v50), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v43 {
						v57 = bsl_r(v42, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v42, v57);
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
		v37 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn i455bcb8a4d77b927(cx: Cx) {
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
	ic6b61e7eb1c7fc3c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn i4573e8dfcd57507d(cx: Cx) {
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
	i04563c27f0cec15c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_byte`, called.
pub(super) unsafe fn i45ac0265c50c875c(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v9: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: i32;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<2>;
	'b5: {
		v0 = k;
		v2 = R([vdupq_n_u32(0); 2]);
		v9 = 0i32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(36u64 as u64));
				v22 = lda_u32(v21, v0);
				v23 = add64(a0, splat64(32u64 as u64));
				v24 = lda_u32(v23, v0);
				v26 = ceq_r(v22, v24);
				v27 = and_r(v0, v26);
				v28 = any(&v27);
				if v28 {
					v34 = add64(a0, splat64(24u64 as u64));
					v36 = i6279d3753be2278b(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v27, a0, v34, add64(a0, splat64(28u64 as u64)));
					sta_u32(v23, v27, v36);
					sta_u32(v21, v27, splat(0u32 as u32));
					v39 = lda_u32(v23, v27);
					v41 = ceq_r(v39, splat(0u32 as u32));
					v42 = and_r(v27, v41);
					v43 = bic_r(v27, v42);
					v44 = lda_u32(v23, v43);
					v46 = ceq_r(v44, splat(4294967295u32 as u32));
					v47 = and_r(v43, v46);
					v48 = bsl_r(v47, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v49 = orr_r(v42, v47);
					(v52, v53) = (v49, v48);
					break 'b6;
				} else {
					(v52, v53) = (v2, splat(v9 as u32));
					break 'b6;
				}
			}
			v54 = bic_r(v0, v52);
			v55 = any(&v54);
			if v55 {
				v58 = lda_u32(add64(a0, splat64(28u64 as u64)), v54);
				v59 = lda_u32(v21, v54);
				sta_u32(v21, v54, add_r(v59, splat(1u32 as u32)));
				v66 = bsl_r(v54, and_r(R(core::array::from_fn(|r| vshlq_u32(v58.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v59).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v53);
				v32 = v66;
				break 'b5;
			} else {
				v32 = v53;
				break 'b5;
			}
		} else {
			v30 = i7f02332ffb62eced(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15);
			v32 = splat(v30 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `own_of`, called.
pub(super) unsafe fn i45c94b9b732fbed0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v3: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v55: R<4>;
	'b3: {
		v3 = k;
		v12 = fla((cx.fp as u64).wrapping_add(7168), 248);
		{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v14 = fla((cx.fp as u64).wrapping_add(7176), 248);
		{ let i = words2(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(7184), 248);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words2(iota(0)); stj_u32(v3, (lo::<2, 4>(v22)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(7188), 248);
		v27 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v28 = fla((cx.fp as u64).wrapping_add(15104), 64);
		v29 = (l64(a1)[first(&v3) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			i3891942290728e77(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, v27);
			v36 = fla((cx.fp as u64).wrapping_add(28672), 64);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v29, v27);
			v40 = fla((cx.fp as u64).wrapping_add(28672), 64);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v55 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

