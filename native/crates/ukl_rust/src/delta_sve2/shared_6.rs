//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `pl_fold`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0d80b734aba8e7a4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: R<2>) {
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
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v135: R<4>;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v318: bool;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v204: R<2>;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v191: R<4>;
	let mut v333: u32;
	let mut v334: R<2>;
	let mut v339: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v207: bool;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v347: u32;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v209: R<2>;
	let mut v313: u32;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: u64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v376: R<2>;
	let mut v237: R<4>;
	let mut v241: R<4>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<4>;
	let mut v286: u32;
	let mut v379: R<4>;
	let mut v602: u64;
	let mut v380: R<4>;
	let mut v603: u64;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v377: bool;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v298: R<4>;
	let mut v398: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v460: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: u64;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v299: R<4>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v403: bool;
	let mut v462: R<2>;
	let mut v465: R<4>;
	let mut v466: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v490: R<4>;
	let mut v491: R<2>;
	let mut v267: R<4>;
	let mut v271: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v405: R<2>;
	let mut v492: bool;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v278: u32;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v514: R<2>;
	let mut v515: u32;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v530: R<4>;
	let mut v531: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v437: R<2>;
	let mut v438: u32;
	let mut v439: R<4>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v535: R<4>;
	let mut v537: R<4>;
	let mut v540: R<4>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v580: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v565: u32;
	let mut v591: R<4>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v449: R<2>;
	let mut v597: R<2>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		'b5: {
			v92 = fla((fp as u64).wrapping_add(9472), 64);
			v93 = fla((fp as u64).wrapping_add(11520), 64);
			v94 = (l64(a0)[first(&v89) & 7] as u64);
			v96 = eq64(a0, splat64(v94 as u64));
			v97 = bic_r(v89, v96);
			v98 = any(&v97);
			if v98 {
				i86d0f2edb94f6239(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55);
				v102 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			} else {
				idd2908ddd3fb4c5b(cx, fp.wrapping_add(17920), v89, v94, a1, a2, a3, a4, v55);
				v106 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(11520), &v89, 64);
		v111 = ld_u64(((fp as u64).wrapping_add(11520).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(11520).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v116 = add_r(v48, splat(424u32 as u32));
		v117 = add_r(v116, splat(0u32 as u32));
		v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v117), 1);
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v123 = add_r(v116, splat(4u32 as u32));
		v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v123), 1);
		v127 = add_r(v55, splat(48u32 as u32));
		(v129, v130, v131, v132) = (v89, 0u32, splat64(0u64 as u64), v127);
		'l6: loop {
			'b11: {
				v133 = any(&v129);
				if v133 {
					v137 = clt_r(splat(v130 as u32), v75);
					v138 = (v130 < 64u32);
					v140 = and_r(v137, splat(if v138 { u32::MAX } else { 0 }));
					v141 = and_r(v129, v140);
					v142 = any(&v141);
					if v142 {
						'b15: {
							if v138 {
								v147 = 4u32.wrapping_mul(v130);
								v148 = add_r(v116, splat(v147 as u32));
								v151 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v148), 1);
								v152 = cat_w(v151, R([vdupq_n_u32(0); 2]));
								v155 = v152;
								break 'b15;
							} else {
								v155 = splat64(0u64 as u64);
								break 'b15;
							}
						}
						'b24: {
							v156 = add_r(v48, splat(680u32 as u32));
							v157 = 4u32.wrapping_mul(v130);
							v158 = add_r(v156, splat(v157 as u32));
							v161 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v158), 1);
							v162 = cat_w(v161, R([vdupq_n_u32(0); 2]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v168 = add64(v155, v162);
								v170 = v131;
								v171 = add64(v170, v168);
								v173 = lt64(v171, v170);
								v174 = bic_r(v165, v173);
								v176 = bsl_w(v165, bsl_w(v174, v171, splat64(18446744073709551615u64 as u64)), v131);
								v177 = add_r(v132, splat(16u32 as u32));
								v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v177), 1);
								v182 = sx64(v180);
								v183 = add_r(v132, splat(20u32 as u32));
								v186 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v183), 1);
								v188 = sx64(v186);
								(v204, v205, v206) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v207 = any(&v204);
										if v207 {
											v216 = clt_r(splat(v205 as u32), v115);
											v219 = and_r(v216, ceq_r(v206, splat(4294967295u32 as u32)));
											v220 = and_r(v204, v219);
											v221 = any(&v220);
											if v221 {
												'b46: {
													v224 = i917e8d5f45f0cdd3(cx, fp.wrapping_add(17920), v220, a0, v111, v113, splat(v205 as u32));
													v225 = add64(a0, splat64(180u64 as u64));
													v226 = lda_u32(v225, v220);
													v227 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(35328), v220, a0, v226, v224);
													v228 = fla((fp as u64).wrapping_add(32000), 80);
													v229 = (l64(a0)[first(&v220) & 7] as u64);
													v231 = eq64(a0, splat64(v229 as u64));
													v232 = bic_r(v220, v231);
													v233 = any(&v232);
													if v233 {
														id066f32d934c4585(cx, fp.wrapping_add(35328), v220, a0, v227);
														v237 = fla((fp as u64).wrapping_add(44032), 80);
														cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v220, 80);
														break 'b46;
													} else {
														i58705c9b4b9f16b9(cx, fp.wrapping_add(35328), v220, v229, v227);
														v241 = fla((fp as u64).wrapping_add(44032), 80);
														cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v220, 80);
														break 'b46;
													}
												}
												'b61: {
													v244 = i0317259ba8ad839f(cx, fp.wrapping_add(35328), v220, v228, v224, splat(2u32 as u32));
													v245 = eq64(v244, v182);
													v246 = v245;
													v247 = and_r(v220, v246);
													v248 = any(&v247);
													if v248 {
														'b67: {
															v250 = lda_u32(v225, v247);
															v251 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(35328), v247, a0, v250, v224);
															v252 = (l64(a0)[first(&v247) & 7] as u64);
															v254 = eq64(a0, splat64(v252 as u64));
															v255 = bic_r(v247, v254);
															v256 = any(&v255);
															if v256 {
																id066f32d934c4585(cx, fp.wrapping_add(35328), v247, a0, v251);
																v267 = fla((fp as u64).wrapping_add(44032), 80);
																cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v247, 80);
																break 'b67;
															} else {
																i58705c9b4b9f16b9(cx, fp.wrapping_add(35328), v247, v252, v251);
																v271 = fla((fp as u64).wrapping_add(44032), 80);
																cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v247, 80);
																break 'b67;
															}
														}
														v274 = i0317259ba8ad839f(cx, fp.wrapping_add(35328), v247, v228, v224, splat(3u32 as u32));
														v276 = bsl_r(v247, eq64(v274, v188), v245);
														v259 = v276;
														break 'b61;
													} else {
														v259 = v245;
														break 'b61;
													}
												}
												v260 = v259;
												v261 = and_r(v220, v260);
												v262 = bsl_r(v261, splat(v205 as u32), v206);
												v263 = bic_r(v220, v88);
												v264 = any(&v263);
												if v264 {
													v278 = v205.wrapping_add(1u32);
													(v204, v205, v206) = (v263, v278, v262);
													continue 'l23;
												} else {
													v209 = v262;
													break 'b36;
												}
											} else {
												v209 = v206;
												break 'b36;
											}
										} else {
											v209 = v206;
											break 'b36;
										}
									}
									v210 = bic_r(v165, v88);
									v212 = cne_r(v209, splat(4294967295u32 as u32));
									v213 = and_r(v210, v212);
									v214 = any(&v213);
									if v214 {
										'b54: {
											v281 = add_r(v48, splat(936u32 as u32));
											v283 = add_r(v281, mul_r(splat(8u32 as u32), v209));
											v285 = add64(splat64(a3 as u64), cat_w(v283, R([vdupq_n_u32(0); 2])));
											v286 = v130.wrapping_add(1u32);
											if ((v286 < 64u32)) {
												v290 = 4u32.wrapping_mul(v286);
												v291 = add_r(v116, splat(v290 as u32));
												v294 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v213, v291), 1);
												v295 = cat_w(v294, R([vdupq_n_u32(0); 2]));
												v298 = v295;
												break 'b54;
											} else {
												v298 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v299 = ic5d104877e342f2e(cx, fp.wrapping_add(17920), v213, v298, 65536u64);
										{ let i = words2(v283); stj_u64(v213, bsl_w(v213, { let w0 = l64(v299); let w1 = l64(v155); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v302 = add_r(v48, splat(1448u32 as u32));
										v304 = add_r(v302, mul_r(splat(4u32 as u32), v209));
										v306 = add64(splat64(a3 as u64), cat_w(v304, R([vdupq_n_u32(0); 2])));
										v307 = add_r(v132, splat(28u32 as u32));
										v310 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v213, v307), 1);
										{ let i = words2(v304); stj_u32(v213, v310, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v191 = v176;
										break 'b24;
									} else {
										v191 = v176;
										break 'b24;
									}
								}
							} else {
								v191 = v131;
								break 'b24;
							}
						}
						v192 = add_r(v132, splat(8u32 as u32));
						v195 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v192), 1);
						v200 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v195)))), v132);
						v201 = bic_r(v141, v88);
						v202 = any(&v201);
						if v202 {
							v313 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v201, v313, v191, v200);
							continue 'l6;
						} else {
							v135 = v191;
							break 'b11;
						}
					} else {
						v135 = v131;
						break 'b11;
					}
				} else {
					v135 = v131;
					break 'b11;
				}
			}
			(v316, v317) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v318 = any(&v316);
					if v318 {
						v325 = clt_r(splat(v317 as u32), add_r(v75, splat(1u32 as u32)));
						v328 = and_r(v325, splat(if ((v317 < 64u32)) { u32::MAX } else { 0 }));
						v329 = and_r(v316, v328);
						v330 = any(&v329);
						if v330 {
							v333 = 4u32.wrapping_mul(v317);
							v334 = add_r(v116, splat(v333 as u32));
							{ let i = words2(v334); stj_u32(v329, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v339 = add_r(add_r(v48, splat(680u32 as u32)), splat(v333 as u32));
							{ let i = words2(v339); stj_u32(v329, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v343 = bic_r(v329, v88);
							v344 = any(&v343);
							if v344 {
								v347 = v317.wrapping_add(1u32);
								(v316, v317) = (v343, v347);
								continue 'l14;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v320 = v122;
					v321 = and_r(v89, v320);
					v322 = any(&v321);
					if v322 {
						v350 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v350, 1, v321, v126);
						v354 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v354, 1, v321, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v360 = add_r(v48, splat(16u32 as u32));
					v363 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v360), 1);
					v365 = ceq_r(v363, splat(0u32 as u32));
					v366 = and_r(v89, v365);
					v367 = bic_r(v89, v365);
					v368 = any(&v366);
					if v368 {
						'b49: {
							v371 = cne_r(v63, splat(4294967295u32 as u32));
							v372 = and_r(v366, v371);
							v373 = any(&v372);
							if v373 {
								v379 = fla((fp as u64).wrapping_add(15360), 4);
								v602 = (fp as u64).wrapping_add(15360);
								v380 = fla((fp as u64).wrapping_add(15616), 4);
								v603 = (fp as u64).wrapping_add(15616);
								v381 = i6afb1be7f8e0d8a0(cx, fp.wrapping_add(17920), v372, a0, v92, v63, v602, v603);
								v382 = cne_r(v381, splat(4294967295u32 as u32));
								v383 = v382;
								v384 = and_r(v372, v383);
								v385 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
								v387 = and_r(v382, cne_r(v385, splat(4294967295u32 as u32)));
								v388 = v387;
								v389 = and_r(v372, v388);
								v390 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
								v391 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
								v394 = bsl_r(v372, and_r(v387, cne_r(v390, v391)), splat(if false { u32::MAX } else { 0 }));
								v397 = v394;
								break 'b49;
							} else {
								v397 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v398 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v366, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v401, v402) = (v366, v397);
						'l55: loop {
							'b72: {
								v403 = any(&v401);
								if v403 {
									v411 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
									v412 = clt_r(v411, v115);
									v415 = and_r(v412, ceq_r(v402, R([vdupq_n_u32(0); 2])));
									v416 = and_r(v401, v415);
									v417 = any(&v416);
									if v417 {
										'b80: {
											v420 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
											v421 = cne_r(v420, v63);
											v422 = v421;
											v423 = and_r(v416, v422);
											v424 = any(&v423);
											if v424 {
												v427 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
												v428 = i72658dec740a5445(cx, fp.wrapping_add(17920), v423, a0, v92, v427);
												v429 = bsl_r(v423, v428, v421);
												v432 = v429;
												break 'b80;
											} else {
												v432 = v421;
												break 'b80;
											}
										}
										'b92: {
											v433 = v432;
											v434 = and_r(v416, v433);
											v435 = any(&v434);
											if v435 {
												v437 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
												v438 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v434) as u64 * 4)) as *const u32).read_unaligned();
												v439 = i4c1c396f6d187137(cx, fp.wrapping_add(17920), v434, a0, v92, v438);
												v441 = bsl_r(v434, lt64(splat64(0u64 as u64), v439), v432);
												v444 = v441;
												break 'b92;
											} else {
												v444 = v432;
												break 'b92;
											}
										}
										v445 = bsl_r(v416, v444, v402);
										v446 = bic_r(v416, v88);
										v447 = any(&v446);
										if v447 {
											v449 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
											{ let v = add_r(v449, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v446, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											(v401, v402) = (v446, v445);
											continue 'l55;
										} else {
											v405 = v445;
											break 'b72;
										}
									} else {
										v405 = v402;
										break 'b72;
									}
								} else {
									v405 = v402;
									break 'b72;
								}
							}
							v406 = bic_r(v366, v88);
							v407 = v405;
							v408 = and_r(v406, v407);
							v409 = bsl_r(v408, splat(1u32 as u32), splat(0u32 as u32));
							v376 = v409;
							break 'b45;
						}
					} else {
						v376 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v377 = any(&v367);
					if v377 {
						v455 = cne_r(v363, splat(4u32 as u32));
						v456 = and_r(v367, v455);
						v457 = any(&v456);
						if v457 {
							v462 = add_r(v48, splat(408u32 as u32));
							v465 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v456, v462), 1);
							v466 = add_r(v48, splat(0u32 as u32));
							v469 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v456, v466), 1);
							v470 = v469;
							v471 = add_r(v48, splat(420u32 as u32));
							v474 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v456, v471), 1);
							v475 = cat_w(v474, R([vdupq_n_u32(0); 2]));
							v476 = v470;
							v478 = lt64(splat64(1u64 as u64), v475);
							v479 = bic_r(v456, v478);
							v481 = ida1944dd57e9d62b(cx, fp.wrapping_add(17920), v456, v476, bsl_w(v479, splat64(1u64 as u64), v475));
							v483 = lt64(splat64(1u64 as u64), v465);
							v484 = bic_r(v456, v483);
							v485 = bsl_w(v484, splat64(1u64 as u64), v465);
							(v488, v489, v490, v491) = (v456, 0u32, v485, splat(if false { u32::MAX } else { 0 }));
							'l64: loop {
								'b79: {
									v492 = any(&v488);
									if v492 {
										v500 = clt_r(splat(v489 as u32), v115);
										v501 = and_r(v488, v500);
										v502 = any(&v501);
										if v502 {
											'b89: {
												v505 = i72658dec740a5445(cx, fp.wrapping_add(17920), v501, a0, v92, splat(v489 as u32));
												v507 = ceq_r(v505, R([vdupq_n_u32(0); 2]));
												v508 = and_r(v501, v507);
												v509 = bic_r(v501, v508);
												v510 = bic_r(v509, v88);
												v511 = any(&v510);
												if v511 {
													'b93: {
														v514 = add_r(v48, splat(152u32 as u32));
														v515 = 4u32.wrapping_mul(v489);
														v516 = add_r(v514, splat(v515 as u32));
														v519 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v510, v516), 1);
														v520 = cat_w(v519, R([vdupq_n_u32(0); 2]));
														v521 = i4c1c396f6d187137(cx, fp.wrapping_add(17920), v510, a0, v92, v489);
														v522 = lt64(splat64(0u64 as u64), v520);
														v525 = and_r(v522, lt64(v520, v521));
														v526 = and_r(v510, v525);
														v527 = any(&v526);
														if v527 {
															v535 = ida1944dd57e9d62b(cx, fp.wrapping_add(17920), v526, v490, v521);
															v537 = bsl_w(v526, bsl_w(v526, { let w0 = l64(v535); let w1 = l64(v520); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v490);
															v540 = v537;
															break 'b93;
														} else {
															v540 = v490;
															break 'b93;
														}
													}
													v541 = eq64(v465, splat64(0u64 as u64));
													v542 = v541;
													v543 = and_r(v510, v542);
													v545 = add_r(add_r(v48, splat(88u32 as u32)), splat(v489 as u32));
													v548 = ld_u8(base_on(&v543, 0u64.wrapping_add((a3 as u64))), ix_on(v543, v545), 1);
													v551 = and_r(v541, cne_r(v548, splat(0u32 as u32)));
													v552 = v551;
													v553 = and_r(v510, v552);
													v555 = lt64(splat64(1u64 as u64), v520);
													v556 = bic_r(v553, v555);
													v561 = and_r(v551, ge64(v521, mul64(splat64(2u64 as u64), bsl_w(v556, splat64(1u64 as u64), v520))));
													v562 = and_r(v510, v561);
													v563 = bsl_r(v562, splat(if true { u32::MAX } else { 0 }), v491);
													(v530, v531) = (v540, v563);
													break 'b89;
												} else {
													(v530, v531) = (v490, v491);
													break 'b89;
												}
											}
											v532 = bic_r(v501, v88);
											v533 = any(&v532);
											if v533 {
												v565 = v489.wrapping_add(1u32);
												(v488, v489, v490, v491) = (v532, v565, v530, v531);
												continue 'l64;
											} else {
												(v494, v495) = (v530, v531);
												break 'b79;
											}
										} else {
											(v494, v495) = (v490, v491);
											break 'b79;
										}
									} else {
										(v494, v495) = (v490, v491);
										break 'b79;
									}
								}
								v496 = bic_r(v456, v88);
								v497 = any(&v496);
								if v497 {
									'b98: {
										v568 = and_r(v496, v320);
										v569 = any(&v568);
										if v569 {
											'b101: {
												v572 = lt64(v481, splat64(250u64 as u64));
												v574 = and_r(v572, ge64(v465, splat64(250u64 as u64)));
												v575 = v574;
												v576 = bic_r(v568, v575);
												v577 = any(&v576);
												if v577 {
													v591 = i2a9cc208c8a851d6(cx, fp.wrapping_add(17920), v576, 8u64, v481);
													v593 = bsl_r(v576, lt64(v591, v465), v574);
													v596 = v593;
													break 'b101;
												} else {
													v596 = v574;
													break 'b101;
												}
											}
											v597 = bsl_r(v568, v596, v122);
											v580 = v597;
											break 'b98;
										} else {
											v580 = v122;
											break 'b98;
										}
									}
									v581 = v580;
									v582 = and_r(v496, v581);
									v583 = bic_r(v496, v581);
									v584 = bsl_r(v582, splat(2u32 as u32), v376);
									v587 = orr_r(ge64(v494, splat64(250u64 as u64)), v495);
									v588 = and_r(v583, v587);
									v589 = bsl_r(v588, splat(1u32 as u32), v584);
									v460 = v589;
									break 'b58;
								} else {
									v460 = v376;
									break 'b58;
								}
							}
						} else {
							v460 = v376;
							break 'b58;
						}
					} else {
						v460 = v376;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words2(v56); stj_u32(v89, v460, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0db48308c2b97ebd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i8f133634d6d74488(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = ib3ace6cbccda4519(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v60 {
			ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `kill_place`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0dc4d86318f92f79(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v97: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v94 = fla((fp as u64).wrapping_add(0), 4);
	v95 = (fp as u64).wrapping_add(0);
	v97 = add64(v94, splat64(a0.wrapping_sub(v95) as u64));
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v20 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v71);
											v82 = id811900ea6ccbf42(cx, fp.wrapping_add(5120), v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0dd2f9bbf01356be(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = ib3672bde2d34229d(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = ib3672bde2d34229d(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0dfdd882982bdd56(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0e444dc46d6179cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(a2)[first(&v36) & 7] as u32);
			v38 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `probe_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0e8bf564f4bf5036(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v12: R<2>;
	let mut v41: u64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v147: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v181: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v286: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v292: bool;
	let mut v288: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v305: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v540: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v323: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v334: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v385: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v392: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v524: u32;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v424: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v432: R<2>;
	let mut v449: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v458: u64;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v468: u32;
	let mut v473: R<2>;
	let mut v479: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v484: R<2>;
	let mut v485: u32;
	let mut v486: R<4>;
	let mut v521: u32;
	let mut v487: bool;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v489: R<4>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v490: R<4>;
	let mut v497: R<2>;
	let mut v501: R<2>;
	let mut v518: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((fp as u64).wrapping_add(512), 80);
		v53 = fla((fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v12) & 7] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v12, v56);
		v58 = any(&v57);
		if v58 {
			id066f32d934c4585(cx, fp.wrapping_add(8704), v12, a0, a1);
			v61 = fla((fp as u64).wrapping_add(17408), 80);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		} else {
			i58705c9b4b9f16b9(cx, fp.wrapping_add(8704), v12, v54, a1);
			v65 = fla((fp as u64).wrapping_add(17408), 80);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(512), (fp as u64).wrapping_add(3072), &v12, 80);
	v70 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v12, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v12, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v12, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v12, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v12, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(352u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v12, v112);
	v114 = bic_r(v12, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<2, 4>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64_o(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v41 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32_o(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(344u64 as u64));
						v172 = v159;
						sta_u64(v170, v164, mul64(shr64(add64(add64(v172, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v181 = i3275367ae6c266f9(cx, fp.wrapping_add(8704), v164, a0, 0u32);
						v194 = lda_u32_o(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v181, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 2])))), v164);
						sta_u32(v93, v164, v194);
						sta_u32(v95, v164, splat(0u32 as u32));
						v197 = orr_r(v163, v164);
						v131 = v197;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v200 = lda_u32(v102, v132);
				v201 = cne_r(v200, splat(0u32 as u32));
				v202 = v201;
				v203 = and_r(v132, v202);
				v204 = any(&v203);
				if v204 {
					v207 = i6055878f55141002(cx, fp.wrapping_add(8704), v203, a0, a1);
					v209 = bsl_r(v203, ceq_r(v207, R([vdupq_n_u32(0); 2])), v201);
					v212 = v209;
					break 'b20;
				} else {
					v212 = v201;
					break 'b20;
				}
			}
			'b23: {
				v213 = v212;
				v214 = and_r(v132, v213);
				v215 = any(&v214);
				if v215 {
					v217 = lda_u32(v93, v214);
					sta_u32(v95, v214, v217);
					v219 = orr_r(v131, v214);
					v222 = v219;
					break 'b23;
				} else {
					v222 = v131;
					break 'b23;
				}
			}
			v223 = bic_r(v132, v222);
			v224 = any(&v223);
			if v224 {
				v226 = i737e331388f2add2(cx, fp.wrapping_add(8704), v223, a0, v52);
				v227 = v226;
				v228 = and_r(v223, v227);
				v229 = orr_r(v222, v228);
				v230 = bic_r(v223, v229);
				v231 = any(&v230);
				if v231 {
					v234 = lda_u32(v102, v230);
					v236 = ceq_r(v234, splat(0u32 as u32));
					v237 = and_r(v230, v236);
					v238 = orr_r(v229, v237);
					v239 = bic_r(v230, v238);
					v240 = any(&v239);
					if v240 {
						(v245, v246) = (v239, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v247 = any(&v245);
								if v247 {
									'b36: {
										v249 = lda_u32(v102, v245);
										v250 = clt_r(v246, v249);
										v252 = and_r(v250, clt_r(v246, v84));
										v253 = v252;
										v254 = and_r(v245, v253);
										v255 = any(&v254);
										if v255 {
											v260 = lda_u8(add64(v72, cat_w(v246, R([vdupq_n_u32(0); 2]))), v254);
											v261 = v260;
											v263 = lda_u64(add64(a0, splat64(280u64 as u64)), v254);
											v270 = bsl_r(v254, ceq_r(v261, and_r((lo::<2, 4>(shrv64(v263, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v246), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v252);
											v273 = v270;
											break 'b36;
										} else {
											v273 = v252;
											break 'b36;
										}
									}
									v274 = v273;
									v275 = and_r(v245, v274);
									v276 = any(&v275);
									if v276 {
										v279 = bsl_r(v275, add_r(v246, splat(1u32 as u32)), v246);
										v280 = bic_r(v275, v238);
										(v245, v246) = (v280, v279);
										continue 'l30;
									} else {
										(v283, v284, v285) = (v239, 0u32, v238);
										break 'b35;
									}
								} else {
									(v283, v284, v285) = (v239, 0u32, v238);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v286 = any(&v283);
									if v286 {
										'b44: {
											v292 = (v284 < 2u32);
											if v292 {
												v295 = lda_u32(v102, v283);
												v297 = bsl_r(v283, clt_r(v246, v295), splat(if v292 { u32::MAX } else { 0 }));
												v300 = v297;
												break 'b44;
											} else {
												v300 = splat(if v292 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v301 = v300;
										v302 = and_r(v283, v301);
										v303 = any(&v302);
										if v303 {
											'b54: {
												v305 = (v284 == 1u32);
												if v305 {
													v308 = lda_u32(v102, v302);
													v310 = bsl_r(v302, ceq_r(v308, splat(1u32 as u32)), splat(if v305 { u32::MAX } else { 0 }));
													v313 = v310;
													break 'b54;
												} else {
													v313 = splat(if v305 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v315 = and_r(v313, ne64(v74, splat64(0u64 as u64)));
												v318 = and_r(v315, cne_r(v76, splat(2u32 as u32)));
												v319 = and_r(v302, v318);
												v320 = any(&v319);
												if v320 {
													v323 = lda_u64(add64(a0, splat64(280u64 as u64)), v319);
													v327 = i2859f4fe16c9440d(cx, fp.wrapping_add(8704), v319, v74, and_r((lo::<2, 4>(shr64(v323, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v329 = ne64(v327, splat64(0u64 as u64));
													v330 = and_r(v319, v329);
													v331 = any(&v330);
													if v331 {
														'b69: {
															v338 = fla((fp as u64).wrapping_add(6400), 4);
															v339 = i3275367ae6c266f9(cx, fp.wrapping_add(8704), v330, a0, 0u32);
															v340 = fla((fp as u64).wrapping_add(6656), 4);
															v341 = (l64(v327)[first(&v330) & 7] as u64);
															v343 = eq64(v327, splat64(v341 as u64));
															v344 = bic_r(v330, v343);
															v345 = any(&v344);
															if v345 {
																i02b9ac15dccf0807(cx, fp.wrapping_add(8704), v330, v327, v339);
																v349 = fla((fp as u64).wrapping_add(10240), 4);
																cpyw((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															} else {
																i256b37a05b92a0da(cx, fp.wrapping_add(8704), v330, v341, v339);
																v353 = fla((fp as u64).wrapping_add(10240), 4);
																cpyw((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															}
														}
														cpyw((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(6656), &v330, 8);
														sta_u32(v97, v330, splat(5u32 as u32));
														v358 = add64(a0, splat64(340u64 as u64));
														v360 = add64(v327, splat64(136u64 as u64));
														v362 = sub64(v360, v74);
														sta_u32(v358, v330, (lo::<2, 4>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
														v366 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6400)).wrapping_add(0) as *const u32).add(4 * r))));
														sta_u32(v93, v330, v366);
														v368 = fla((fp as u64).wrapping_add(6528), 4);
														v369 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6528)).wrapping_add(0) as *const u32).add(4 * r))));
														sta_u32(v95, v330, v369);
														v371 = orr_r(v285, v330);
														v334 = v371;
														break 'b64;
													} else {
														v334 = v285;
														break 'b64;
													}
												} else {
													v334 = v285;
													break 'b64;
												}
											}
											'b71: {
												v335 = bic_r(v302, v334);
												v336 = any(&v335);
												if v336 {
													v373 = fla((fp as u64).wrapping_add(8704), 80);
													cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(512), &v335, 80);
													v375 = fla((fp as u64).wrapping_add(8768), 80);
													v376 = cne_r(ld_u8(((fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v377 = v376;
													v378 = bic_r(v335, v377);
													v379 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
													v381 = lda_u32(add64(v379, splat64(36u64 as u64)), v378);
													v382 = bsl_r(v378, v381, splat(0u32 as u32));
													(v389, v390, v391) = (v335, 0u32, v334);
													'l70: loop {
														v392 = any(&v389);
														if v392 {
															v395 = clt_r(splat(v390 as u32), v382);
															v396 = and_r(v389, v395);
															v397 = any(&v396);
															if v397 {
																'b80: {
																	v400 = ic20a5ce629f1123d(cx, fp.wrapping_add(8704), v396, v52, v390);
																	v402 = lda_u32(add64(v400, splat64(0u64 as u64)), v396);
																	v404 = lda_u32(add64(v400, splat64(4u64 as u64)), v396);
																	v405 = (v284 == 0u32);
																	if v405 {
																		v408 = ceq_r(v404, splat(2u32 as u32));
																		v409 = v408;
																		v410 = and_r(v396, v409);
																		v411 = lda_u32(v102, v410);
																		v414 = and_r(and_r(v408, cge_r(v402, v411)), splat(1));
																		v424 = v414;
																		break 'b80;
																	} else {
																		v416 = ceq_r(v404, splat(0u32 as u32));
																		v417 = v416;
																		v418 = and_r(v396, v417);
																		v419 = lda_u32(v102, v418);
																		v422 = and_r(and_r(v416, ceq_r(v402, v419)), splat(1));
																		v424 = v422;
																		break 'b80;
																	}
																}
																v425 = cne_r(v424, R([vdupq_n_u32(0); 2]));
																(v427, v428, v429) = (v396, 0u32, v425);
																'l81: loop {
																	'b86: {
																		v430 = any(&v427);
																		if v430 {
																			v441 = lda_u32(v102, v427);
																			v444 = and_r(clt_r(splat(v428 as u32), v441), v429);
																			v445 = and_r(v427, v444);
																			v446 = any(&v445);
																			if v446 {
																				v449 = add64(v400, splat64(8u64 as u64));
																				v453 = lda_u16(add64(v449, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v445);
																				v454 = v453;
																				v456 = lda_u64(add64(a0, splat64(280u64 as u64)), v445);
																				v458 = (4u32.wrapping_mul(v428) as u64);
																				v463 = bsl_r(v445, ceq_r(v454, and_r((lo::<2, 4>(shr64(v456, (v458 as u32) % 64))), splat(15u32 as u32))), v429);
																				v464 = bic_r(v445, v391);
																				v465 = any(&v464);
																				if v465 {
																					v468 = v428.wrapping_add(1u32);
																					(v427, v428, v429) = (v464, v468, v463);
																					continue 'l81;
																				} else {
																					v432 = v463;
																					break 'b86;
																				}
																			} else {
																				v432 = v429;
																				break 'b86;
																			}
																		} else {
																			v432 = v429;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v433 = bic_r(v396, v391);
																		v435 = ceq_r(v432, R([vdupq_n_u32(0); 2]));
																		v436 = and_r(v433, v435);
																		v437 = bic_r(v433, v436);
																		v438 = bic_r(v437, v391);
																		v439 = any(&v438);
																		if v439 {
																			if v405 {
																				sta_u32(v97, v438, splat(4u32 as u32));
																				i2e2edc1917f7e759(cx, fp.wrapping_add(8704), v438, a0, v400);
																				v479 = orr_r(v391, v438);
																				v473 = v479;
																				break 'b93;
																			} else {
																				if v439 {
																					(v484, v485, v486) = (v438, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v487 = any(&v484);
																							if v487 {
																								v503 = lda_u32(v102, v484);
																								v505 = clt_r(splat(v485 as u32), v503);
																								v506 = and_r(v484, v505);
																								v507 = any(&v506);
																								if v507 {
																									v510 = i3275367ae6c266f9(cx, fp.wrapping_add(8704), v506, a0, v485);
																									v512 = i835392ecb0f4672b(cx, fp.wrapping_add(8704), v506, v70, 0u32, v486, v510);
																									v513 = bsl_w(v506, v512, v486);
																									v514 = bic_r(v506, v391);
																									v515 = any(&v514);
																									if v515 {
																										v518 = v485.wrapping_add(1u32);
																										(v484, v485, v486) = (v514, v518, v513);
																										continue 'l98;
																									} else {
																										v489 = v513;
																										break 'b103;
																									}
																								} else {
																									v489 = v486;
																									break 'b103;
																								}
																							} else {
																								v489 = v486;
																								break 'b103;
																							}
																						}
																						v490 = i29f20df2a8da1c47(cx, fp.wrapping_add(8704), v438, v70, 0u32, v390, v489);
																						sta_u32(v97, v438, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v438, splat(v390 as u32));
																						sta_u32(v93, v438, (lo::<2, 4>(shr64(v490, (32u64 as u32) % 64))));
																						v497 = lda_u32(v93, v438);
																						sta_u32(v95, v438, add_r(v497, (lo::<2, 4>(v490))));
																						v501 = orr_r(v391, v438);
																						v473 = v501;
																						break 'b93;
																					}
																				} else {
																					v473 = v391;
																					break 'b93;
																				}
																			}
																		} else {
																			v473 = v391;
																			break 'b93;
																		}
																	}
																	v474 = bic_r(v396, v473);
																	v475 = any(&v474);
																	if v475 {
																		v521 = v390.wrapping_add(1u32);
																		(v389, v390, v391) = (v474, v521, v473);
																		continue 'l70;
																	} else {
																		v385 = v473;
																		break 'b71;
																	}
																}
															} else {
																v385 = v391;
																break 'b71;
															}
														} else {
															v385 = v391;
															break 'b71;
														}
													}
												} else {
													v385 = v334;
													break 'b71;
												}
											}
											v386 = bic_r(v302, v385);
											v387 = any(&v386);
											if v387 {
												v524 = v284.wrapping_add(1u32);
												(v283, v284, v285) = (v386, v524, v385);
												continue 'l35;
											} else {
												v288 = v385;
												break 'b43;
											}
										} else {
											v288 = v285;
											break 'b43;
										}
									} else {
										v288 = v285;
										break 'b43;
									}
								}
								v289 = bic_r(v239, v288);
								v290 = any(&v289);
								if v290 {
									v528 = ceq_r(v246, splat(0u32 as u32));
									v529 = and_r(v289, v528);
									v530 = orr_r(v288, v529);
									v531 = bic_r(v289, v530);
									v532 = any(&v531);
									if v532 {
										(v537, v538, v539) = (v531, v78, v80);
										'l53: loop {
											'b61: {
												v540 = any(&v537);
												if v540 {
													v548 = clt_r(v538, v539);
													v549 = and_r(v537, v548);
													v550 = any(&v549);
													if v550 {
														v554 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v538, v539).0[r], vdupq_n_s32(-1))));
														v555 = iec3cfebd805b63b8(cx, fp.wrapping_add(8704), v549, a0, v52, v554, v246);
														v557 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v555.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v558 = and_r(v549, v557);
														v559 = bic_r(v549, v557);
														v561 = bsl_r(v558, add_r(v554, splat(1u32 as u32)), v538);
														v562 = bsl_r(v559, v554, v539);
														v563 = bic_r(v549, v530);
														(v537, v538, v539) = (v563, v561, v562);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v531, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v531, v246);
											sta_u32(v93, v531, v538);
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

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0edadd52b1c73f77(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0eddb5c119d5f5a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v17 = i65fe5760ebcdacc3(cx, fp.wrapping_add(6144), v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		{ let v = v18; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v20 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v17, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r))));
		stj_u32(v1, v24, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((fp as u64).wrapping_add(2048), 4);
			v30 = i65fe5760ebcdacc3(cx, fp.wrapping_add(4608), v1, a0, v10);
			{ let v = v30; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v40, v11, v34); for r in 0..2 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v10.0[r], v49.0[r])));
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i65fe5760ebcdacc3(cx, fp.wrapping_add(4608), v1, v55, v10);
				v57 = fla((fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r))));
				stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v65 = fla((fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				stj_u32(v1, v66, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((fp as u64).wrapping_add(1792), 8);
				v86 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v11.0[r], v1.0[r])));
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r))));
				stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v91 = fla((fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v95 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v75 = fla((fp as u64).wrapping_add(1792), 8);
		v76 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ee2e4efa75bd47e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i4a2f800bba0423f2(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = i027e24201ff6a4ea(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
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
	return ((v20 & v30));
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ee41e00cfa26ca6(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = ia215259217eebe44(cx, fp.wrapping_add(20480), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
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
						} else {
							break 'b16;
						}
					}
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v105, v138, v142);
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

/// `blooms_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f34bd395a4e6d7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f4963d43108606b(cx: Cx) {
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
	i8b5f7b2447cc2bdc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f53e4647a6558bb(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v50: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<2>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 2])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = i11b996a8baa4ff58(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words2(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}

