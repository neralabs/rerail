//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e488dc2e26a8747(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v193: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v195: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v196: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v301: bool;
	let mut v240: R<1>;
	let mut v248: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v339: R<1>;
	let mut v352: bool;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v375: bool;
	let mut v415: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v417: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v445: R<1>;
	let mut v508: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<1>;
	let mut v460: R<2>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<2>;
	let mut v469: u64;
	let mut v474: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v531: R<2>;
	let mut v532: u64;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v556: R<1>;
	let mut v557: u32;
	let mut v558: R<1>;
	let mut v477: u32;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v539: u64;
	let mut v540: u64;
	let mut v544: u64;
	let mut v545: u64;
	let mut v559: bool;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v561: R<1>;
	let mut v489: u32;
	let mut v577: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: u32;
	let mut v592: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v567: R<1>;
	let mut v593: bool;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v595: R<1>;
	let mut v610: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v617: R<2>;
	let mut v619: u64;
	let mut v624: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v627: u32;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v636: R<2>;
	let mut v632: R<1>;
	let mut v637: bool;
	let mut v644: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v639: R<2>;
	let mut v660: u32;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v640: R<2>;
	let mut v642: R<1>;
	let mut v657: u32;
	v11 = k;
	v32 = 0u32;
	v33 = 0u64;
	v38 = false;
	v43 = 0u64;
	v45 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v11, v45, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v59 = any(&v47);
		if v59 {
			v62 = cne_r(v48, splat(4294967295u32 as u32));
			v63 = and_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				'b8: {
					v67 = fla((fp as u64).wrapping_add(768), 80);
					v68 = (l64(a0)[first(&v63) & 15] as u64);
					v70 = eq64(a0, splat64(v68 as u64));
					v71 = bic_r(v63, v70);
					v72 = any(&v71);
					if v72 {
						v75 = (fp as u64).wrapping_add(768);
						v76 = (fp as u64).wrapping_add(17920);
						icc402c2985a8e6cf(cx, fp.wrapping_add(9216), v63, a0, v48, v75.wrapping_sub(v76));
						break 'b8;
					} else {
						v80 = (fp as u64).wrapping_add(768);
						v81 = (fp as u64).wrapping_add(17920);
						i93a0aee9a71cb20b(cx, fp.wrapping_add(9216), v63, v68, v48, v80.wrapping_sub(v81));
						break 'b8;
					}
				}
				v86 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v88 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v90 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v92 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v94 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v96 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v98 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v100 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v102 = cne_r(ld_u8(((fp as u64).wrapping_add(768).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v103 = bsl_w(v63, v86, v49);
				v104 = bsl_w(v63, v88, v50);
				v105 = bsl_w(v63, v90, v51);
				v106 = bsl_r(v63, v92, v52);
				v107 = bsl_r(v63, v94, v53);
				v108 = bsl_r(v63, v96, v54);
				v109 = bsl_r(v63, v98, v55);
				v110 = bsl_r(v63, v100, v56);
				v111 = bsl_r(v63, v102, v57);
				v112 = sub_r(v108, v107);
				cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(768), iota(0), 80), &v63, 80);
				v116 = ceq_r(v112, splat(0u32 as u32));
				v117 = and_r(v63, v116);
				v118 = bic_r(v63, v117);
				v119 = any(&v118);
				if v119 {
					'b15: {
						v121 = v111;
						v122 = and_r(v118, v121);
						v123 = any(&v122);
						if v123 {
							'b16: {
								v126 = add64(a0, splat64(304u64 as u64));
								v127 = lda_u32(v126, v122);
								v129 = cne_r(v127, splat(0u32 as u32));
								v130 = and_r(v122, v129);
								v131 = bic_r(v122, v129);
								v132 = any(&v130);
								if v132 {
									v141 = lda_u64(add64(a0, splat64(280u64 as u64)), v130);
									v149 = lda_u64(add64(v103, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v141, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
									v152 = v149;
									break 'b16;
								} else {
									v152 = splat64(v33 as u64);
									break 'b16;
								}
							}
							v153 = bsl_w(v131, splat64(0u64 as u64), v152);
							v155 = eq64(v153, splat64(0u64 as u64));
							v156 = and_r(v122, v155);
							v158 = bsl_r(v156, add_r(v58, v112), v58);
							v159 = orr_r(v117, v156);
							v160 = bic_r(v122, v159);
							v161 = any(&v160);
							if v161 {
								v164 = lda_u32(add64(v103, splat64(632u64 as u64)), v160);
								v166 = v153;
								v173 = mul64(shr64(add64(add64(v166, mul64(splat64(4u64 as u64), add64(cat_w(v164, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v174 = i6fe75966d662e33c(cx, fp.wrapping_add(9216), v160, a0, 0u32);
								v187 = lda_u32(add64(v103, add64(v153, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v174, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v164)), R([vdupq_n_u32(0); 1])))), v160);
								(v190, v191, v192) = (v160, v187, v158);
								'l23: loop {
									'b31: {
										v193 = any(&v190);
										if v193 {
											v199 = cne_r(v191, splat(0u32 as u32));
											v200 = and_r(v190, v199);
											v201 = any(&v200);
											if v201 {
												'b40: {
													v205 = sub_r(add_r(v107, v191), splat(1u32 as u32));
													v206 = lda_u32(v126, v200);
													v207 = id96fdf93cee7f9ce(cx, fp.wrapping_add(9216), v200, a0, v67, v205, v206);
													v208 = ceq_r(v207, splat((0i64 as i32) as u32));
													v209 = v208;
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														'b42: {
															v214 = fla((fp as u64).wrapping_add(9472), 80);
															cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(768), &v210, 80);
															v216 = add64(a0, splat64(352u64 as u64));
															v217 = lda_u32(v216, v210);
															v218 = cne_r(v217, splat(4294967295u32 as u32));
															v219 = v218;
															v220 = and_r(v210, v219);
															v221 = any(&v220);
															if v221 {
																v230 = lda_u32(v216, v220);
																v231 = i48914bcf376cec16(cx, fp.wrapping_add(12800), v220, v214, v205, v230);
																v233 = lda_u64(add64(a0, splat64(360u64 as u64)), v220);
																v235 = bsl_r(v220, ge64s(v231, v233), v218);
																v238 = v235;
																break 'b42;
															} else {
																v238 = v218;
																break 'b42;
															}
														}
														v240 = bsl_r(v210, ceq_r(v238, R([vdupq_n_u32(0); 1])), v208);
														v224 = v240;
														break 'b40;
													} else {
														v224 = v208;
														break 'b40;
													}
												}
												v225 = v224;
												v226 = and_r(v200, v225);
												v228 = bsl_r(v226, add_r(v192, splat(1u32 as u32)), v192);
												if v201 {
													v248 = lda_u32(add64(v103, add64(v173, cat_w(mul_r(splat(4u32 as u32), sub_r(v191, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v200);
													(v190, v191, v192) = (v200, v248, v228);
													continue 'l23;
												} else {
													v195 = v228;
													break 'b31;
												}
											} else {
												v195 = v192;
												break 'b31;
											}
										} else {
											v195 = v192;
											break 'b31;
										}
									}
									v196 = orr_r(v159, v160);
									(v135, v136) = (v196, v195);
									break 'b15;
								}
							} else {
								(v135, v136) = (v159, v158);
								break 'b15;
							}
						} else {
							(v135, v136) = (v117, v58);
							break 'b15;
						}
					}
					v137 = bic_r(v118, v135);
					v138 = any(&v137);
					if v138 {
						'b24: {
							v251 = add64(a0, splat64(304u64 as u64));
							v252 = lda_u32(v251, v137);
							v253 = cne_r(v252, splat(0u32 as u32));
							v254 = v253;
							v255 = and_r(v137, v254);
							v256 = any(&v255);
							if v256 {
								v259 = i4e3ba08dc25affc4(cx, fp.wrapping_add(9216), v255, a0, v48);
								v261 = bsl_r(v255, ceq_r(v259, R([vdupq_n_u32(0); 1])), v253);
								v264 = v261;
								break 'b24;
							} else {
								v264 = v253;
								break 'b24;
							}
						}
						v265 = v264;
						v266 = and_r(v137, v265);
						v267 = orr_r(v135, v266);
						v268 = bic_r(v137, v267);
						v269 = any(&v268);
						if v269 {
							v271 = i3587a0eec0778429(cx, fp.wrapping_add(9216), v268, a0, v67);
							v272 = v271;
							v273 = and_r(v268, v272);
							v274 = add64(a0, splat64(332u64 as u64));
							v275 = lda_u32(v274, v273);
							v276 = add64(a0, splat64(328u64 as u64));
							v277 = lda_u32(v276, v273);
							v280 = bsl_r(v273, add_r(v136, sub_r(v275, v277)), v136);
							v281 = orr_r(v267, v273);
							v282 = bic_r(v268, v281);
							v283 = any(&v282);
							if v283 {
								v286 = lda_u32(v251, v282);
								v288 = ceq_r(v286, splat(0u32 as u32));
								v289 = and_r(v282, v288);
								v291 = bsl_r(v289, add_r(v280, v112), v280);
								v292 = orr_r(v281, v289);
								v293 = bic_r(v282, v292);
								v294 = any(&v293);
								if v294 {
									(v299, v300) = (v293, splat(0u32 as u32));
									'l41: loop {
										'b49: {
											v301 = any(&v299);
											if v301 {
												'b50: {
													v309 = lda_u32(v251, v299);
													v310 = clt_r(v300, v309);
													v312 = and_r(v310, clt_r(v300, v110));
													v313 = v312;
													v314 = and_r(v299, v313);
													v315 = any(&v314);
													if v315 {
														v320 = lda_u8(add64(v104, cat_w(v300, R([vdupq_n_u32(0); 1]))), v314);
														v321 = v320;
														v323 = lda_u64(add64(a0, splat64(280u64 as u64)), v314);
														v330 = bsl_r(v314, ceq_r(v321, and_r((lo::<1, 2>(shrv64(v323, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v300), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v312);
														v333 = v330;
														break 'b50;
													} else {
														v333 = v312;
														break 'b50;
													}
												}
												v334 = v333;
												v335 = and_r(v299, v334);
												v336 = any(&v335);
												if v336 {
													v339 = bsl_r(v335, add_r(v300, splat(1u32 as u32)), v300);
													(v299, v300) = (v335, v339);
													continue 'l41;
												} else {
													break 'b49;
												}
											} else {
												break 'b49;
											}
										}
										'b56: {
											v303 = lda_u32(v251, v293);
											v305 = ceq_r(v300, v303);
											v306 = and_r(v293, v305);
											v307 = any(&v306);
											if v307 {
												(v349, v350, v351) = (v306, v107, v108);
												'l55: loop {
													'b63: {
														v352 = any(&v349);
														if v352 {
															v355 = clt_r(v350, v351);
															v356 = and_r(v349, v355);
															v357 = any(&v356);
															if v357 {
																v361 = R(core::array::from_fn(|r| vshlq_u32(add_r(v350, v351).0[r], vdupq_n_s32(-1))));
																v362 = id96fdf93cee7f9ce(cx, fp.wrapping_add(9216), v356, a0, v67, v361, v300);
																v364 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v362.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																v365 = and_r(v356, v364);
																v366 = bic_r(v356, v364);
																v368 = bsl_r(v365, add_r(v361, splat(1u32 as u32)), v350);
																v369 = bsl_r(v366, v361, v351);
																(v349, v350, v351) = (v356, v368, v369);
																continue 'l55;
															} else {
																(v372, v373, v374) = (v306, v350, v108);
																break 'b63;
															}
														} else {
															(v372, v373, v374) = (v306, v350, v108);
															break 'b63;
														}
													}
													'l63: loop {
														'b71: {
															v375 = any(&v372);
															if v375 {
																v383 = clt_r(v373, v374);
																v384 = and_r(v372, v383);
																v385 = any(&v384);
																if v385 {
																	v389 = R(core::array::from_fn(|r| vshlq_u32(add_r(v373, v374).0[r], vdupq_n_s32(-1))));
																	v390 = id96fdf93cee7f9ce(cx, fp.wrapping_add(9216), v384, a0, v67, v389, v300);
																	v392 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v390.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v393 = and_r(v384, v392);
																	v394 = bic_r(v384, v392);
																	v396 = bsl_r(v393, add_r(v389, splat(1u32 as u32)), v373);
																	v397 = bsl_r(v394, v389, v374);
																	(v372, v373, v374) = (v384, v396, v397);
																	continue 'l63;
																} else {
																	break 'b71;
																}
															} else {
																break 'b71;
															}
														}
														v379 = bsl_r(v306, add_r(v291, sub_r(v373, v350)), v291);
														v380 = orr_r(v292, v306);
														(v344, v345) = (v380, v379);
														break 'b56;
													}
												}
											} else {
												(v344, v345) = (v292, v291);
												break 'b56;
											}
										}
										v346 = bic_r(v293, v344);
										v347 = any(&v346);
										if v347 {
											v400 = fla((fp as u64).wrapping_add(9216), 80);
											cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(768), &v346, 80);
											v402 = fla((fp as u64).wrapping_add(9280), 80);
											v403 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v404 = v403;
											v405 = bic_r(v346, v404);
											v406 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
											v408 = lda_u32(add64(v406, splat64(36u64 as u64)), v405);
											v409 = bsl_r(v405, v408, splat(0u32 as u32));
											(v412, v413, v414) = (v346, 0u32, splat(4294967295u32 as u32));
											'l64: loop {
												'b74: {
													v415 = any(&v412);
													if v415 {
														v419 = clt_r(splat(v413 as u32), v409);
														v422 = and_r(v419, ceq_r(v414, splat(4294967295u32 as u32)));
														v423 = and_r(v412, v422);
														v424 = any(&v423);
														if v424 {
															v427 = ia753f02077f7267c(cx, fp.wrapping_add(9216), v423, v67, v413);
															v429 = lda_u32(add64(v427, splat64(4u64 as u64)), v423);
															v430 = ceq_r(v429, splat(2u32 as u32));
															v431 = v430;
															v432 = and_r(v423, v431);
															v434 = lda_u32(add64(v427, splat64(0u64 as u64)), v432);
															v435 = lda_u32(v251, v432);
															v437 = and_r(v430, cge_r(v434, v435));
															(v440, v441, v442) = (v423, 0u32, v437);
															'l75: loop {
																'b84: {
																	v443 = any(&v440);
																	if v443 {
																		v452 = lda_u32(v251, v440);
																		v455 = and_r(clt_r(splat(v441 as u32), v452), v442);
																		v456 = and_r(v440, v455);
																		v457 = any(&v456);
																		if v457 {
																			v460 = add64(v427, splat64(8u64 as u64));
																			v464 = lda_u16(add64(v460, splat64(((2u32.wrapping_mul(v441) as u64)) as u64)), v456);
																			v465 = v464;
																			v467 = lda_u64(add64(a0, splat64(280u64 as u64)), v456);
																			v469 = (4u32.wrapping_mul(v441) as u64);
																			v474 = bsl_r(v456, ceq_r(v465, and_r((lo::<1, 2>(shr64(v467, (v469 as u32) % 64))), splat(15u32 as u32))), v442);
																			if v457 {
																				v477 = v441.wrapping_add(1u32);
																				(v440, v441, v442) = (v456, v477, v474);
																				continue 'l75;
																			} else {
																				v445 = v474;
																				break 'b84;
																			}
																		} else {
																			v445 = v442;
																			break 'b84;
																		}
																	} else {
																		v445 = v442;
																		break 'b84;
																	}
																}
																'b95: {
																	v447 = ceq_r(v445, R([vdupq_n_u32(0); 1]));
																	v448 = and_r(v423, v447);
																	v449 = bic_r(v423, v448);
																	v450 = any(&v449);
																	if v450 {
																		i4a8459761637c895(cx, fp.wrapping_add(9216), v449, a0, v427);
																		v481 = lda_u32(v274, v449);
																		v482 = lda_u32(v276, v449);
																		v484 = bsl_r(v449, sub_r(v481, v482), v414);
																		v487 = v484;
																		break 'b95;
																	} else {
																		v487 = v414;
																		break 'b95;
																	}
																}
																if v424 {
																	v489 = v413.wrapping_add(1u32);
																	(v412, v413, v414) = (v423, v489, v487);
																	continue 'l64;
																} else {
																	v417 = v487;
																	break 'b74;
																}
															}
														} else {
															v417 = v414;
															break 'b74;
														}
													} else {
														v417 = v414;
														break 'b74;
													}
												}
												if v347 {
													'b87: {
														v492 = ceq_r(v417, splat(4294967295u32 as u32));
														v493 = v492;
														v494 = and_r(v346, v493);
														v495 = lda_u32(v251, v494);
														v497 = and_r(v492, ceq_r(v495, splat(1u32 as u32)));
														v499 = and_r(v497, ne64(v105, splat64(0u64 as u64)));
														v502 = and_r(v499, cne_r(v106, splat(2u32 as u32)));
														v503 = and_r(v346, v502);
														v504 = any(&v503);
														if v504 {
															v508 = lda_u64(add64(a0, splat64(280u64 as u64)), v503);
															v512 = i6706a8d0c988bf7b(cx, fp.wrapping_add(9216), v503, v105, and_r((lo::<1, 2>(shr64(v508, (0u64 as u32) % 64))), splat(15u32 as u32)));
															v514 = v512;
															v516 = ne64(v514, splat64(0u64 as u64));
															v517 = and_r(v503, v516);
															v518 = any(&v517);
															if v518 {
																'b96: {
																	v531 = i6fe75966d662e33c(cx, fp.wrapping_add(9216), v517, a0, 0u32);
																	v532 = (l64(v514)[first(&v517) & 15] as u64);
																	v534 = eq64(v514, splat64(v532 as u64));
																	v535 = bic_r(v517, v534);
																	v536 = any(&v535);
																	if v536 {
																		v539 = (fp as u64).wrapping_add(7168);
																		v540 = (fp as u64).wrapping_add(10752);
																		i7dfbd5e59df94361(cx, fp.wrapping_add(9216), v517, v514, v531, v539.wrapping_sub(v540));
																		break 'b96;
																	} else {
																		v544 = (fp as u64).wrapping_add(7168);
																		v545 = (fp as u64).wrapping_add(10752);
																		ib68da47557e463c1(cx, fp.wrapping_add(9216), v517, v532, v531, v544.wrapping_sub(v545));
																		break 'b96;
																	}
																}
																v549 = fla((fp as u64).wrapping_add(7172), 8);
																v550 = ld_u32(((fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																v551 = fla((fp as u64).wrapping_add(7168), 8);
																v552 = ld_u32(((fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																v554 = bsl_r(v517, sub_r(v550, v552), v417);
																v521 = v554;
																break 'b87;
															} else {
																v521 = v417;
																break 'b87;
															}
														} else {
															v521 = v417;
															break 'b87;
														}
													}
													cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(768), &v346, 80);
													v523 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v524 = v523;
													v525 = bic_r(v346, v524);
													v526 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v528 = lda_u32(add64(v526, splat64(36u64 as u64)), v525);
													v529 = bsl_r(v525, v528, splat(0u32 as u32));
													(v556, v557, v558) = (v346, 0u32, v521);
													'l94: loop {
														'b103: {
															v559 = any(&v556);
															if v559 {
																v569 = clt_r(splat(v557 as u32), v529);
																v572 = and_r(v569, ceq_r(v558, splat(4294967295u32 as u32)));
																v573 = and_r(v556, v572);
																v574 = any(&v573);
																if v574 {
																	v577 = ia753f02077f7267c(cx, fp.wrapping_add(9216), v573, v67, v557);
																	v579 = lda_u32(add64(v577, splat64(4u64 as u64)), v573);
																	v580 = ceq_r(v579, splat(0u32 as u32));
																	v581 = v580;
																	v582 = and_r(v573, v581);
																	v584 = lda_u32(add64(v577, splat64(0u64 as u64)), v582);
																	v585 = lda_u32(v251, v582);
																	v587 = and_r(v580, ceq_r(v584, v585));
																	(v590, v591, v592) = (v573, 0u32, v587);
																	'l104: loop {
																		'b109: {
																			v593 = any(&v590);
																			if v593 {
																				v602 = lda_u32(v251, v590);
																				v605 = and_r(clt_r(splat(v591 as u32), v602), v592);
																				v606 = and_r(v590, v605);
																				v607 = any(&v606);
																				if v607 {
																					v610 = add64(v577, splat64(8u64 as u64));
																					v614 = lda_u16(add64(v610, splat64(((2u32.wrapping_mul(v591) as u64)) as u64)), v606);
																					v615 = v614;
																					v617 = lda_u64(add64(a0, splat64(280u64 as u64)), v606);
																					v619 = (4u32.wrapping_mul(v591) as u64);
																					v624 = bsl_r(v606, ceq_r(v615, and_r((lo::<1, 2>(shr64(v617, (v619 as u32) % 64))), splat(15u32 as u32))), v592);
																					if v607 {
																						v627 = v591.wrapping_add(1u32);
																						(v590, v591, v592) = (v606, v627, v624);
																						continue 'l104;
																					} else {
																						v595 = v624;
																						break 'b109;
																					}
																				} else {
																					v595 = v592;
																					break 'b109;
																				}
																			} else {
																				v595 = v592;
																				break 'b109;
																			}
																		}
																		'b115: {
																			v597 = ceq_r(v595, R([vdupq_n_u32(0); 1]));
																			v598 = and_r(v573, v597);
																			v599 = bic_r(v573, v598);
																			v600 = any(&v599);
																			if v600 {
																				(v634, v635, v636) = (v599, 0u32, splat64(2611923443488327891u64 as u64));
																				'l114: loop {
																					'b122: {
																						v637 = any(&v634);
																						if v637 {
																							v644 = lda_u32(v251, v634);
																							v646 = clt_r(splat(v635 as u32), v644);
																							v647 = and_r(v634, v646);
																							v648 = any(&v647);
																							if v648 {
																								v651 = i6fe75966d662e33c(cx, fp.wrapping_add(9216), v647, a0, v635);
																								v653 = i799332520f463e16(cx, fp.wrapping_add(9216), v647, v103, 0u32, v636, v651);
																								v654 = bsl_w(v647, v653, v636);
																								if v648 {
																									v657 = v635.wrapping_add(1u32);
																									(v634, v635, v636) = (v647, v657, v654);
																									continue 'l114;
																								} else {
																									v639 = v654;
																									break 'b122;
																								}
																							} else {
																								v639 = v636;
																								break 'b122;
																							}
																						} else {
																							v639 = v636;
																							break 'b122;
																						}
																					}
																					v640 = i7b2a346331084323(cx, fp.wrapping_add(9216), v599, v103, 0u32, v557, v639);
																					v642 = bsl_r(v599, (lo::<1, 2>(v640)), v558);
																					v632 = v642;
																					break 'b115;
																				}
																			} else {
																				v632 = v558;
																				break 'b115;
																			}
																		}
																		if v574 {
																			v660 = v557.wrapping_add(1u32);
																			(v556, v557, v558) = (v573, v660, v632);
																			continue 'l94;
																		} else {
																			v561 = v632;
																			break 'b103;
																		}
																	}
																} else {
																	v561 = v558;
																	break 'b103;
																}
															} else {
																v561 = v558;
																break 'b103;
															}
														}
														v563 = ceq_r(v561, splat(4294967295u32 as u32));
														v564 = bic_r(v346, v563);
														v567 = bsl_r(v346, add_r(v345, bsl_r(v564, v561, v112)), v345);
														(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v567);
														continue 'l1;
													}
												} else {
													(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v345);
													continue 'l1;
												}
											}
										} else {
											(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v345);
											continue 'l1;
										}
									}
								} else {
									(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v291);
									continue 'l1;
								}
							} else {
								(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v280);
								continue 'l1;
							}
						} else {
							(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
							continue 'l1;
						}
					} else {
						(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
						continue 'l1;
					}
				} else {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v58);
					continue 'l1;
				}
			} else {
				return v58;
			}
		} else {
			return v58;
		}
	}
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f02470627baebf6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(55808);
	ic086693179f2f1dc(cx, fp.wrapping_add(38912), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(38912), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(38912), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(58880);
				i5ee2fbd7ef71db6b(cx, fp.wrapping_add(38912), v98, v48, v63, v66, false, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(41984);
				i115dc7103b45ad1a(cx, fp.wrapping_add(38912), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v98, v48, v115);
				v117 = fla((fp as u64).wrapping_add(33792), 64);
				i1e9f502605d0bbcc(cx, fp.wrapping_add(38912), v98, v101, v117, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f0c87884f887b77(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i315b0e7f3c779852(cx, fp.wrapping_add(1536), v1, a0, v19, splat(a3 as u32));
	v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f5386d9ae62238e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = ib9aa7da900cbe92e(cx, fp.wrapping_add(4608), v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f9cfb9347a7293a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ia8a277e5af445cc7(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fe80873dfae2586(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10144ea0a03c65d4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ide5079f8836f3571(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i104e79814aa44377(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i4d5034dab9246b1a(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i46e847efe76c9464(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(58880);
		id775736b67063a49(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v52 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v42 > 1u32)) {
					v56 = v42;
					break 'b6;
				} else {
					v56 = 1u32;
					break 'b6;
				}
			}
			v57 = v40.wrapping_mul(v56);
			v52 = v57;
			break 'b3;
		}
	}
	return v52;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1054f4bc82c6f17c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: R<2>;
	'b3: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<1, 2>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 1])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = ic442723cd75c1d41(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1073bd42c1ba2fa6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v208: R<1>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v274: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: bool;
	let mut v302: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: u64;
	let mut v198: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v306: u32;
	let mut v317: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v335: u64;
	let mut v337: u64;
	let mut v338: u64;
	let mut v339: u64;
	let mut v341: u64;
	let mut v343: u64;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v361: i64;
	let mut v363: i64;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v229: u32;
	let mut v371: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v710: R<1>;
	let mut v711: u32;
	let mut v712: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v310: u32;
	let mut v374: R<2>;
	let mut v378: bool;
	let mut v427: bool;
	let mut v700: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v716: u64;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u32;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u64;
	let mut v726: u64;
	let mut v728: u64;
	let mut v729: u64;
	let mut v730: u64;
	let mut v732: u64;
	let mut v733: u64;
	let mut v734: u64;
	let mut v736: u64;
	let mut v738: u64;
	let mut v740: bool;
	let mut v221: u32;
	let mut v311: bool;
	let mut v381: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u32;
	let mut v403: u32;
	let mut v404: u64;
	let mut v405: u64;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v413: u64;
	let mut v416: u64;
	let mut v418: u32;
	let mut v671: u32;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v747: R<1>;
	let mut v751: R<1>;
	let mut v749: bool;
	let mut v314: R<1>;
	let mut v437: u64;
	let mut v430: u64;
	let mut v431: u64;
	let mut v432: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v755: u32;
	let mut v757: u32;
	let mut v765: u64;
	let mut v767: bool;
	let mut v438: u64;
	let mut v439: bool;
	let mut v688: u32;
	let mut v689: u32;
	let mut v690: R<1>;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v801: u32;
	let mut v771: R<1>;
	let mut v441: bool;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v774: u32;
	let mut v776: u32;
	let mut v778: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v792: u64;
	let mut v794: bool;
	let mut v798: R<1>;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v560: u32;
	let mut v561: u32;
	let mut v571: u32;
	let mut v572: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v585: u64;
	let mut v588: R<2>;
	let mut v589: R<1>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: u32;
	let mut v603: u64;
	let mut v605: u64;
	let mut v608: u64;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v617: u32;
	let mut v618: u32;
	let mut v625: u32;
	let mut v630: u64;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v638: bool;
	let mut v639: u64;
	let mut v640: u64;
	let mut v482: u64;
	let mut v484: u32;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v646: u32;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v652: u32;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v516: u64;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v492: u32;
	let mut v493: u64;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v551: u32;
	let mut v495: u32;
	let mut v496: u32;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u64;
	let mut v509: u64;
	let mut v513: u32;
	let mut v538: u64;
	let mut v531: u64;
	let mut v532: u64;
	let mut v533: u64;
	let mut v534: u64;
	let mut v536: u64;
	let mut v540: u64;
	let mut v542: u32;
	let mut v545: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						v88 = (fp as u64).wrapping_add(62976);
						i7c2408515208cdaf(cx, fp.wrapping_add(57856), v9, v51, v76, v86, v87.wrapping_sub(v88));
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i50c7118f74e97f24(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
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
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								v190 = (fp as u64).wrapping_add(76800);
								i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v9, v52, v188, v189.wrapping_sub(v190));
								v193 = (fp as u64).wrapping_add(60416);
								v194 = (fp as u64).wrapping_add(88576);
								i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32, v193.wrapping_sub(v194));
								v197 = (fp as u64).wrapping_add(58368);
								v198 = (fp as u64).wrapping_add(86016);
								ie3360da72d2632be(cx, fp.wrapping_add(73216), v9, v193, v197.wrapping_sub(v198));
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v197 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = id049df2b9b3d5ae7(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
							continue 'l17;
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
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v261 as u64) as *mut u8, 104); }
								v263 = (fp as u64).wrapping_add(57896);
								v264 = (((base_on(&v237, (v263 as u64)) as u64)) as *const u32).read_unaligned();
								v265 = (fp as u64).wrapping_add(57952);
								v266 = (((base_on(&v237, (v265 as u64)) as u64)) as *const u32).read_unaligned();
								v272 = v264.wrapping_add(v238.wrapping_mul(v266).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v273 = (fp as u64).wrapping_add(17920);
								v274 = (fp as u64).wrapping_add(61440);
								i2e23dc272f2ca478(cx, fp.wrapping_add(57856), v237, v52, v272, v273.wrapping_sub(v274));
								v277 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v261 as u64) as *mut u8, 104); }
								v279 = (((base_on(&v237, (v263 as u64)) as u64)) as *const u32).read_unaligned();
								v280 = (((base_on(&v237, (v265 as u64)) as u64)) as *const u32).read_unaligned();
								v290 = (((base_on(&v237, (v52.wrapping_add(((v279.wrapping_add(v277.wrapping_mul(v280).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (fp as u64).wrapping_add(13824);
								v292 = (fp as u64).wrapping_add(81408);
								ic643fc7e183afb08(cx, fp.wrapping_add(57856), v237, v273, v290, v291.wrapping_sub(v292));
								v296 = (((base_on(&v237, (v291.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v297 = bsl_r(v237, splat(v296 as u32), v239);
								v298 = v244.wrapping_add(8u32);
								v299 = v296;
								v300 = (v299 == 5u32);
								if v300 {
									v306 = 2u32;
									break 'b46;
								} else {
									v306 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v300 {
									v310 = v260;
									break 'b67;
								} else {
									v310 = 0u32;
									break 'b67;
								}
							}
							v311 = id049df2b9b3d5ae7(cx, fp.wrapping_add(57856), v237, a1, v51, v298, v291, v306, v238, v310, 0u32, a2);
							if ((!v311)) {
								v314 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v314, v297, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v297, v241, v242);
								break 'b49;
							}
						} else {
							v302 = any(&v237);
							if v302 {
								'b59: {
									v317 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
									v319 = (fp as u64).wrapping_add(57896);
									v320 = (((v319 as u64)) as *const u32).read_unaligned();
									v321 = (fp as u64).wrapping_add(57952);
									v322 = (((v321 as u64)) as *const u32).read_unaligned();
									v328 = v320.wrapping_add(v238.wrapping_mul(v322).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v329 = (fp as u64).wrapping_add(68352);
									v330 = (fp as u64).wrapping_add(76800);
									v331 = v329.wrapping_sub(v330);
									i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v237, v52, v328, v331);
									v333 = (fp as u64).wrapping_add(60416);
									v334 = (fp as u64).wrapping_add(88576);
									v335 = v333.wrapping_sub(v334);
									i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v237, v329, 4294967295u32, v335);
									v337 = (fp as u64).wrapping_add(58368);
									v338 = (fp as u64).wrapping_add(86016);
									v339 = v337.wrapping_sub(v338);
									ie3360da72d2632be(cx, fp.wrapping_add(73216), v237, v333, v339);
									v341 = (fp as u64).wrapping_add(13568);
									core::ptr::copy((v337 as u64) as *const u8, (v341 as u64) as *mut u8, 64);
									v343 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v337 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
									v345 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v341 as u64) as *const u8, (v345 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
									v348 = (((v319 as u64)) as *const u32).read_unaligned();
									v349 = (((v321 as u64)) as *const u32).read_unaligned();
									v355 = v348.wrapping_add(v238.wrapping_mul(v349).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v356 = (fp as u64).wrapping_add(25600);
									v357 = (fp as u64).wrapping_add(61440);
									i2e23dc272f2ca478(cx, fp.wrapping_add(57856), v237, v52, v355, v356.wrapping_sub(v357));
									v361 = (((v356.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v363 = (((v356.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v364 = bsl_w(v237, splat64(v361 as u64), v241);
									v365 = bsl_w(v237, splat64(v363 as u64), v242);
									v366 = i73fba38d70caf1b9(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v371 = (words1(ge64s(v365, v364))[first(&v237) & 15] != 0);
										if v371 {
											v374 = v365;
											v378 = (words1(ge64(sub64(v374, v364), splat64(262144u64 as u64)))[first(&v237) & 15] != 0);
											if v378 {
												'b91: {
													v381 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v381 as u64) as *mut u8, 0, 12);
													(((v381 as u64)) as *mut u32).write_unaligned(1u32);
													v384 = (fp as u64).wrapping_add(29188);
													(((v384 as u64)) as *mut u32).write_unaligned(3u32);
													v386 = (fp as u64).wrapping_add(29192);
													(((v386 as u64)) as *mut u32).write_unaligned(4u32);
													v388 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v388 as u64) as *mut u8, 0, 12);
													(((v388 as u64)) as *mut u32).write_unaligned(3u32);
													v391 = (fp as u64).wrapping_add(29700);
													(((v391 as u64)) as *mut u32).write_unaligned(4u32);
													v393 = (fp as u64).wrapping_add(29704);
													(((v393 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
													v396 = (((v319 as u64)) as *const u32).read_unaligned();
													v397 = (((v321 as u64)) as *const u32).read_unaligned();
													v403 = v396.wrapping_add(v238.wrapping_mul(v397).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v404 = (fp as u64).wrapping_add(40448);
													v405 = (fp as u64).wrapping_add(80896);
													i284b8480607bcdf6(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v403, v404.wrapping_sub(v405));
													v408 = (fp as u64).wrapping_add(32512);
													v409 = (fp as u64).wrapping_add(73216);
													i1dba9e702cca2dad(cx, fp.wrapping_add(57856), v237, v404, 4294967295u32, v408.wrapping_sub(v409));
													v412 = (fp as u64).wrapping_add(30464);
													v413 = (fp as u64).wrapping_add(70656);
													ie3360da72d2632be(cx, fp.wrapping_add(57856), v237, v408, v412.wrapping_sub(v413));
													v416 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v412 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
													v418 = (((v416 as u64)) as *const u32).read_unaligned();
													if ((v418 == 0u32)) {
														v437 = 0u64;
														break 'b91;
													} else {
														v430 = (fp as u64).wrapping_add(57904);
														v431 = (((v430 as u64)) as *const u64).read_unaligned();
														v432 = (fp as u64).wrapping_add(57912);
														v433 = (((v432 as u64)) as *const u64).read_unaligned();
														v435 = 8u64.wrapping_mul(v431.wrapping_add(v433));
														v437 = v435;
														break 'b91;
													}
												}
												'b105: {
													v438 = v437.wrapping_add(128u64);
													v439 = (v366 != 0u32);
													if v439 {
														v441 = i7d9358481bd621fe(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v442 = bsl_r(v237, splat(if v441 { u32::MAX } else { 0 }), splat(if v439 { u32::MAX } else { 0 }));
														v445 = v442;
														break 'b105;
													} else {
														v445 = splat(if v439 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v302 {
														(v447, v448, v449, v450) = (v237, 0u32, splat64(v438 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v451 = (v448 > 0u32);
																if v451 {
																	v460 = bsl_r(v447, splat(if ((v366 == 0u32)) { u32::MAX } else { 0 }), splat(if v451 { u32::MAX } else { 0 }));
																	v463 = v460;
																	break 'b118;
																} else {
																	v463 = splat(if v451 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v464 = v463;
																v465 = bic_r(v447, v464);
																v466 = (v448 == 1u32);
																if v466 {
																	v469 = bsl_r(v465, splat(if ((v366 != 2u32)) { u32::MAX } else { 0 }), splat(if v466 { u32::MAX } else { 0 }));
																	v472 = v469;
																	break 'b125;
																} else {
																	v472 = splat(if v466 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v475 = orr_r(v463, and_r(v472, v445));
																v476 = and_r(v447, v475);
																v477 = bic_r(v447, v476);
																v478 = bic_r(v477, v240);
																v479 = any(&v478);
																if v479 {
																	'b136: {
																		v482 = ((v448 as u64)).wrapping_mul(4u64);
																		v484 = (((v381.wrapping_add(v482) as u64)) as *const u32).read_unaligned();
																		if v479 {
																			v523 = v388.wrapping_add(v482);
																			v524 = (((v523 as u64)) as *const u32).read_unaligned();
																			if ((v484 < v524)) {
																				(v492, v493) = (v484, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
																						v495 = (((v319 as u64)) as *const u32).read_unaligned();
																						v496 = (((v321 as u64)) as *const u32).read_unaligned();
																						v502 = v495.wrapping_add(v238.wrapping_mul(v496).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v492).wrapping_mul(128u32));
																						v503 = (fp as u64).wrapping_add(54272);
																						i284b8480607bcdf6(cx, fp.wrapping_add(57856), v478, a0, v238, v492, v64, v502, v503.wrapping_sub(v405));
																						v506 = (fp as u64).wrapping_add(46336);
																						i1dba9e702cca2dad(cx, fp.wrapping_add(57856), v478, v503, 4294967295u32, v506.wrapping_sub(v409));
																						v509 = (fp as u64).wrapping_add(44288);
																						ie3360da72d2632be(cx, fp.wrapping_add(57856), v478, v506, v509.wrapping_sub(v413));
																						core::ptr::copy((v509 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
																						v513 = (((v416 as u64)) as *const u32).read_unaligned();
																						if ((v513 == 0u32)) {
																							v538 = 0u64;
																							break 'b146;
																						} else {
																							v531 = (fp as u64).wrapping_add(57904);
																							v532 = (((v531 as u64)) as *const u64).read_unaligned();
																							v533 = (fp as u64).wrapping_add(57912);
																							v534 = (((v533 as u64)) as *const u64).read_unaligned();
																							v536 = 8u64.wrapping_mul(v532.wrapping_add(v534));
																							v538 = v536;
																							break 'b146;
																						}
																					}
																					v540 = v493.wrapping_add(v538.wrapping_add(128u64));
																					if v479 {
																						v542 = v492.wrapping_add(1u32);
																						if v479 {
																							v545 = (((v523 as u64)) as *const u32).read_unaligned();
																							if ((v542 < v545)) {
																								(v492, v493) = (v542, v540);
																								continue 'l139;
																							} else {
																								v516 = v540;
																								break 'b136;
																							}
																						} else {
																							v516 = v540;
																							break 'b136;
																						}
																					} else {
																						v516 = v540;
																						break 'b136;
																					}
																				}
																			} else {
																				v516 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v516 = 0u64;
																			break 'b136;
																		}
																	}
																	v518 = lt64(splat64(v516 as u64), v449);
																	v519 = and_r(v478, v518);
																	v520 = bsl_w(v519, splat64(v516 as u64), v449);
																	v521 = bsl_r(v519, splat(v448 as u32), v450);
																	(v487, v488) = (v520, v521);
																	break 'b133;
																} else {
																	(v487, v488) = (v449, v450);
																	break 'b133;
																}
															}
															v489 = bic_r(v447, v240);
															v490 = any(&v489);
															if v490 {
																v551 = v448.wrapping_add(1u32);
																if v490 {
																	if ((v551 < 3u32)) {
																		(v447, v448, v449, v450) = (v489, v551, v487, v488);
																		continue 'l112;
																	} else {
																		v453 = v488;
																		break 'b113;
																	}
																} else {
																	v453 = v488;
																	break 'b113;
																}
															} else {
																v453 = v488;
																break 'b113;
															}
														}
													} else {
														v453 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v454 = bic_r(v237, v240);
												v455 = any(&v454);
												if v455 {
													core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
													v560 = (((v319 as u64)) as *const u32).read_unaligned();
													v561 = (((v321 as u64)) as *const u32).read_unaligned();
													v571 = (((v52.wrapping_add(((v560.wrapping_add(v238.wrapping_mul(v561).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v572 = (v571 != 0u32);
													v573 = clt_r(v453, splat(3u32 as u32));
													v574 = ceq_r(v453, splat(1u32 as u32));
													v580 = and_r(v573, ceq_r(and_r(and_r(v574, splat(if ((v366 != 2u32)) { u32::MAX } else { 0 })), splat(if v572 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v581 = and_r(v454, v580);
													v582 = any(&v581);
													if v582 {
														'b126: {
															v585 = (fp as u64).wrapping_add(43776);
															v588 = add64(splat64(v381 as u64), mul64(cat_w(v453, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v589 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v581.0[r])));
															core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
															v591 = (((v319 as u64)) as *const u32).read_unaligned();
															v592 = (((v321 as u64)) as *const u32).read_unaligned();
															v599 = (words1(add_r(splat(v591 as u32), mul_r(add_r(splat(v238.wrapping_mul(v592).wrapping_add(0u32).wrapping_mul(6u32) as u32), v589), splat(128u32 as u32))))[first(&v581) & 15] as u32);
															i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v581, v52, v599, v331);
															i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v581, v329, 4294967295u32, v335);
															ie3360da72d2632be(cx, fp.wrapping_add(73216), v581, v333, v339);
															v603 = (fp as u64).wrapping_add(71168);
															core::ptr::copy((v337 as u64) as *const u8, (v603 as u64) as *mut u8, 64);
															v605 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v337 as u64) as *const u8, (v605 as u64) as *mut u8, 64);
															core::ptr::copy((v337 as u64) as *const u8, (v585 as u64) as *mut u8, 64);
															v608 = (fp as u64).wrapping_add(47872);
															v609 = v574;
															v610 = bic_r(v581, v609);
															v611 = any(&v610);
															if v611 {
																v614 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v610.0[r])));
																v615 = add_r(v614, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
																v617 = (((v319 as u64)) as *const u32).read_unaligned();
																v618 = (((v321 as u64)) as *const u32).read_unaligned();
																v625 = (words1(add_r(splat(v617 as u32), mul_r(add_r(splat(v238.wrapping_mul(v618).wrapping_add(0u32).wrapping_mul(6u32) as u32), v615), splat(128u32 as u32))))[first(&v610) & 15] as u32);
																i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v610, v52, v625, v331);
																i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v610, v329, 4294967295u32, v335);
																ie3360da72d2632be(cx, fp.wrapping_add(73216), v610, v333, v339);
																core::ptr::copy((v337 as u64) as *const u8, (v603 as u64) as *mut u8, 64);
																v630 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v337 as u64) as *const u8, (v630 as u64) as *mut u8, 64);
																v632 = bsl_w(v610, splat64(v630 as u64), splat64(v585 as u64));
																v635 = v632;
																break 'b126;
															} else {
																v635 = splat64(v585 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v635); core::ptr::copy(f[first(&v581) & 15] as *const u8, (v608 as u64) as *mut u8, 64); }
														v638 = (words1(cne_r(v453, splat(1u32 as u32)))[first(&v581) & 15] != 0);
														v639 = i17f1c98d11d75639(cx, fp.wrapping_add(57856), v581, v585, v608, v638);
														v640 = i17f1c98d11d75639(cx, fp.wrapping_add(57856), v581, v341, v341, false);
														if ((v639 < v640)) {
															core::ptr::copy((v585 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
															core::ptr::copy((v608 as u64) as *const u8, (v345 as u64) as *mut u8, 64);
															v646 = (words1(bsl_r(v610, splat(18u32 as u32), splat(0u32 as u32)))[first(&v581) & 15] as u32);
															v647 = bsl_r(v581, splat(v646 as u32), splat(0u32 as u32));
															v649 = ceq_r(v453, splat(0u32 as u32));
															v650 = bic_r(v581, v649);
															v652 = (words1(bsl_r(v650, splat(1u32 as u32), splat(0u32 as u32)))[first(&v581) & 15] as u32);
															v653 = bsl_r(v581, splat(v652 as u32), splat(0u32 as u32));
															v654 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v581.0[r])));
															v655 = bsl_r(v581, v654, splat(0u32 as u32));
															v656 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v610.0[r])));
															v659 = (words1(bsl_r(v610, add_r(v656, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v581) & 15] as u32);
															v660 = bsl_r(v581, splat(v659 as u32), splat(0u32 as u32));
															(v422, v423, v424, v425, v426) = (v454, v647, v653, v655, v660);
															break 'b59;
														} else {
															(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v427 = any(&v422);
								if v427 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v423)[last(&v422)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v424)[last(&v422)] as u32));
									v671 = v244.wrapping_add(8u32);
									v672 = (words1(v425)[first(&v422) & 15] as u32);
									v673 = i10a11a6e90024c08(cx, fp.wrapping_add(57856), v422, a1, v51, v671, v343, 0u32, v238, v672, 0u32, a2);
									v675 = ceq_r(v673, R([vdupq_n_u32(0); 1]));
									v676 = and_r(v422, v675);
									v677 = orr_r(v240, v676);
									v678 = bic_r(v422, v677);
									v679 = any(&v678);
									if v679 {
										'b100: {
											v682 = cne_r(v423, splat(0u32 as u32));
											v683 = v682;
											v684 = and_r(v678, v683);
											v685 = any(&v684);
											if v685 {
												v688 = v244.wrapping_add(72u32);
												v689 = (words1(v426)[first(&v684) & 15] as u32);
												v690 = i10a11a6e90024c08(cx, fp.wrapping_add(57856), v684, a1, v51, v688, v345, 0u32, v238, v689, 0u32, a2);
												v692 = bsl_r(v684, ceq_r(v690, R([vdupq_n_u32(0); 1])), v682);
												v695 = v692;
												break 'b100;
											} else {
												v695 = v682;
												break 'b100;
											}
										}
										v696 = v695;
										v697 = and_r(v678, v696);
										v698 = orr_r(v677, v697);
										(v253, v254, v255, v256) = (v698, v239, v364, v365);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v677, v239, v364, v365);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v364, v365);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v700 = v238.wrapping_add(1u32);
						if v258 {
							if ((v700 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v700, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v710, v711, v712) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v714 = v151.wrapping_add(v711.wrapping_mul(200u32));
							v715 = v714.wrapping_add(8u32);
							v716 = (fp as u64).wrapping_add(57856);
							if any(&v710) { core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104); }
							v718 = (fp as u64).wrapping_add(57904);
							v719 = (((base_on(&v710, (v718 as u64)) as u64)) as *const u32).read_unaligned();
							v720 = 2u32.wrapping_mul(v711);
							v723 = v719.wrapping_add(v720.wrapping_add(0u32).wrapping_mul(128u32));
							v724 = (fp as u64).wrapping_add(68352);
							v725 = (fp as u64).wrapping_add(76800);
							v726 = v724.wrapping_sub(v725);
							i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v710, v52, v723, v726);
							v728 = (fp as u64).wrapping_add(60416);
							v729 = (fp as u64).wrapping_add(88576);
							v730 = v728.wrapping_sub(v729);
							i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
							v732 = (fp as u64).wrapping_add(58368);
							v733 = (fp as u64).wrapping_add(86016);
							v734 = v732.wrapping_sub(v733);
							ie3360da72d2632be(cx, fp.wrapping_add(73216), v710, v728, v734);
							v736 = (fp as u64).wrapping_add(71168);
							if any(&v710) { core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64); }
							v738 = (fp as u64).wrapping_add(13568);
							if any(&v710) { core::ptr::copy((v732 as u64) as *const u8, (v738 as u64) as *mut u8, 64); }
							v740 = id049df2b9b3d5ae7(cx, fp.wrapping_add(57856), v710, a1, v51, v715, v738, 1u32, v711, 0u32, 0u32, a2);
							if ((!v740)) {
								v747 = orr_r(v712, v710);
								v751 = v747;
								break 'b86;
							} else {
								v749 = any(&v710);
								if v749 {
									v755 = v714.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104);
									v757 = (((v718 as u64)) as *const u32).read_unaligned();
									i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v710, v52, v757.wrapping_add(v720.wrapping_add(1u32).wrapping_mul(128u32)), v726);
									i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
									ie3360da72d2632be(cx, fp.wrapping_add(73216), v710, v728, v734);
									core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64);
									v765 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v732 as u64) as *const u8, (v765 as u64) as *mut u8, 64);
									v767 = id049df2b9b3d5ae7(cx, fp.wrapping_add(57856), v710, a1, v51, v755, v765, 1u32, v711, 1u32, 0u32, a2);
									if ((!v767)) {
										v771 = orr_r(v712, v710);
										v751 = v771;
										break 'b86;
									} else {
										if v749 {
											v774 = v714.wrapping_add(136u32);
											v776 = v60.wrapping_add(v66).wrapping_add(v711);
											core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104);
											v778 = (fp as u64).wrapping_add(57896);
											v779 = (((v778 as u64)) as *const u32).read_unaligned();
											v780 = (fp as u64).wrapping_add(57952);
											v781 = (((v780 as u64)) as *const u32).read_unaligned();
											i2e23dc272f2ca478(cx, fp.wrapping_add(73216), v710, v52, v779.wrapping_add(v776.wrapping_mul(v781).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)), v726);
											i1dba9e702cca2dad(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
											ie3360da72d2632be(cx, fp.wrapping_add(73216), v710, v728, v734);
											core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64);
											v792 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v732 as u64) as *const u8, (v792 as u64) as *mut u8, 64);
											v794 = id049df2b9b3d5ae7(cx, fp.wrapping_add(57856), v710, a1, v51, v774, v792, 0u32, v776, 0u32, 0u32, a2);
											if ((!v794)) {
												v798 = orr_r(v712, v710);
												v751 = v798;
												break 'b86;
											} else {
												v751 = v712;
												break 'b86;
											}
										} else {
											v751 = v712;
											break 'b86;
										}
									}
								} else {
									v751 = v712;
									break 'b86;
								}
							}
						}
						v752 = bic_r(v710, v751);
						v753 = any(&v752);
						if v753 {
							v801 = v711.wrapping_add(1u32);
							if v753 {
								if ((v801 < v56)) {
									(v710, v711, v712) = (v752, v801, v751);
									continue 'l62;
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
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a11a6e90024c08(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		iba34ea9ec9230b7f(cx, fp.wrapping_add(8704), v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		iba34ea9ec9230b7f(cx, fp.wrapping_add(8704), v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = ib9aa7da900cbe92e(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				iba34ea9ec9230b7f(cx, fp.wrapping_add(8704), v103, a0, v88, v99, v95, 8u32);
				icfdefa792d1cb241(cx, fp.wrapping_add(8704), v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						iba34ea9ec9230b7f(cx, fp.wrapping_add(8704), v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						icfdefa792d1cb241(cx, fp.wrapping_add(8704), v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a8f2cceb55d52d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u64) {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v22: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v20: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v48: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v13, v14) = (0u32, 0u64);
			'l3: loop {
				v15 = (v13 as u64);
				v19 = (v14 | v15.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32));
				v20 = any(&v1);
				if v20 {
					v48 = v13.wrapping_add(1u32);
					if v20 {
						if ((v48 < a4)) {
							(v13, v14) = (v48, v19);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = 0u64;
			break 'b4;
		}
	}
	v23 = (fp as u64).wrapping_add(37632);
	v24 = (fp as u64).wrapping_add(91136);
	i3ca1345d6d0bad49(cx, fp.wrapping_add(73216), v1, a0, a1, v23.wrapping_sub(v24));
	v27 = fla((fp as u64).wrapping_add(37936), 368);
	stj_u32(v1, splat(a4 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(37808), 368);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(37808)).wrapping_add(j as u64 * 368)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(37928), 368);
	stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(37928)).wrapping_add(j as u64 * 368)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(37912), 368);
	stj_u64(v1, splat64(v22 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(37920), 368);
	stj_u64(v1, splat64(v22 as u64), |j| (((fp as u64).wrapping_add(37920)).wrapping_add(j as u64 * 368)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(37632), 368);
	v38 = fla((fp as u64).wrapping_add(61440), 4);
	v40 = fla((fp as u64).wrapping_add(6912), 4);
	v42 = fla((fp as u64).wrapping_add(18944), 368);
	cpyb((fp as u64).wrapping_add(18944).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(37632), &v1, 368);
	return ;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ca7a6255eaadfb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	id0585832ee4a2049(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10f59703cba978ae(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ie0c400e70837d0e1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

