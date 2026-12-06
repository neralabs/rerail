//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47c3132c9482929f(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v37: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: bool;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v156: R<4>;
	let mut v157: i64;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v176: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v178: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v179: R<2>;
	let mut v263: u32;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v268: R<2>;
	let mut v210: u32;
	let mut v211: R<4>;
	let mut v213: i64;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v220: R<2>;
	let mut v228: R<2>;
	let mut v275: bool;
	let mut v283: u32;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v277: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v313: R<2>;
	let mut v326: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v374: R<4>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v387: u32;
	let mut v388: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v349: bool;
	let mut v389: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v391: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: u32;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v426: u32;
	let mut v427: bool;
	let mut v419: R<2>;
	let mut v486: u64;
	let mut v490: R<4>;
	let mut v492: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v499: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v509: R<4>;
	let mut v510: i64;
	let mut v511: R<4>;
	let mut v512: u64;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v534: R<2>;
	let mut v535: u32;
	let mut v536: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v520: R<4>;
	let mut v524: R<4>;
	let mut v537: bool;
	let mut v438: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: u64;
	let mut v452: R<2>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v547: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v539: R<2>;
	let mut v455: u32;
	let mut v467: u32;
	let mut v555: R<4>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v563: u32;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v571: bool;
	let mut v580: u32;
	let mut v581: bool;
	let mut v573: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v614: R<2>;
	let mut v592: R<4>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v599: u64;
	let mut v606: R<2>;
	let mut v627: u32;
	let mut v622: R<4>;
	let mut v609: u32;
	let mut v616: R<4>;
	let mut v617: u32;
	let mut v623: R<4>;
	let mut v625: R<2>;
	let mut v642: u32;
	let mut v618: i64;
	let mut v620: R<4>;
	let mut v633: u32;
	let mut v636: u32;
	v11 = k;
	v32 = 0u32;
	v37 = false;
	v42 = 0u64;
	v44 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v11, splat(v44 as u32), splat64(v42 as u64), splat64(v42 as u64), splat64(v42 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v37 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v58 = any(&v46);
		if v58 {
			v61 = cne_r(v47, splat(4294967295u32 as u32));
			v62 = and_r(v46, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((cx.fp as u64).wrapping_add(768), 80);
				v67 = fla((cx.fp as u64).wrapping_add(3328), 80);
				ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v47);
				v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v62, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v62, 80);
				v73 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v75 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v77 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v79 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v81 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v83 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v85 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v87 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v89 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v90 = bsl_w(v62, v73, v48);
				v91 = bsl_w(v62, v75, v49);
				v92 = bsl_w(v62, v77, v50);
				v93 = bsl_r(v62, v79, v51);
				v94 = bsl_r(v62, v81, v52);
				v95 = bsl_r(v62, v83, v53);
				v96 = bsl_r(v62, v85, v54);
				v97 = bsl_r(v62, v87, v55);
				v98 = bsl_r(v62, v89, v56);
				v99 = sub_r(v95, v94);
				v100 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v62) & 7] as *const u8, (v100 as u64) as *mut u8, 80); }
				v103 = ceq_r(v99, splat(0u32 as u32));
				v104 = and_r(v62, v103);
				v105 = bic_r(v62, v104);
				v106 = any(&v105);
				if v106 {
					'b12: {
						v109 = v98;
						v110 = and_r(v105, v109);
						v111 = any(&v110);
						if v111 {
							'b13: {
								v114 = a0.wrapping_add(304u64);
								v115 = (((v114 as u64)) as *const u32).read_unaligned();
								if ((v115 != 0u32)) {
									v125 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v133 = lda_u64(add64(v90, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v125.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v110);
									v136 = v133;
									break 'b13;
								} else {
									v136 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v138 = eq64(v136, splat64(0u64 as u64));
							v139 = and_r(v110, v138);
							v141 = bsl_r(v139, add_r(v57, v99), v57);
							v142 = orr_r(v104, v139);
							v143 = bic_r(v110, v142);
							v144 = any(&v143);
							if v144 {
								v147 = lda_u32(add64(v90, splat64(632u64 as u64)), v143);
								v149 = v136;
								v156 = mul64(shr64(add64(add64(v149, mul64(splat64(4u64 as u64), add64(cat_w(v147, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v157 = i5f48dc9139334ae3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v143, a0, 0u32);
								v170 = lda_u32(add64(v90, add64(v136, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v157 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v147)), R([vdupq_n_u32(0); 2])))), v143);
								(v173, v174, v175) = (v143, v170, v141);
								'l20: loop {
									'b28: {
										v176 = any(&v173);
										if v176 {
											v182 = cne_r(v174, splat(0u32 as u32));
											v183 = and_r(v173, v182);
											v184 = any(&v183);
											if v184 {
												'b37: {
													v188 = sub_r(add_r(v94, v174), splat(1u32 as u32));
													v189 = (((v114 as u64)) as *const u32).read_unaligned();
													v190 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v66, v188, splat(v189 as u32));
													v191 = ceq_r(v190, splat((0i64 as i32) as u32));
													v192 = v191;
													v193 = and_r(v183, v192);
													v194 = any(&v193);
													if v194 {
														'b40: {
															v197 = fla((cx.fp as u64).wrapping_add(9472), 80);
															cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v193, 80);
															v199 = a0.wrapping_add(352u64);
															v200 = (((v199 as u64)) as *const u32).read_unaligned();
															v201 = (v200 != 4294967295u32);
															if v201 {
																v210 = (((v199 as u64)) as *const u32).read_unaligned();
																v211 = i95cceb10df90a8ce(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v193, v197, v188, splat(v210 as u32));
																v213 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v215 = bsl_r(v193, ge64s(v211, splat64(v213 as u64)), splat(if v201 { u32::MAX } else { 0 }));
																v218 = v215;
																break 'b40;
															} else {
																v218 = splat(if v201 { u32::MAX } else { 0 });
																break 'b40;
															}
														}
														v220 = bsl_r(v193, ceq_r(v218, R([vdupq_n_u32(0); 2])), v191);
														v204 = v220;
														break 'b37;
													} else {
														v204 = v191;
														break 'b37;
													}
												}
												v205 = v204;
												v206 = and_r(v183, v205);
												v208 = bsl_r(v206, add_r(v175, splat(1u32 as u32)), v175);
												if v184 {
													v228 = lda_u32(add64(v90, add64(v156, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v183);
													(v173, v174, v175) = (v183, v228, v208);
													continue 'l20;
												} else {
													v178 = v208;
													break 'b28;
												}
											} else {
												v178 = v175;
												break 'b28;
											}
										} else {
											v178 = v175;
											break 'b28;
										}
									}
									v179 = orr_r(v142, v143);
									(v119, v120) = (v179, v178);
									break 'b12;
								}
							} else {
								(v119, v120) = (v142, v141);
								break 'b12;
							}
						} else {
							(v119, v120) = (v104, v57);
							break 'b12;
						}
					}
					v121 = bic_r(v105, v119);
					v122 = any(&v121);
					if v122 {
						'b21: {
							v231 = a0.wrapping_add(304u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = (v232 != 0u32);
							if v233 {
								v236 = i919318b088c110db(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v121, a0, v47);
								v238 = bsl_r(v121, ceq_r(v236, R([vdupq_n_u32(0); 2])), splat(if v233 { u32::MAX } else { 0 }));
								v241 = v238;
								break 'b21;
							} else {
								v241 = splat(if v233 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v242 = v241;
						v243 = and_r(v121, v242);
						v244 = orr_r(v119, v243);
						v245 = bic_r(v121, v244);
						v246 = any(&v245);
						if v246 {
							v248 = i9bb6048b3f56a69e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v245, splat64(a0 as u64), v66);
							v249 = v248;
							v250 = and_r(v245, v249);
							v251 = a0.wrapping_add(332u64);
							v252 = (((base_on(&v250, (v251 as u64)) as u64)) as *const u32).read_unaligned();
							v253 = a0.wrapping_add(328u64);
							v254 = (((base_on(&v250, (v253 as u64)) as u64)) as *const u32).read_unaligned();
							v257 = bsl_r(v250, add_r(v120, splat(v252.wrapping_sub(v254) as u32)), v120);
							v258 = orr_r(v244, v250);
							v259 = bic_r(v245, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (((v231 as u64)) as *const u32).read_unaligned();
								if ((v263 == 0u32)) {
									v268 = bsl_r(v259, add_r(v257, v99), v257);
									(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v268);
									continue 'l1;
								} else {
									if v260 {
										(v273, v274) = (v259, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v275 = any(&v273);
												if v275 {
													'b49: {
														v283 = (((v231 as u64)) as *const u32).read_unaligned();
														v284 = clt_r(v274, splat(v283 as u32));
														v286 = and_r(v284, clt_r(v274, v97));
														v287 = v286;
														v288 = and_r(v273, v287);
														v289 = any(&v288);
														if v289 {
															v294 = lda_u8(add64(v91, cat_w(v274, R([vdupq_n_u32(0); 2]))), v288);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v304 = bsl_r(v288, ceq_r(v295, and_r((lo::<2, 4>(shrv64(splat64(v297 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v274), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v286);
															v307 = v304;
															break 'b49;
														} else {
															v307 = v286;
															break 'b49;
														}
													}
													v308 = v307;
													v309 = and_r(v273, v308);
													v310 = any(&v309);
													if v310 {
														v313 = bsl_r(v309, add_r(v274, splat(1u32 as u32)), v274);
														(v273, v274) = (v309, v313);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v277 = (((v231 as u64)) as *const u32).read_unaligned();
												v279 = ceq_r(v274, splat(v277 as u32));
												v280 = and_r(v259, v279);
												v281 = any(&v280);
												if v281 {
													(v323, v324, v325) = (v280, v94, v95);
													'l54: loop {
														'b62: {
															v326 = any(&v323);
															if v326 {
																v329 = clt_r(v324, v325);
																v330 = and_r(v323, v329);
																v331 = any(&v330);
																if v331 {
																	v335 = R(core::array::from_fn(|r| vshlq_u32(add_r(v324, v325).0[r], vdupq_n_s32(-1))));
																	v336 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v330, splat64(a0 as u64), v66, v335, v274);
																	v338 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v336.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v339 = and_r(v330, v338);
																	v340 = bic_r(v330, v338);
																	v342 = bsl_r(v339, add_r(v335, splat(1u32 as u32)), v324);
																	v343 = bsl_r(v340, v335, v325);
																	(v323, v324, v325) = (v330, v342, v343);
																	continue 'l54;
																} else {
																	(v346, v347, v348) = (v280, v324, v95);
																	break 'b62;
																}
															} else {
																(v346, v347, v348) = (v280, v324, v95);
																break 'b62;
															}
														}
														'l62: loop {
															'b70: {
																v349 = any(&v346);
																if v349 {
																	v357 = clt_r(v347, v348);
																	v358 = and_r(v346, v357);
																	v359 = any(&v358);
																	if v359 {
																		v363 = R(core::array::from_fn(|r| vshlq_u32(add_r(v347, v348).0[r], vdupq_n_s32(-1))));
																		v364 = i6be70231629a5792(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v358, splat64(a0 as u64), v66, v363, v274);
																		v366 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v364.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v367 = and_r(v358, v366);
																		v368 = bic_r(v358, v366);
																		v370 = bsl_r(v367, add_r(v363, splat(1u32 as u32)), v347);
																		v371 = bsl_r(v368, v363, v348);
																		(v346, v347, v348) = (v358, v370, v371);
																		continue 'l62;
																	} else {
																		break 'b70;
																	}
																} else {
																	break 'b70;
																}
															}
															v353 = bsl_r(v280, add_r(v257, sub_r(v347, v324)), v257);
															v354 = orr_r(v258, v280);
															(v318, v319) = (v354, v353);
															break 'b55;
														}
													}
												} else {
													(v318, v319) = (v258, v257);
													break 'b55;
												}
											}
											v320 = bic_r(v259, v318);
											v321 = any(&v320);
											if v321 {
												v374 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
												v376 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v377 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v378 = v377;
												v379 = bic_r(v320, v378);
												v380 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
												v383 = bsl_r(v379, v382, splat(0u32 as u32));
												(v386, v387, v388) = (v320, 0u32, splat(4294967295u32 as u32));
												'l63: loop {
													'b73: {
														v389 = any(&v386);
														if v389 {
															v393 = clt_r(splat(v387 as u32), v383);
															v396 = and_r(v393, ceq_r(v388, splat(4294967295u32 as u32)));
															v397 = and_r(v386, v396);
															v398 = any(&v397);
															if v398 {
																v401 = i72ad737ee79a6983(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v397, v66, v387);
																v403 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																v404 = ceq_r(v403, splat(2u32 as u32));
																v405 = v404;
																v406 = and_r(v397, v405);
																v408 = lda_u32(add64(v401, splat64(0u64 as u64)), v406);
																v409 = (((base_on(&v406, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																v411 = and_r(v404, cge_r(v408, splat(v409 as u32)));
																(v414, v415, v416) = (v397, 0u32, v411);
																'l74: loop {
																	'b83: {
																		v417 = any(&v414);
																		if v417 {
																			'b87: {
																				v426 = (((v231 as u64)) as *const u32).read_unaligned();
																				v427 = (v415 < v426);
																				if v427 {
																					v430 = bsl_r(v414, v416, splat(if v427 { u32::MAX } else { 0 }));
																					v433 = v430;
																					break 'b87;
																				} else {
																					v433 = splat(if v427 { u32::MAX } else { 0 });
																					break 'b87;
																				}
																			}
																			v434 = v433;
																			v435 = and_r(v414, v434);
																			v436 = any(&v435);
																			if v436 {
																				v438 = add64(v401, splat64(8u64 as u64));
																				v442 = lda_u16(add64(v438, splat64(((2u32.wrapping_mul(v415) as u64)) as u64)), v435);
																				v443 = v442;
																				v445 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v452 = bsl_r(v435, ceq_r(v443, splat(((((v445.wrapping_shr(((4u32.wrapping_mul(v415) as u64)) as u32) as u32)) & 15u32)) as u32)), v416);
																				if v436 {
																					v455 = v415.wrapping_add(1u32);
																					(v414, v415, v416) = (v435, v455, v452);
																					continue 'l74;
																				} else {
																					v419 = v452;
																					break 'b83;
																				}
																			} else {
																				v419 = v416;
																				break 'b83;
																			}
																		} else {
																			v419 = v416;
																			break 'b83;
																		}
																	}
																	'b95: {
																		v421 = ceq_r(v419, R([vdupq_n_u32(0); 2]));
																		v422 = and_r(v397, v421);
																		v423 = bic_r(v397, v422);
																		v424 = any(&v423);
																		if v424 {
																			i3d9e800eb63d9184(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v423, splat64(a0 as u64), v401);
																			v459 = (((v251 as u64)) as *const u32).read_unaligned();
																			v460 = (((v253 as u64)) as *const u32).read_unaligned();
																			v462 = bsl_r(v423, splat(v459.wrapping_sub(v460) as u32), v388);
																			v465 = v462;
																			break 'b95;
																		} else {
																			v465 = v388;
																			break 'b95;
																		}
																	}
																	if v398 {
																		v467 = v387.wrapping_add(1u32);
																		(v386, v387, v388) = (v397, v467, v465);
																		continue 'l63;
																	} else {
																		v391 = v465;
																		break 'b73;
																	}
																}
															} else {
																v391 = v388;
																break 'b73;
															}
														} else {
															v391 = v388;
															break 'b73;
														}
													}
													if v321 {
														'b86: {
															v470 = ceq_r(v391, splat(4294967295u32 as u32));
															v471 = v470;
															v472 = and_r(v320, v471);
															v473 = (((base_on(&v472, (v231 as u64)) as u64)) as *const u32).read_unaligned();
															v475 = and_r(v470, splat(if ((v473 == 1u32)) { u32::MAX } else { 0 }));
															v477 = and_r(v475, ne64(v92, splat64(0u64 as u64)));
															v480 = and_r(v477, cne_r(v93, splat(2u32 as u32)));
															v481 = and_r(v320, v480);
															v482 = any(&v481);
															if v482 {
																v486 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v490 = id28f75492fbee9c5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v481, v92, splat(((((v486.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v492 = v490;
																v494 = ne64(v492, splat64(0u64 as u64));
																v495 = and_r(v481, v494);
																v496 = any(&v495);
																if v496 {
																	'b96: {
																		v509 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v510 = i5f48dc9139334ae3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, a0, 0u32);
																		v511 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v512 = (l64(v492)[first(&v495) & 7] as u64);
																		v514 = eq64(v492, splat64(v512 as u64));
																		v515 = bic_r(v495, v514);
																		v516 = any(&v515);
																		if v516 {
																			ife8ebc3bf85b79ea(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v492, splat64(v510 as u64));
																			v520 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		} else {
																			iee5e3f0e4d63cf4a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v512, splat64(v510 as u64));
																			v524 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v495, 8);
																	v528 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v529 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v530 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v532 = bsl_r(v495, sub_r(v529, v530), v391);
																	v499 = v532;
																	break 'b86;
																} else {
																	v499 = v391;
																	break 'b86;
																}
															} else {
																v499 = v391;
																break 'b86;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v320, 80);
														v501 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v502 = v501;
														v503 = bic_r(v320, v502);
														v504 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v506 = lda_u32(add64(v504, splat64(36u64 as u64)), v503);
														v507 = bsl_r(v503, v506, splat(0u32 as u32));
														(v534, v535, v536) = (v320, 0u32, v499);
														'l92: loop {
															'b105: {
																v537 = any(&v534);
																if v537 {
																	v547 = clt_r(splat(v535 as u32), v507);
																	v550 = and_r(v547, ceq_r(v536, splat(4294967295u32 as u32)));
																	v551 = and_r(v534, v550);
																	v552 = any(&v551);
																	if v552 {
																		v555 = i72ad737ee79a6983(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v66, v535);
																		v557 = lda_u32(add64(v555, splat64(4u64 as u64)), v551);
																		v558 = ceq_r(v557, splat(0u32 as u32));
																		v559 = v558;
																		v560 = and_r(v551, v559);
																		v562 = lda_u32(add64(v555, splat64(0u64 as u64)), v560);
																		v563 = (((base_on(&v560, (v231 as u64)) as u64)) as *const u32).read_unaligned();
																		v565 = and_r(v558, ceq_r(v562, splat(v563 as u32)));
																		(v568, v569, v570) = (v551, 0u32, v565);
																		'l106: loop {
																			'b111: {
																				v571 = any(&v568);
																				if v571 {
																					'b112: {
																						v580 = (((v231 as u64)) as *const u32).read_unaligned();
																						v581 = (v569 < v580);
																						if v581 {
																							v584 = bsl_r(v568, v570, splat(if v581 { u32::MAX } else { 0 }));
																							v587 = v584;
																							break 'b112;
																						} else {
																							v587 = splat(if v581 { u32::MAX } else { 0 });
																							break 'b112;
																						}
																					}
																					v588 = v587;
																					v589 = and_r(v568, v588);
																					v590 = any(&v589);
																					if v590 {
																						v592 = add64(v555, splat64(8u64 as u64));
																						v596 = lda_u16(add64(v592, splat64(((2u32.wrapping_mul(v569) as u64)) as u64)), v589);
																						v597 = v596;
																						v599 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v606 = bsl_r(v589, ceq_r(v597, splat(((((v599.wrapping_shr(((4u32.wrapping_mul(v569) as u64)) as u32) as u32)) & 15u32)) as u32)), v570);
																						if v590 {
																							v609 = v569.wrapping_add(1u32);
																							(v568, v569, v570) = (v589, v609, v606);
																							continue 'l106;
																						} else {
																							v573 = v606;
																							break 'b111;
																						}
																					} else {
																						v573 = v570;
																						break 'b111;
																					}
																				} else {
																					v573 = v570;
																					break 'b111;
																				}
																			}
																			'b119: {
																				v575 = ceq_r(v573, R([vdupq_n_u32(0); 2]));
																				v576 = and_r(v551, v575);
																				v577 = bic_r(v551, v576);
																				v578 = any(&v577);
																				if v578 {
																					'b124: {
																						if v578 {
																							v627 = (((v231 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v627)) {
																								(v616, v617) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l127: loop {
																									v618 = i5f48dc9139334ae3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, a0, v617);
																									v620 = icd73fabf6dfa3b6e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v616, splat64(((v618 as u64)) as u64));
																									if v578 {
																										v633 = v617.wrapping_add(1u32);
																										if v578 {
																											v636 = (((v231 as u64)) as *const u32).read_unaligned();
																											if ((v633 < v636)) {
																												(v616, v617) = (v620, v633);
																												continue 'l127;
																											} else {
																												v622 = v620;
																												break 'b124;
																											}
																										} else {
																											v622 = v620;
																											break 'b124;
																										}
																									} else {
																										v622 = v620;
																										break 'b124;
																									}
																								}
																							} else {
																								v622 = splat64(2611923443488327891u64 as u64);
																								break 'b124;
																							}
																						} else {
																							v622 = splat64(2611923443488327891u64 as u64);
																							break 'b124;
																						}
																					}
																					v623 = i51cd78b132f7df8e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v535, v622);
																					v625 = bsl_r(v577, (lo::<2, 4>(v623)), v536);
																					v614 = v625;
																					break 'b119;
																				} else {
																					v614 = v536;
																					break 'b119;
																				}
																			}
																			if v552 {
																				v642 = v535.wrapping_add(1u32);
																				(v534, v535, v536) = (v551, v642, v614);
																				continue 'l92;
																			} else {
																				v539 = v614;
																				break 'b105;
																			}
																		}
																	} else {
																		v539 = v536;
																		break 'b105;
																	}
																} else {
																	v539 = v536;
																	break 'b105;
																}
															}
															v541 = ceq_r(v539, splat(4294967295u32 as u32));
															v542 = bic_r(v320, v541);
															v545 = bsl_r(v320, add_r(v319, bsl_r(v542, v539, v99)), v319);
															(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v545);
															continue 'l1;
														}
													} else {
														(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
														continue 'l1;
													}
												}
											} else {
												(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v319);
												continue 'l1;
											}
										}
									} else {
										(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
										continue 'l1;
									}
								}
							} else {
								(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v257);
								continue 'l1;
							}
						} else {
							(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
							continue 'l1;
						}
					} else {
						(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v120);
						continue 'l1;
					}
				} else {
					(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v62, v96, v90, v91, v92, v93, v94, v95, v96, v97, v98, v57);
					continue 'l1;
				}
			} else {
				return v57;
			}
		} else {
			return v57;
		}
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47df99fca60bbc77(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wv_ends_here`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47e2172bd7c62452(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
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
	v20 = i66f0d16b01f4045c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `extra_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i483a489eb1cde24d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: u8;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48469011dfa88bf1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<4>;
	let mut v64: u64;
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
	let mut v135: R<4>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7680);
	v48 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v56, 176);
				v64 = (l64(v62)[first(&v56) & 7] as u64);
				v65 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v56, v64);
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
			if v57 {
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
										v115 = bsl_r(v56, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v56, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v56, v107);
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
							v130 = bic_r(v56, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v108, 176);
								v137 = (l64(v135)[first(&v108) & 7] as u64);
								v138 = i22d6641f01a8edba(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v137, v134);
								v141 = v138;
								break 'b25;
							} else {
								v141 = v41;
								break 'b25;
							}
						}
						v143 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v141 as u32)))[first(&v56) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, v85, a3, v143);
						if v57 {
							v146 = v78.wrapping_add(1u32);
							if v57 {
								if ((v146 < v44)) {
									v78 = v146;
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rows_init`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i487e44f80240ac63(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words2(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words2(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i45e27c0591ea18b7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4898f4bb57a674e2(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48a764a0dd16b95a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i855b3c2f041c4107(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = ib0753001cda7f564(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `rl_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i48dc264edc8f3d41(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i4173426751a5ceda(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i403cb551f19501e3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i829c799439627226(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = ief813c54c8cad951(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = ibfdafa87fbfd59bd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49311a94fbd4564c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i311ce7192d455a6a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
			v31 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
			v32 = lda_u32(v31, v1);
			v34 = clt_r(v27, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v27);
			v37 = i311ce7192d455a6a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
			v38 = i595a25097681a1d6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, a3);
			v40 = lo::<2, 4>(shr64(v38, (32u64 as u32) % 64));
			v42 = i116a4c88712b642a(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, a2, v40, (lo::<2, 4>(v38)), 2u32, 3u32, a3);
			v43 = add_r(v37, v42);
			v45 = clt_r(v43, v36);
			v46 = bic_r(v1, v45);
			v47 = bsl_r(v46, v43, v36);
			v48 = lda_u32(v31, v1);
			v50 = clt_r(v47, v48);
			v51 = bic_r(v1, v50);
			v52 = bsl_r(v51, v48, v47);
			v56 = v52;
			break 'b3;
		} else {
			v54 = iab24ed8afb7e6f60(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49372548e5d3fa78(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v238: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i106c1ce1caa2ef29(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v136 = (((v126 as u64)) as *const u32).read_unaligned();
				v137 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v136);
				v138 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v140 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v140);
				v142 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v103);
				v147 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, splat64(v141 as u64), v115, v146);
				v149 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				v153 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v155 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v157 = lda_u32(add64(v135, splat64(36u64 as u64)), v103);
				v159 = cne_r(v157, splat(0u32 as u32));
				v160 = bic_r(v103, v159);
				v161 = bsl_r(v160, v153, v155);
				v162 = i3608013a68b3bf64(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v122);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v164 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v103);
				v169 = clt_r(v84, mul_r(v162, v166));
				v170 = and_r(v103, v169);
				v171 = any(&v170);
				if v171 {
					v174 = fla((cx.fp as u64).wrapping_add(45056), 480);
					i58ea2707874c98eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64));
					v176 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v170, 480);
					id3c98bed3369044e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64), v174, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v182 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v103);
				v186 = clt_r(v84, v184);
				v187 = and_r(v103, v186);
				v188 = any(&v187);
				if v188 {
					i6c449ec76a011685(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v187, v115, v125, splat64(v137 as u64), v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v193 = fla((cx.fp as u64).wrapping_add(60416), 216);
				i949b3acaaca5da10(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				v195 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v198 = fla((cx.fp as u64).wrapping_add(67328), 216);
				i949b3acaaca5da10(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v202 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v84, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((cx.fp as u64).wrapping_add(74240), 480);
					i58ea2707874c98eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v115, splat64(v137 as u64));
					v216 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v211, 480);
					i185e924da493f2c9(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, splat64(v137 as u64), v138, v214, v161, v84);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v221 = fla((cx.fp as u64).wrapping_add(89600), 216);
			i949b3acaaca5da10(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v103, 216);
			v224 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v225 = fla((cx.fp as u64).wrapping_add(96512), 480);
			i58ea2707874c98eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115, splat64(v137 as u64));
			v227 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v103, 480);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v234 = clt_r(v84, mul_r(v224, add_r(v230, splat(1u32 as u32))));
			v235 = and_r(v103, v234);
			v236 = any(&v235);
			if v236 {
				v238 = fla((cx.fp as u64).wrapping_add(111872), 480);
				i58ea2707874c98eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, v115, splat64(v137 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v235, 480);
				i92d507b8d63e3430(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, splat64(v137 as u64), v138, v238, v161, v84);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i493836c7b0d8405e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = ibc843359ed18ccca(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v55.wrapping_add(40u32) as u32), splat(v97 as u32), splat(a3 as u32));
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i0459f7f184c90ba5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `change_rows_change_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i499d02ef957f89cc(cx: Cx) {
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
	i30d79324a1f3517b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49a4ed86f0fb1650(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: u32;
	'b4: {
		v3 = k;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i6ddca2250ce3557a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v26, v27, v28) = (v3, 0u32, v20);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = clt_r(splat(v27 as u32), a3);
					v34 = and_r(v31, cne_r(v28, splat(4294967295u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						v39 = add64(a0, splat64(180u64 as u64));
						v40 = lda_u32(v39, v35);
						v41 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v35, a0, v40, v28, splat(2u32 as u32));
						v42 = lda_u32(v39, v35);
						v43 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v35, a0, v42, v28, splat(3u32 as u32));
						v44 = i6ddca2250ce3557a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v35, a0, a1, a2, splat(if false { u32::MAX } else { 0 }), v41, v43);
						v45 = bsl_r(v35, v44, v28);
						if v36 {
							v48 = v27.wrapping_add(1u32);
							(v26, v27, v28) = (v35, v48, v45);
							continue 'l3;
						} else {
							v24 = v45;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = ibdddef3abe456130(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i49de437cfb618cee(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v43: u64;
	v0 = k;
	v43 = (cx.fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `pl_fold`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a388eb2370c4ea1(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v48: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v124: R<4>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v276: bool;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v180: R<4>;
	let mut v291: u32;
	let mut v292: R<2>;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v196: bool;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v305: u32;
	let mut v308: R<2>;
	let mut v312: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v198: R<2>;
	let mut v271: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: u32;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v335: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v256: R<4>;
	let mut v356: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v418: R<2>;
	let mut v236: u32;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v361: bool;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v424: R<2>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v363: R<2>;
	let mut v450: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v397: R<4>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v498: R<4>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v538: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v523: u32;
	let mut v549: R<4>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v407: R<2>;
	let mut v555: R<2>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ld_u32(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		v92 = fla((cx.fp as u64).wrapping_add(9472), 64);
		v93 = fla((cx.fp as u64).wrapping_add(11520), 64);
		i5a08aac6c2c90a36(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55);
		v95 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(28672), &v89, 64);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(11520), &v89, 64);
		v99 = ld_u64(((cx.fp as u64).wrapping_add(11520).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v101 = ld_u64(((cx.fp as u64).wrapping_add(11520).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v103 = ld_u32(((cx.fp as u64).wrapping_add(11520).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v104 = add_r(v48, splat(424u32 as u32));
		v105 = add_r(v104, splat(0u32 as u32));
		v108 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v105), 1);
		v110 = ne64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v111 = add_r(v104, splat(4u32 as u32));
		v114 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v111), 1);
		v115 = add_r(v55, splat(48u32 as u32));
		(v118, v119, v120, v121) = (v89, 0u32, splat64(0u64 as u64), v115);
		'l3: loop {
			'b8: {
				v122 = any(&v118);
				if v122 {
					v126 = clt_r(splat(v119 as u32), v75);
					v127 = (v119 < 64u32);
					v129 = and_r(v126, splat(if v127 { u32::MAX } else { 0 }));
					v130 = and_r(v118, v129);
					v131 = any(&v130);
					if v131 {
						'b12: {
							if v127 {
								v136 = 4u32.wrapping_mul(v119);
								v137 = add_r(v104, splat(v136 as u32));
								v140 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v130, v137), 1);
								v141 = cat_w(v140, R([vdupq_n_u32(0); 2]));
								v144 = v141;
								break 'b12;
							} else {
								v144 = splat64(0u64 as u64);
								break 'b12;
							}
						}
						'b21: {
							v145 = add_r(v48, splat(680u32 as u32));
							v146 = 4u32.wrapping_mul(v119);
							v147 = add_r(v145, splat(v146 as u32));
							v150 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v130, v147), 1);
							v151 = cat_w(v150, R([vdupq_n_u32(0); 2]));
							v153 = lt64(splat64(0u64 as u64), v144);
							v154 = and_r(v130, v153);
							v155 = any(&v154);
							if v155 {
								v157 = add64(v144, v151);
								v159 = v120;
								v160 = add64(v159, v157);
								v162 = lt64(v160, v159);
								v163 = bic_r(v154, v162);
								v165 = bsl_w(v154, bsl_w(v163, v160, splat64(18446744073709551615u64 as u64)), v120);
								v166 = add_r(v121, splat(16u32 as u32));
								v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v154, v166), 1);
								v171 = sx64(v169);
								v172 = add_r(v121, splat(20u32 as u32));
								v175 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v154, v172), 1);
								v177 = sx64(v175);
								(v193, v194, v195) = (v154, 0u32, splat(4294967295u32 as u32));
								'l20: loop {
									'b33: {
										v196 = any(&v193);
										if v196 {
											v205 = clt_r(splat(v194 as u32), v103);
											v208 = and_r(v205, ceq_r(v195, splat(4294967295u32 as u32)));
											v209 = and_r(v193, v208);
											v210 = any(&v209);
											if v210 {
												'b43: {
													v213 = i49a4ed86f0fb1650(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v209, a0, v99, v101, splat(v194 as u32));
													v214 = add64(a0, splat64(180u64 as u64));
													v215 = lda_u32(v214, v209);
													v216 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v209, a0, v215, v213, splat(2u32 as u32));
													v217 = eq64(v216, v171);
													v218 = v217;
													v219 = and_r(v209, v218);
													v220 = any(&v219);
													if v220 {
														v223 = lda_u32(v214, v219);
														v224 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v219, a0, v223, v213, splat(3u32 as u32));
														v226 = bsl_r(v219, eq64(v224, v177), v217);
														v229 = v226;
														break 'b43;
													} else {
														v229 = v217;
														break 'b43;
													}
												}
												v230 = v229;
												v231 = and_r(v209, v230);
												v232 = bsl_r(v231, splat(v194 as u32), v195);
												v233 = bic_r(v209, v88);
												v234 = any(&v233);
												if v234 {
													v236 = v194.wrapping_add(1u32);
													(v193, v194, v195) = (v233, v236, v232);
													continue 'l20;
												} else {
													v198 = v232;
													break 'b33;
												}
											} else {
												v198 = v195;
												break 'b33;
											}
										} else {
											v198 = v195;
											break 'b33;
										}
									}
									v199 = bic_r(v154, v88);
									v201 = cne_r(v198, splat(4294967295u32 as u32));
									v202 = and_r(v199, v201);
									v203 = any(&v202);
									if v203 {
										'b51: {
											v239 = add_r(v48, splat(936u32 as u32));
											v241 = add_r(v239, mul_r(splat(8u32 as u32), v198));
											v243 = add64(splat64(a3 as u64), cat_w(v241, R([vdupq_n_u32(0); 2])));
											v244 = v119.wrapping_add(1u32);
											if ((v244 < 64u32)) {
												v248 = 4u32.wrapping_mul(v244);
												v249 = add_r(v104, splat(v248 as u32));
												v252 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v202, v249), 1);
												v253 = cat_w(v252, R([vdupq_n_u32(0); 2]));
												v256 = v253;
												break 'b51;
											} else {
												v256 = splat64(0u64 as u64);
												break 'b51;
											}
										}
										v257 = i9316de3216623673(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v202, v256, 65536u64);
										{ let i = words2(v241); stj_u64(v202, bsl_w(v202, { let w0 = l64(v257); let w1 = l64(v144); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v260 = add_r(v48, splat(1448u32 as u32));
										v262 = add_r(v260, mul_r(splat(4u32 as u32), v198));
										v264 = add64(splat64(a3 as u64), cat_w(v262, R([vdupq_n_u32(0); 2])));
										v265 = add_r(v121, splat(28u32 as u32));
										v268 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v202, v265), 1);
										{ let i = words2(v262); stj_u32(v202, v268, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v180 = v165;
										break 'b21;
									} else {
										v180 = v165;
										break 'b21;
									}
								}
							} else {
								v180 = v120;
								break 'b21;
							}
						}
						v181 = add_r(v121, splat(8u32 as u32));
						v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v181), 1);
						v189 = bsl_r(v130, add_r(v121, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v184)))), v121);
						v190 = bic_r(v130, v88);
						v191 = any(&v190);
						if v191 {
							v271 = v119.wrapping_add(1u32);
							(v118, v119, v120, v121) = (v190, v271, v180, v189);
							continue 'l3;
						} else {
							v124 = v180;
							break 'b8;
						}
					} else {
						v124 = v120;
						break 'b8;
					}
				} else {
					v124 = v120;
					break 'b8;
				}
			}
			(v274, v275) = (v89, 0u32);
			'l11: loop {
				'b19: {
					v276 = any(&v274);
					if v276 {
						v283 = clt_r(splat(v275 as u32), add_r(v75, splat(1u32 as u32)));
						v286 = and_r(v283, splat(if ((v275 < 64u32)) { u32::MAX } else { 0 }));
						v287 = and_r(v274, v286);
						v288 = any(&v287);
						if v288 {
							v291 = 4u32.wrapping_mul(v275);
							v292 = add_r(v104, splat(v291 as u32));
							{ let i = words2(v292); stj_u32(v287, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v297 = add_r(add_r(v48, splat(680u32 as u32)), splat(v291 as u32));
							{ let i = words2(v297); stj_u32(v287, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v301 = bic_r(v287, v88);
							v302 = any(&v301);
							if v302 {
								v305 = v275.wrapping_add(1u32);
								(v274, v275) = (v301, v305);
								continue 'l11;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b30: {
					v278 = v110;
					v279 = and_r(v89, v278);
					v280 = any(&v279);
					if v280 {
						v308 = add_r(v48, splat(420u32 as u32));
						{ let i = words2(v308); stj_u32(v279, v114, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v312 = add_r(v48, splat(408u32 as u32));
						{ let i = words2(v312); stj_u64(v279, v124, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b42: {
					v318 = add_r(v48, splat(16u32 as u32));
					v321 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v318), 1);
					v323 = ceq_r(v321, splat(0u32 as u32));
					v324 = and_r(v89, v323);
					v325 = bic_r(v89, v323);
					v326 = any(&v324);
					if v326 {
						'b46: {
							v329 = cne_r(v63, splat(4294967295u32 as u32));
							v330 = and_r(v324, v329);
							v331 = any(&v330);
							if v331 {
								v337 = fla((cx.fp as u64).wrapping_add(15360), 4);
								v338 = fla((cx.fp as u64).wrapping_add(15616), 4);
								v339 = i1d5e5703004e8f9e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v330, a0, v92, v63, v337, v338);
								v340 = cne_r(v339, splat(4294967295u32 as u32));
								v341 = v340;
								v342 = and_r(v330, v341);
								v343 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v345 = and_r(v340, cne_r(v343, splat(4294967295u32 as u32)));
								v346 = v345;
								v347 = and_r(v330, v346);
								v348 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v349 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v352 = bsl_r(v330, and_r(v345, cne_r(v348, v349)), splat(if false { u32::MAX } else { 0 }));
								v355 = v352;
								break 'b46;
							} else {
								v355 = splat(if false { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v356 = fla((cx.fp as u64).wrapping_add(15360), 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(15360)) as *mut u32).add(4 * r), v.0[r], v324.0[r]); } }
						(v359, v360) = (v324, v355);
						'l52: loop {
							'b63: {
								v361 = any(&v359);
								if v361 {
									v369 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
									v370 = clt_r(v369, v103);
									v373 = and_r(v370, ceq_r(v360, R([vdupq_n_u32(0); 2])));
									v374 = and_r(v359, v373);
									v375 = any(&v374);
									if v375 {
										'b71: {
											v378 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v379 = cne_r(v378, v63);
											v380 = v379;
											v381 = and_r(v374, v380);
											v382 = any(&v381);
											if v382 {
												v385 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v386 = i2c8e3c3de64955ca(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v381, a0, v92, v385);
												v387 = bsl_r(v381, v386, v379);
												v390 = v387;
												break 'b71;
											} else {
												v390 = v379;
												break 'b71;
											}
										}
										'b83: {
											v391 = v390;
											v392 = and_r(v374, v391);
											v393 = any(&v392);
											if v393 {
												v395 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v396 = (((cx.fp as u64).wrapping_add(15360).wrapping_add(first(&v392) as u64 * 4)) as *const u32).read_unaligned();
												v397 = ib6858512f554f724(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v392, a0, v92, v396);
												v399 = bsl_r(v392, lt64(splat64(0u64 as u64), v397), v390);
												v402 = v399;
												break 'b83;
											} else {
												v402 = v390;
												break 'b83;
											}
										}
										v403 = bsl_r(v374, v402, v360);
										v404 = bic_r(v374, v88);
										v405 = any(&v404);
										if v405 {
											v407 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											{ let v: R<2> = add_r(v407, splat(1u32 as u32)); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(15360)) as *mut u32).add(4 * r), v.0[r], v404.0[r]); } }
											(v359, v360) = (v404, v403);
											continue 'l52;
										} else {
											v363 = v403;
											break 'b63;
										}
									} else {
										v363 = v360;
										break 'b63;
									}
								} else {
									v363 = v360;
									break 'b63;
								}
							}
							v364 = bic_r(v324, v88);
							v365 = v363;
							v366 = and_r(v364, v365);
							v367 = bsl_r(v366, splat(1u32 as u32), splat(0u32 as u32));
							v334 = v367;
							break 'b42;
						}
					} else {
						v334 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b55: {
					v335 = any(&v325);
					if v335 {
						v413 = cne_r(v321, splat(4u32 as u32));
						v414 = and_r(v325, v413);
						v415 = any(&v414);
						if v415 {
							v420 = add_r(v48, splat(408u32 as u32));
							v423 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v414, v420), 1);
							v424 = add_r(v48, splat(0u32 as u32));
							v427 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v414, v424), 1);
							v428 = v427;
							v429 = add_r(v48, splat(420u32 as u32));
							v432 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v414, v429), 1);
							v433 = cat_w(v432, R([vdupq_n_u32(0); 2]));
							v434 = v428;
							v436 = lt64(splat64(1u64 as u64), v433);
							v437 = bic_r(v414, v436);
							v439 = if74d0aa8bbb8eb3a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v414, v434, bsl_w(v437, splat64(1u64 as u64), v433));
							v441 = lt64(splat64(1u64 as u64), v423);
							v442 = bic_r(v414, v441);
							v443 = bsl_w(v442, splat64(1u64 as u64), v423);
							(v446, v447, v448, v449) = (v414, 0u32, v443, splat(if false { u32::MAX } else { 0 }));
							'l58: loop {
								'b70: {
									v450 = any(&v446);
									if v450 {
										v458 = clt_r(splat(v447 as u32), v103);
										v459 = and_r(v446, v458);
										v460 = any(&v459);
										if v460 {
											'b80: {
												v463 = i2c8e3c3de64955ca(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v459, a0, v92, splat(v447 as u32));
												v465 = ceq_r(v463, R([vdupq_n_u32(0); 2]));
												v466 = and_r(v459, v465);
												v467 = bic_r(v459, v466);
												v468 = bic_r(v467, v88);
												v469 = any(&v468);
												if v469 {
													'b84: {
														v472 = add_r(v48, splat(152u32 as u32));
														v473 = 4u32.wrapping_mul(v447);
														v474 = add_r(v472, splat(v473 as u32));
														v477 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v468, v474), 1);
														v478 = cat_w(v477, R([vdupq_n_u32(0); 2]));
														v479 = ib6858512f554f724(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v468, a0, v92, v447);
														v480 = lt64(splat64(0u64 as u64), v478);
														v483 = and_r(v480, lt64(v478, v479));
														v484 = and_r(v468, v483);
														v485 = any(&v484);
														if v485 {
															v493 = if74d0aa8bbb8eb3a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v484, v448, v479);
															v495 = bsl_w(v484, bsl_w(v484, { let w0 = l64(v493); let w1 = l64(v478); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v448);
															v498 = v495;
															break 'b84;
														} else {
															v498 = v448;
															break 'b84;
														}
													}
													v499 = eq64(v423, splat64(0u64 as u64));
													v500 = v499;
													v501 = and_r(v468, v500);
													v503 = add_r(add_r(v48, splat(88u32 as u32)), splat(v447 as u32));
													v506 = ld_u8(base_on(&v501, 0u64.wrapping_add((a3 as u64))), ix_on(v501, v503), 1);
													v509 = and_r(v499, cne_r(v506, splat(0u32 as u32)));
													v510 = v509;
													v511 = and_r(v468, v510);
													v513 = lt64(splat64(1u64 as u64), v478);
													v514 = bic_r(v511, v513);
													v519 = and_r(v509, ge64(v479, mul64(splat64(2u64 as u64), bsl_w(v514, splat64(1u64 as u64), v478))));
													v520 = and_r(v468, v519);
													v521 = bsl_r(v520, splat(if true { u32::MAX } else { 0 }), v449);
													(v488, v489) = (v498, v521);
													break 'b80;
												} else {
													(v488, v489) = (v448, v449);
													break 'b80;
												}
											}
											v490 = bic_r(v459, v88);
											v491 = any(&v490);
											if v491 {
												v523 = v447.wrapping_add(1u32);
												(v446, v447, v448, v449) = (v490, v523, v488, v489);
												continue 'l58;
											} else {
												(v452, v453) = (v488, v489);
												break 'b70;
											}
										} else {
											(v452, v453) = (v448, v449);
											break 'b70;
										}
									} else {
										(v452, v453) = (v448, v449);
										break 'b70;
									}
								}
								v454 = bic_r(v414, v88);
								v455 = any(&v454);
								if v455 {
									'b89: {
										v526 = and_r(v454, v278);
										v527 = any(&v526);
										if v527 {
											'b92: {
												v530 = lt64(v439, splat64(250u64 as u64));
												v532 = and_r(v530, ge64(v423, splat64(250u64 as u64)));
												v533 = v532;
												v534 = bic_r(v526, v533);
												v535 = any(&v534);
												if v535 {
													v549 = i7779404ac838bbb1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v534, 8u64, v439);
													v551 = bsl_r(v534, lt64(v549, v423), v532);
													v554 = v551;
													break 'b92;
												} else {
													v554 = v532;
													break 'b92;
												}
											}
											v555 = bsl_r(v526, v554, v110);
											v538 = v555;
											break 'b89;
										} else {
											v538 = v110;
											break 'b89;
										}
									}
									v539 = v538;
									v540 = and_r(v454, v539);
									v541 = bic_r(v454, v539);
									v542 = bsl_r(v540, splat(2u32 as u32), v334);
									v545 = orr_r(ge64(v452, splat64(250u64 as u64)), v453);
									v546 = and_r(v541, v545);
									v547 = bsl_r(v546, splat(1u32 as u32), v542);
									v418 = v547;
									break 'b55;
								} else {
									v418 = v334;
									break 'b55;
								}
							}
						} else {
							v418 = v334;
							break 'b55;
						}
					} else {
						v418 = v334;
						break 'b55;
					}
				}
				if v90 {
					{ let i = words2(v56); stj_u32(v89, v418, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4a39710700d6ecaa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		i6eb42981a14047f8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_col_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4ae4a3875c4b49e5(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4af3609c9eae943c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v54: bool;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v65: bool;
	let mut v57: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v63: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u32;
	let mut v71: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v95: bool;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v93: bool;
	'b3: {
		v6 = k;
		v17 = (cx.fp as u64).wrapping_add(7424);
		v18 = (cx.fp as u64).wrapping_add(14336);
		i6eb42981a14047f8(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, true);
		v20 = (cx.fp as u64).wrapping_add(60416);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		v24 = (((v18.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v25 = (cx.fp as u64).wrapping_add(21248);
		v26 = a1.wrapping_add(4u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v28 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(23296);
		i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v28, v24);
		v31 = (cx.fp as u64).wrapping_add(43520);
		core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		core::ptr::copy((v29 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v35 = (((v29.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v36 = (((v26 as u64)) as *const u32).read_unaligned();
		v37 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v36);
		v38 = (cx.fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
		v40 = (((v38 as u64)) as *const u64).read_unaligned();
		v42 = (((v40.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 0u32)) {
			v54 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v47 = (((v38 as u64)) as *const u64).read_unaligned();
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v50 = v35.wrapping_add(24u64);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				if ((v51 >= v49)) {
					v65 = false;
					break 'b6;
				} else {
					v57 = 16u32.wrapping_mul(v51);
					(((v50 as u64)) as *mut u32).write_unaligned(v57);
					v59 = v35.wrapping_add(28u64);
					v60 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v59 as u64)) as *mut u32).write_unaligned(((v60 ^ 1u32)));
					v63 = (v57 < v49);
					v65 = v63;
					break 'b6;
				}
			}
			'b9: {
				v66 = (cx.fp as u64).wrapping_add(26112);
				i414158fc463613ce(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v17);
				v68 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 216);
				v70 = (((v66 as u64)) as *const u32).read_unaligned();
				v71 = (cx.fp as u64).wrapping_add(33024);
				i414158fc463613ce(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v17);
				core::ptr::copy((v68 as u64) as *const u8, (v71 as u64) as *mut u8, 216);
				v75 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v76 = v70.wrapping_add(v75);
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v78 = (((v38 as u64)) as *const u64).read_unaligned();
				v80 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v81 = v76.wrapping_mul(v80);
				v82 = v35.wrapping_add(32u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				if ((v83 >= v81)) {
					v95 = false;
					break 'b9;
				} else {
					v87 = 16u32.wrapping_mul(v83);
					(((v82 as u64)) as *mut u32).write_unaligned(v87);
					v89 = v35.wrapping_add(36u64);
					v90 = (((v89 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(((v90 ^ 1u32)));
					v93 = (v87 < v81);
					v95 = v93;
					break 'b9;
				}
			}
			if v65 {
				v54 = v65;
				break 'b3;
			} else {
				v54 = v95;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4b1ea42a65e86468(cx: Cx) {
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
	i2b8feb3cd85eb545(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

