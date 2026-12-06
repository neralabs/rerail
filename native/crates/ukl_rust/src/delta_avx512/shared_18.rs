//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32a5281b631257a3(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v37: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: bool;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v156: R<2>;
	let mut v157: i64;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v176: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v178: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v179: R<1>;
	let mut v263: u32;
	let mut v197: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v268: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v213: i64;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v220: R<1>;
	let mut v228: R<1>;
	let mut v275: bool;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: u64;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v277: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v313: R<1>;
	let mut v326: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v349: bool;
	let mut v389: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v391: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v426: u32;
	let mut v427: bool;
	let mut v419: R<1>;
	let mut v486: u64;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v509: R<2>;
	let mut v510: i64;
	let mut v511: R<2>;
	let mut v512: u64;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v537: bool;
	let mut v438: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v445: u64;
	let mut v452: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v539: R<1>;
	let mut v455: u32;
	let mut v467: u32;
	let mut v555: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v563: u32;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v571: bool;
	let mut v580: u32;
	let mut v581: bool;
	let mut v573: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v614: R<1>;
	let mut v592: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v599: u64;
	let mut v606: R<1>;
	let mut v627: u32;
	let mut v622: R<2>;
	let mut v609: u32;
	let mut v616: R<2>;
	let mut v617: u32;
	let mut v623: R<2>;
	let mut v625: R<1>;
	let mut v642: u32;
	let mut v618: i64;
	let mut v620: R<2>;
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
				i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v47);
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
				v89 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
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
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v62) & 15] as *const u8, (v100 as u64) as *mut u8, 80); }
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
								v156 = mul64(shr64(add64(add64(v149, mul64(splat64(4u64 as u64), add64(cat_w(v147, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v157 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v143, a0, 0u32);
								v170 = lda_u32(add64(v90, add64(v136, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v157 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v147)), R([vdupq_n_u32(0); 1])))), v143);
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
													v190 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v66, v188, splat(v189 as u32));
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
																v211 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v193, v197, v188, splat(v210 as u32));
																v213 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v215 = bsl_r(v193, ge64s(v211, splat64(v213 as u64)), splat(if v201 { u32::MAX } else { 0 }));
																v218 = v215;
																break 'b40;
															} else {
																v218 = splat(if v201 { u32::MAX } else { 0 });
																break 'b40;
															}
														}
														v220 = bsl_r(v193, ceq_r(v218, R([vdupq_n_u32(0); 1])), v191);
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
													v228 = lda_u32(add64(v90, add64(v156, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v183);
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
								v236 = if69343696141ceba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v121, a0, v47);
								v238 = bsl_r(v121, ceq_r(v236, R([vdupq_n_u32(0); 1])), splat(if v233 { u32::MAX } else { 0 }));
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
							v248 = id6a9ee7e4fb965e3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v245, splat64(a0 as u64), v66);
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
															v294 = lda_u8(add64(v91, cat_w(v274, R([vdupq_n_u32(0); 1]))), v288);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v304 = bsl_r(v288, ceq_r(v295, and_r((lo::<1, 2>(shrv64(splat64(v297 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v274), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v286);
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
																	v336 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v330, splat64(a0 as u64), v66, v335, v274);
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
																		v364 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v358, splat64(a0 as u64), v66, v363, v274);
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
												v377 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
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
																v401 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v397, v66, v387);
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
																		v421 = ceq_r(v419, R([vdupq_n_u32(0); 1]));
																		v422 = and_r(v397, v421);
																		v423 = bic_r(v397, v422);
																		v424 = any(&v423);
																		if v424 {
																			if4d18524233f7396(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v423, splat64(a0 as u64), v401);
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
																v490 = ia0a74b207867a644(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v481, v92, splat(((((v486.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v492 = v490;
																v494 = ne64(v492, splat64(0u64 as u64));
																v495 = and_r(v481, v494);
																v496 = any(&v495);
																if v496 {
																	'b96: {
																		v509 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v510 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, a0, 0u32);
																		v511 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v512 = (l64(v492)[first(&v495) & 15] as u64);
																		v514 = eq64(v492, splat64(v512 as u64));
																		v515 = bic_r(v495, v514);
																		v516 = any(&v515);
																		if v516 {
																			ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v492, splat64(v510 as u64));
																			v520 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v495, 8);
																			break 'b96;
																		} else {
																			i71d29fda31e20fed(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v495, v512, splat64(v510 as u64));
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
														v501 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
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
																		v555 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v66, v535);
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
																				v575 = ceq_r(v573, R([vdupq_n_u32(0); 1]));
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
																									v618 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, a0, v617);
																									v620 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v616, splat64(((v618 as u64)) as u64));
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
																					v623 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v577, v90, 0u32, v535, v622);
																					v625 = bsl_r(v577, (lo::<1, 2>(v623)), v536);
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

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32e1c00251b31878(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<1>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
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
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32f387328a21f81c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v26: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v64: u32;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v41 = clt_r(a1, splat(8u32 as u32));
						v42 = bic_r(v21, v41);
						v45 = clt_r(splat(v22 as u32), bsl_r(v42, splat(8u32 as u32), a1));
						v46 = and_r(v21, v45);
						v47 = any(&v46);
						if v47 {
							v50 = v23;
							v51 = bic_r(v46, v50);
							v55 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v22) as u64)) as u64)), v51);
							v59 = bsl_r(v46, orr_r(v23, ceq_r(v55, a2)), v23);
							v60 = bic_r(v46, v13);
							v61 = any(&v60);
							if v61 {
								v64 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v60, v64, v59);
								continue 'l3;
							} else {
								v26 = v59;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				v28 = ceq_r(v26, R([vdupq_n_u32(0); 1]));
				v29 = bic_r(v14, v28);
				v31 = lda_u8(add64(a0, splat64(48u64 as u64)), v29);
				v34 = ceq_r(v31, splat(0u32 as u32));
				v35 = bic_r(v29, v34);
				v38 = bsl_r(v14, bsl_r(v29, bsl_r(v35, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v38;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3306dd37ccf97778(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 1]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = i396bab42171d8544(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i331ab2e03d6fab9f(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i587d812feee64ea5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3388589b7c8b1862(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v119 = v67.wrapping_add(8u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v120);
				v123 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v125 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, ((v123 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v121, v125);
				v127 = (((v119 as u64)) as *const u32).read_unaligned();
				v128 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v127);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v58, v129);
				v132 = (((v130.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v128, v132);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33a5a4efb7ed975f(cx: Cx) {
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
	i954376179280dabd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33bf7f0ff1a0f57a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 15] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 15] as u64);
					v48 = (words1(v31)[first(&v46) & 15] as u32);
					v49 = (words1(v19)[first(&v46) & 15] as u32);
					v50 = (words1(a2)[first(&v46) & 15] as u32);
					v51 = i1794b5914ca40e6b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i0ffabcf8c2fa1d03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33cb610336cf1962(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v85: u32;
	let mut v89: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: R<1>;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v123: R<1>;
	let mut v135: R<1>;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v136: R<1>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v228: u32;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v281: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v306: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v455: u32;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v371: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v325: u32;
	let mut v328: R<2>;
	let mut v379: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v484: u32;
	let mut v485: u64;
	let mut v486: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v505: R<1>;
	let mut v511: R<1>;
	let mut v517: R<1>;
	let mut v523: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v543: R<2>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v403: R<2>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v381: R<1>;
	let mut v383: u32;
	let mut v385: R<2>;
	let mut v390: R<2>;
	let mut v391: i32;
	let mut v395: R<1>;
	let mut v418: bool;
	let mut v414: R<1>;
	let mut v552: R<1>;
	let mut v554: R<2>;
	let mut v559: R<1>;
	let mut v565: R<1>;
	let mut v582: R<1>;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v590: R<1>;
	let mut v591: u32;
	let mut v409: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v570: u32;
	let mut v571: u64;
	let mut v572: R<2>;
	let mut v574: R<1>;
	let mut v592: bool;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v580: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v444: u32;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v610: u32;
	let mut v616: R<1>;
	let mut v619: R<1>;
	let mut v625: R<1>;
	let mut v627: R<2>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v639: u32;
	let mut v640: u64;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v665: u32;
	let mut v666: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v670: u32;
	v14 = k;
	v57 = 0u32;
	v75 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3 as u64)) as *const u32).read_unaligned();
	v79 = (cx.fp as u64).wrapping_add(7936);
	v80 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v82 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v82 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	core::ptr::copy((v80 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	v85 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, a27);
	if ((v85 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v89 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, v85);
			v93 = a1.wrapping_add((((v85.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v96 = a2.wrapping_add(((v85.wrapping_mul(v77) as u64)));
			v102 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v103 = a4.wrapping_add(v102);
			v104 = a5.wrapping_add(v102);
			v107 = add_r(splat(a27.wrapping_sub(v89).wrapping_mul(16u32) as u32), a28);
			v112 = (((v103.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v107, splat(v112 as u32));
			v114 = v113;
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				'b8: {
					v119 = (((v104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v120 = (v119 != 0u32);
					if v120 {
						v135 = splat(if v120 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v131 = (((v104.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v133 = bsl_r(v115, splat(if ((v131 != 0u32)) { u32::MAX } else { 0 }), splat(if v120 { u32::MAX } else { 0 }));
						v135 = v133;
						break 'b8;
					}
				}
				v136 = bsl_r(v115, v135, v113);
				v123 = v136;
				break 'b7;
			} else {
				v123 = v113;
				break 'b7;
			}
		}
		v124 = v123;
		v125 = and_r(v14, v124);
		v126 = bic_r(v14, v125);
		v127 = any(&v126);
		if v127 {
			v139 = (((v93.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v140 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v126, v79, v139);
			v142 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v126, v79, v142);
			v145 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v146 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v126, v79, v145);
			v148 = (((v93.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v149 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v126, v79, v148);
			v151 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v152 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v126, v79, v151);
			v154 = (((v93.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v155 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v126, v79, v154);
			v156 = v152.wrapping_add(324u64);
			v157 = (((v156 as u64)) as *const u32).read_unaligned();
			v161 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v157 as u32), v107), splat(3u32 as u32))));
			v164 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v126, v161), 1);
			v167 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v168 = and_r(v126, v167);
			v169 = orr_r(v125, v168);
			v170 = bic_r(v126, v169);
			v171 = any(&v170);
			if v171 {
				v174 = (((v96 as u64)) as *const u32).read_unaligned();
				v176 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v177 = i1cd7acb996fe9116(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v170, v140, v149, v152, v107, v174);
				v178 = i537d8f83edab56a9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v170, v140, v149, v152, v107, v174, v176);
				v179 = cne_r(v178, splat(4294967295u32 as u32));
				v181 = and_r(v179, cne_r(v178, splat(4294967294u32 as u32)));
				v183 = and_r(v181, cne_r(v178, splat(4294967293u32 as u32)));
				v187 = ceq_r(and_r(v183, cne_r(v178, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v188 = and_r(v170, v187);
				v189 = orr_r(v169, v188);
				v190 = bic_r(v170, v189);
				v191 = any(&v190);
				if v191 {
					'b19: {
						v194 = (((v156 as u64)) as *const u32).read_unaligned();
						v198 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v194 as u32), v107), splat(0u32 as u32))));
						v201 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v190, v198), 1);
						v202 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v190, v140, v201, v174);
						v203 = and_r(v164, splat(268435455u32 as u32));
						v204 = add_r(v202, splat(8u32 as u32));
						v207 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v190, v204), 1);
						v208 = (cx.fp as u64).wrapping_add(23552);
						v209 = v93.wrapping_add(56u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v190, v79, v210);
						v212 = v93.wrapping_add(60u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v190, v79, v213);
						v216 = (((v93.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v217 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v190, v79, v216);
						v218 = (cx.fp as u64).wrapping_add(25344);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v190, v93, v211, v214, 5u32, v176, 2u32, v217);
						v220 = (cx.fp as u64).wrapping_add(36864);
						core::ptr::copy((v220 as u64) as *const u8, (v218 as u64) as *mut u8, 56);
						core::ptr::copy((v218 as u64) as *const u8, (v208 as u64) as *mut u8, 56);
						v224 = (((v218.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v226 = add_r(splat(v176.wrapping_mul(8u32) as u32), v178);
						v228 = (((v149.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v231 = add_r(add_r(splat(v228 as u32), mul_r(splat(128u32 as u32), v226)), splat(8u32 as u32));
						v234 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v190, v231), 1);
						v235 = cne_r(v234, splat(0u32 as u32));
						v236 = i9035bf85dba5e272(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v190, v140, v149, v152, v107, v174);
						v238 = cne_r(v236, splat(4294967295u32 as u32));
						v239 = and_r(v190, v238);
						v240 = any(&v239);
						if v240 {
							v243 = i02d7ad367b36fd6d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v239, splat64(v79 as u64), v140, v143, v146, v149, v208, v152, v155, v107, v174, v176);
							v245 = ceq_r(v243, splat(4294967295u32 as u32));
							v246 = and_r(v239, v245);
							v247 = orr_r(v189, v246);
							v248 = bic_r(v239, v247);
							v249 = any(&v248);
							if v249 {
								'b25: {
									v256 = mul_r(splat(4u32 as u32), v243);
									v259 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v256, splat(2u32 as u32))));
									v262 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v248, v259), 1);
									v263 = cat_w(v262, R([vdupq_n_u32(0); 1]));
									v266 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v256, splat(1u32 as u32))));
									v269 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v248, v266), 1);
									v272 = add64(v263, sx64(v269));
									v273 = cne_r(v203, splat(268435455u32 as u32));
									v276 = and_r(v273, cne_r(v203, splat(268435454u32 as u32)));
									v277 = and_r(v248, v276);
									v278 = any(&v277);
									if v278 {
										v281 = add_r(splat(5u32 as u32), v178);
										v285 = ld_u32((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v277, v281), 4);
										v286 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v277, v79, v285);
										(v304, v305) = (v277, 0u32);
										'l24: loop {
											'b36: {
												v306 = any(&v304);
												if v306 {
													v314 = clt_r(splat(v305 as u32), v207);
													v315 = and_r(v304, v314);
													v316 = any(&v315);
													if v316 {
														v319 = if3c8e0f1cdcb1b76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v315, v79, v140, v143, v146, v149, v208, v152, v107, v202, v305);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v315, v286, v203, splat(v305 as u32), v319);
														v321 = bic_r(v315, v247);
														v322 = any(&v321);
														if v322 {
															v325 = v305.wrapping_add(1u32);
															(v304, v305) = (v321, v325);
															continue 'l24;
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
											'b48: {
												v308 = bic_r(v277, v247);
												v309 = v235;
												v310 = and_r(v308, v309);
												v311 = any(&v310);
												if v311 {
													v328 = i9698d08d7f1b1fe1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v310, v79, v140, v149, v208, v152, v107);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v310, v286, v203, v207, v328);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v333 = eq64(v263, splat64((0i64 as i64) as u64));
											v334 = bic_r(v308, v333);
											v336 = bsl_r(v334, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v338 = lda_u64(add64(v286, splat64(600u64 as u64)), v308);
											v343 = add64(v286, add64(v338, cat_w(mul_r(splat(4u32 as u32), v203), R([vdupq_n_u32(0); 1]))));
											v344 = v336;
											sta_u32(v343, v308, v344);
											i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v308, v286, v203, v344);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v291 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v256, splat(3u32 as u32))));
								v294 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v248, v291), 1);
								v295 = eq64(v263, v272);
								v298 = orr_r(v295, ceq_r(v294, splat(268435455u32 as u32)));
								v299 = and_r(v248, v298);
								v300 = orr_r(v247, v299);
								v301 = bic_r(v248, v300);
								v302 = any(&v301);
								if v302 {
									'b45: {
										v348 = i9035bf85dba5e272(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v301, v140, v149, v152, v107, v174);
										v352 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v348), splat(4u32 as u32))));
										v355 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v301, v352), 1);
										v357 = add_r(splat(5u32 as u32), and_r(v355, splat(7)));
										v361 = ld_u32((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v301, v357), 4);
										v362 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v301, v79, v361);
										v364 = lt64s(splat64((0i64 as i64) as u64), v263);
										v365 = and_r(v301, v364);
										v366 = any(&v365);
										if v366 {
											(v377, v378) = (v365, 0u32);
											'l44: loop {
												'b58: {
													v379 = any(&v377);
													if v379 {
														v398 = clt_r(splat(v378 as u32), v207);
														v399 = and_r(v377, v398);
														v400 = any(&v399);
														if v400 {
															v403 = if3c8e0f1cdcb1b76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v399, v79, v140, v143, v146, v149, v208, v152, v107, v202, v378);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v399, v362, v294, splat(v378 as u32), v403);
															v405 = bic_r(v399, v300);
															v406 = any(&v405);
															if v406 {
																v409 = v378.wrapping_add(1u32);
																(v377, v378) = (v405, v409);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v381 = bic_r(v365, v300);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v381, v362, v294, v207, v263);
												v383 = ((-1i64 as i32) as u32);
												v385 = lda_u64(add64(v362, splat64(600u64 as u64)), v381);
												v390 = add64(v362, add64(v385, cat_w(mul_r(splat(4u32 as u32), v294), R([vdupq_n_u32(0); 1]))));
												v391 = (v383 as i32);
												sta_u32(v390, v381, splat(v391 as u32));
												i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v381, v362, v294, splat(v391 as u32));
												v395 = bsl_r(v381, add_r(v294, splat(1u32 as u32)), v294);
												v371 = v395;
												break 'b45;
											}
										} else {
											v371 = v294;
											break 'b45;
										}
									}
									'b60: {
										v373 = lt64s(splat64((0i64 as i64) as u64), v272);
										v374 = and_r(v301, v373);
										v375 = any(&v374);
										if v375 {
											(v416, v417) = (v374, 0u32);
											'l59: loop {
												'b73: {
													v418 = any(&v416);
													if v418 {
														v433 = clt_r(splat(v417 as u32), v207);
														v434 = and_r(v416, v433);
														v435 = any(&v434);
														if v435 {
															v438 = if3c8e0f1cdcb1b76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v434, v79, v140, v143, v146, v149, v208, v152, v107, v202, v417);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v434, v362, v371, splat(v417 as u32), v438);
															v440 = bic_r(v434, v300);
															v441 = any(&v440);
															if v441 {
																v444 = v417.wrapping_add(1u32);
																(v416, v417) = (v440, v444);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v420 = bic_r(v374, v300);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v420, v362, v371, v207, v272);
												v423 = lda_u64(add64(v362, splat64(600u64 as u64)), v420);
												sta_u32(add64(v362, add64(v423, cat_w(mul_r(splat(4u32 as u32), v371), R([vdupq_n_u32(0); 1])))), v420, splat((1i64 as i32) as u32));
												i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v420, v362, v371, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v414 = orr_r(v300, v301);
									v252 = v414;
									break 'b19;
								} else {
									v252 = v300;
									break 'b19;
								}
							} else {
								v252 = v247;
								break 'b19;
							}
						} else {
							v252 = v189;
							break 'b19;
						}
					}
					v253 = bic_r(v190, v252);
					v254 = any(&v253);
					if v254 {
						v448 = ceq_r(v203, splat(268435455u32 as u32));
						v449 = and_r(v253, v448);
						v450 = orr_r(v252, v449);
						v451 = bic_r(v253, v450);
						v452 = any(&v451);
						if v452 {
							'b39: {
								v455 = (((v156 as u64)) as *const u32).read_unaligned();
								v459 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v455 as u32), v107), splat(2u32 as u32))));
								v462 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v451, v459), 1);
								v464 = v462;
								v465 = iab79d63128ad4b9e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v451, v140, v149, v152, v107, v174, v176);
								v466 = i5896f9af319776ea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v451, v79, v140, v143, v146, v149, v208, v152, v155, v107, v202, v465, v174, v176);
								v468 = and_r(v235, splat(if ((v224 != 0u32)) { u32::MAX } else { 0 }));
								v469 = v468;
								v470 = and_r(v451, v469);
								v471 = any(&v470);
								if v471 {
									v474 = fla((cx.fp as u64).wrapping_add(28160), 128);
									v475 = i5c06750d82f8ecb0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v470, splat64(v79 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v208 as u64), splat64(v152 as u64), v107, v202, v474);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v478 = v464;
								v480 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v478.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v481 = and_r(v451, v480);
								v482 = any(&v481);
								if v482 {
									'b61: {
										v484 = (((v209 as u64)) as *const u32).read_unaligned();
										v485 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v481, v79, v484);
										v486 = fla((cx.fp as u64).wrapping_add(33280), 176);
										cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v79 as u64); 16], &v481, 176);
										v488 = mul_r(splat(8u32 as u32), v177);
										v491 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(2u32 as u32))));
										v493 = add64(splat64(v149 as u64), cat_w(v491, R([vdupq_n_u32(0); 1])));
										v494 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v481, v491), 1);
										v495 = i516b62683168d85a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v481, v486, splat64(v155 as u64), v466, v207, v494);
										v496 = mul_r(splat(8u32 as u32), v203);
										v499 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(0u32 as u32))));
										{ let i = words1(v499); stj_u32(v481, v177, |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v505 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(1u32 as u32))));
										{ let i = words1(v505); stj_u32(v481, v495, |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v511 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(2u32 as u32))));
										{ let i = words1(v511); stj_u32(v481, splat(0u32 as u32), |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v517 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(3u32 as u32))));
										{ let i = words1(v517); stj_u32(v481, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v523 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(4u32 as u32))));
										v525 = add64(splat64(v485 as u64), cat_w(v523, R([vdupq_n_u32(0); 1])));
										v526 = and_r(v481, v469);
										v527 = bic_r(v481, v469);
										v528 = any(&v526);
										if v528 {
											v535 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v526, v491), 1);
											v538 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(1u32 as u32))));
											v541 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v526, v538), 1);
											v543 = ie59698d03e9e57de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v526, v79, v535, v495, sub_r(v541, splat(1u32 as u32)));
											v544 = lo::<1, 2>(v543);
											v547 = v544;
											break 'b61;
										} else {
											v547 = splat(v57 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v523); stj_u32(v481, bsl_r(v527, splat(0u32 as u32), v547), |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v552 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(5u32 as u32))));
										v554 = add64(splat64(v485 as u64), cat_w(v552, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v552); stj_u32(v481, bsl_r(v527, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v559 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(6u32 as u32))));
										{ let i = words1(v559); stj_u32(v481, splat(0u32 as u32), |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v565 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(7u32 as u32))));
										{ let i = words1(v565); stj_u32(v481, splat(0u32 as u32), |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v528 {
											v570 = (((v212 as u64)) as *const u32).read_unaligned();
											v571 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v526, v79, v570);
											v572 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v574 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i1365cfd7fc4425ea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v526, splat64(v79 as u64), splat64(v149 as u64), splat64(v208 as u64), splat64(v571 as u64), v178, v572, v207, splat(if false { u32::MAX } else { 0 }), orr_r(v574, add_r(v203, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v580 = orr_r(v450, v481);
									v531 = v580;
									break 'b55;
								} else {
									v531 = v450;
									break 'b55;
								}
							}
							v532 = bic_r(v451, v531);
							v533 = any(&v532);
							if v533 {
								v582 = add_r(splat(5u32 as u32), v178);
								v586 = ld_u32((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v532, v582), 4);
								v587 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v532, v79, v586);
								(v590, v591) = (v532, 0u32);
								'l70: loop {
									'b81: {
										v592 = any(&v590);
										if v592 {
											v599 = clt_r(splat(v591 as u32), v207);
											v600 = and_r(v590, v599);
											v601 = any(&v600);
											if v601 {
												v604 = if3c8e0f1cdcb1b76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v600, v79, v140, v143, v146, v149, v208, v152, v107, v202, v591);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v600, v587, v203, splat(v591 as u32), v604);
												v606 = bic_r(v600, v531);
												v607 = any(&v606);
												if v607 {
													v610 = v591.wrapping_add(1u32);
													(v590, v591) = (v606, v610);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v594 = v235;
										v595 = and_r(v532, v594);
										v596 = any(&v595);
										if v596 {
											v616 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v466), splat(2u32 as u32))));
											v619 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v595, v616), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v595, v587, v203, v207, cat_w(sub_r(splat(4294967295u32 as u32), v619), R([vdupq_n_u32(0); 1])));
											break 'b86;
										} else {
											break 'b86;
										}
									}
									'b89: {
										v625 = v478;
										v627 = lda_u64(add64(v587, splat64(600u64 as u64)), v532);
										v632 = add64(v587, add64(v627, cat_w(mul_r(splat(4u32 as u32), v203), R([vdupq_n_u32(0); 1]))));
										v633 = v625;
										sta_u32(v632, v532, v633);
										i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v532, v587, v203, v633);
										v636 = and_r(v532, v469);
										v637 = any(&v636);
										if v637 {
											v639 = (((v212 as u64)) as *const u32).read_unaligned();
											v640 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v636, v79, v639);
											v641 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v642 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v79 as u64); 16], &v636, 176);
											v647 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v177), splat(2u32 as u32))));
											v650 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v636, v647), 1);
											v651 = i516b62683168d85a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v636, v642, splat64(v155 as u64), v466, v207, v650);
											v652 = cne_r(v651, splat(4294967295u32 as u32));
											v653 = R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i1365cfd7fc4425ea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v636, splat64(v79 as u64), splat64(v149 as u64), splat64(v208 as u64), splat64(v640 as u64), v178, v641, v207, v652, orr_r(v653, add_r(v203, splat(1u32 as u32))));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									v661 = and_r(v468, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v478.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v662 = and_r(v532, v661);
									v663 = any(&v662);
									if v663 {
										v665 = (((v212 as u64)) as *const u32).read_unaligned();
										v666 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v662, v79, v665);
										v667 = (((v209 as u64)) as *const u32).read_unaligned();
										v668 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v662, v79, v667);
										v670 = (((v668.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i839150ee747cbbc7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v662, splat64(v666 as u64), splat(v670 as u32), v178, v587, v203);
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

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i340748de509d2cdd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v54: R<1>;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v108: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v114: bool;
	let mut v94: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v141: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v28 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = add64(a2, splat64(8u64 as u64));
			v33 = lda_u64(v32, v29);
			v34 = mul_r(splat(8u32 as u32), v25);
			v40 = lda_u32(add64(v33, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v47 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v48 = lda_u64(v32, v29);
			v54 = lda_u32(add64(v48, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			(v62, v63, v64, v65) = (v29, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v66 = any(&v62);
					if v66 {
						v75 = clt_r(splat(v63 as u32), a6);
						v76 = and_r(v62, v75);
						v77 = any(&v76);
						if v77 {
							v80 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, v40, v47, v54, splat(v63 as u32));
							v84 = lda_u64(add64(a5, splat64((((v63 as u64)).wrapping_mul(8u64)) as u64)), v76);
							v86 = ne64(v80, v84);
							v87 = and_r(v76, v86);
							v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v64);
							v89 = orr_r(v65, v87);
							v90 = bic_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								v94 = v63.wrapping_add(1u32);
								(v62, v63, v64, v65) = (v90, v94, v88, v89);
								continue 'l3;
							} else {
								(v68, v69) = (v89, v88);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					} else {
						(v68, v69) = (v65, v64);
						break 'b11;
					}
				}
				v70 = bic_r(v29, v68);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v69);
				v72 = orr_r(v68, v70);
				(v57, v58) = (v72, v71);
				break 'b4;
			}
		} else {
			(v57, v58) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v59 = bic_r(v2, v57);
		v60 = any(&v59);
		if v60 {
			v97 = lda_u64(a2, v59);
			v99 = lda_u32(add64(a2, splat64(32u64 as u64)), v59);
			v104 = lda_u32(add64(v97, mul64(cat_w(add_r(v99, a3), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
			v105 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v59, a0, v104);
			(v110, v111, v112, v113) = (v59, 0u32, v58, v57);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(splat(v111 as u32), a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v123, v105, v25, splat(v111 as u32));
							v131 = lda_u64(add64(a5, splat64((((v111 as u64)).wrapping_mul(8u64)) as u64)), v123);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v141 = v111.wrapping_add(1u32);
								(v110, v111, v112, v113) = (v137, v141, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v59, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v58;
			break 'b13;
		}
	}
	return v108;
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i343ea04fb9427d9d(cx: Cx) {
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
	ic0201787b35085d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3488519ed370c55f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ic9e020f9e32682c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34a806fc1d5ba13c(cx: Cx) {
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
	id30ab971bff883e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34b5791f924073c1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: i64;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a6)[first(&v0) & 15] as u64);
		v25 = eq64(a6, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla((cx.fp as u64).wrapping_add(1792), 8);
			v31 = icf71eb1f40564d61(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v30, a6);
			v33 = cne_r(v31, splat(4294967295u32 as u32));
			v34 = and_r(v0, v33);
			v35 = bic_r(v0, v34);
			v36 = any(&v35);
			if v36 {
				v43 = lda_u64(add64(a0, splat64(176u64 as u64)), v35);
				v44 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v45 = sx64(a3);
				v46 = ((-1i64 as i32) as i64);
				v47 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v35, a1, 1u32, v43, v44, v45, splat64(v46 as u64), a4, v47);
				v49 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				v51 = lda_u64(add64(a0, splat64(184u64 as u64)), v35);
				v53 = i91453bb922fb79c4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v35, a0, a1, a2, a3, a5, v49, eq64(a4, v51), a6);
				v55 = cne_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v35, v55);
				v57 = bsl_r(v56, v53, v31);
				v58 = orr_r(v34, v56);
				v59 = bic_r(v35, v58);
				v60 = any(&v59);
				if v60 {
					'b10: {
						v63 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v59, a0, a5, 30u32);
						v65 = ceq_r(v63, splat(4294967295u32 as u32));
						v66 = bic_r(v59, v65);
						v67 = any(&v66);
						if v67 {
							v70 = i3b925d5bdd7ec6c7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, a2, a3, v63, a6);
							v71 = bsl_r(v66, v70, splat(4294967295u32 as u32));
							v74 = v71;
							break 'b10;
						} else {
							v74 = splat(4294967295u32 as u32);
							break 'b10;
						}
					}
					v75 = bsl_r(v59, v74, v57);
					v40 = v75;
					break 'b5;
				} else {
					v40 = v57;
					break 'b5;
				}
			} else {
				v40 = v31;
				break 'b5;
			}
		} else {
			v38 = i3f04e8e8a92d3b73(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, a3, a4, a5, v23);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34c85e433d2cfd63(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v5, v9);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v19, v20);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v9);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

