//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `pl_fold`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9cb112547d92585(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v48: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v135: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v285: bool;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v202: R<1>;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v189: R<2>;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v205: bool;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v314: u32;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v207: R<1>;
	let mut v280: u32;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v346: R<2>;
	let mut v569: u64;
	let mut v347: R<2>;
	let mut v570: u64;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v344: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v365: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v427: R<1>;
	let mut v245: u32;
	let mut v266: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v370: bool;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<2>;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v372: R<1>;
	let mut v459: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v481: R<1>;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: u32;
	let mut v558: R<2>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v416: R<1>;
	let mut v564: R<1>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				i13bef30bb2a1aacc(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55);
				v102 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			} else {
				i0850f2b7d90758e4(cx, fp.wrapping_add(17920), v89, v94, a1, a2, a3, a4, v55);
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
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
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
								v152 = cat_w(v151, R([vdupq_n_u32(0); 1]));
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
							v162 = cat_w(v161, R([vdupq_n_u32(0); 1]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v169 = add64(v131, add64(v155, v162));
								v171 = lt64(v169, v131);
								v172 = bic_r(v165, v171);
								v174 = bsl_w(v165, bsl_w(v172, v169, splat64(18446744073709551615u64 as u64)), v131);
								v175 = add_r(v132, splat(16u32 as u32));
								v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v175), 1);
								v180 = sx64(v178);
								v181 = add_r(v132, splat(20u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v181), 1);
								v186 = sx64(v184);
								(v202, v203, v204) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v205 = any(&v202);
										if v205 {
											v214 = clt_r(splat(v203 as u32), v115);
											v217 = and_r(v214, ceq_r(v204, splat(4294967295u32 as u32)));
											v218 = and_r(v202, v217);
											v219 = any(&v218);
											if v219 {
												'b46: {
													v222 = i6a684060059ba0fa(cx, fp.wrapping_add(17920), v218, a0, v111, v113, splat(v203 as u32));
													v223 = add64(a0, splat64(180u64 as u64));
													v224 = lda_u32(v223, v218);
													v225 = iaaef0555156b2dbf(cx, fp.wrapping_add(25600), v218, a0, v224, v222, splat(2u32 as u32));
													v226 = eq64(v225, v180);
													v227 = v226;
													v228 = and_r(v218, v227);
													v229 = any(&v228);
													if v229 {
														v232 = lda_u32(v223, v228);
														v233 = iaaef0555156b2dbf(cx, fp.wrapping_add(25600), v228, a0, v232, v222, splat(3u32 as u32));
														v235 = bsl_r(v228, eq64(v233, v186), v226);
														v238 = v235;
														break 'b46;
													} else {
														v238 = v226;
														break 'b46;
													}
												}
												v239 = v238;
												v240 = and_r(v218, v239);
												v241 = bsl_r(v240, splat(v203 as u32), v204);
												v242 = bic_r(v218, v88);
												v243 = any(&v242);
												if v243 {
													v245 = v203.wrapping_add(1u32);
													(v202, v203, v204) = (v242, v245, v241);
													continue 'l23;
												} else {
													v207 = v241;
													break 'b36;
												}
											} else {
												v207 = v204;
												break 'b36;
											}
										} else {
											v207 = v204;
											break 'b36;
										}
									}
									v208 = bic_r(v165, v88);
									v210 = cne_r(v207, splat(4294967295u32 as u32));
									v211 = and_r(v208, v210);
									v212 = any(&v211);
									if v212 {
										'b54: {
											v248 = add_r(v48, splat(936u32 as u32));
											v250 = add_r(v248, mul_r(splat(8u32 as u32), v207));
											v252 = add64(splat64(a3 as u64), cat_w(v250, R([vdupq_n_u32(0); 1])));
											v253 = v130.wrapping_add(1u32);
											if ((v253 < 64u32)) {
												v257 = 4u32.wrapping_mul(v253);
												v258 = add_r(v116, splat(v257 as u32));
												v261 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v258), 1);
												v262 = cat_w(v261, R([vdupq_n_u32(0); 1]));
												v265 = v262;
												break 'b54;
											} else {
												v265 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v266 = i83e385296a72f8ab(cx, fp.wrapping_add(17920), v211, v265, 65536u64);
										{ let i = words1(v250); stj_u64(v211, bsl_w(v211, { let w0 = l64(v266); let w1 = l64(v155); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v269 = add_r(v48, splat(1448u32 as u32));
										v271 = add_r(v269, mul_r(splat(4u32 as u32), v207));
										v273 = add64(splat64(a3 as u64), cat_w(v271, R([vdupq_n_u32(0); 1])));
										v274 = add_r(v132, splat(28u32 as u32));
										v277 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v211, v274), 1);
										{ let i = words1(v271); stj_u32(v211, v277, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v189 = v174;
										break 'b24;
									} else {
										v189 = v174;
										break 'b24;
									}
								}
							} else {
								v189 = v131;
								break 'b24;
							}
						}
						v190 = add_r(v132, splat(8u32 as u32));
						v193 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v190), 1);
						v198 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v193)))), v132);
						v199 = bic_r(v141, v88);
						v200 = any(&v199);
						if v200 {
							v280 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v199, v280, v189, v198);
							continue 'l6;
						} else {
							v135 = v189;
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
			(v283, v284) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v285 = any(&v283);
					if v285 {
						v292 = clt_r(splat(v284 as u32), add_r(v75, splat(1u32 as u32)));
						v295 = and_r(v292, splat(if ((v284 < 64u32)) { u32::MAX } else { 0 }));
						v296 = and_r(v283, v295);
						v297 = any(&v296);
						if v297 {
							v300 = 4u32.wrapping_mul(v284);
							v301 = add_r(v116, splat(v300 as u32));
							{ let i = words1(v301); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v306 = add_r(add_r(v48, splat(680u32 as u32)), splat(v300 as u32));
							{ let i = words1(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v310 = bic_r(v296, v88);
							v311 = any(&v310);
							if v311 {
								v314 = v284.wrapping_add(1u32);
								(v283, v284) = (v310, v314);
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
					v287 = v122;
					v288 = and_r(v89, v287);
					v289 = any(&v288);
					if v289 {
						v317 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v317, 1, v288, v126);
						v321 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v321, 1, v288, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v327 = add_r(v48, splat(16u32 as u32));
					v330 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v327), 1);
					v332 = ceq_r(v330, splat(0u32 as u32));
					v333 = and_r(v89, v332);
					v334 = bic_r(v89, v332);
					v335 = any(&v333);
					if v335 {
						'b49: {
							v338 = cne_r(v63, splat(4294967295u32 as u32));
							v339 = and_r(v333, v338);
							v340 = any(&v339);
							if v340 {
								v346 = fla((fp as u64).wrapping_add(15360), 4);
								v569 = (fp as u64).wrapping_add(15360);
								v347 = fla((fp as u64).wrapping_add(15616), 4);
								v570 = (fp as u64).wrapping_add(15616);
								v348 = i046929bec2f13ebb(cx, fp.wrapping_add(17920), v339, a0, v92, v63, v569, v570);
								v349 = cne_r(v348, splat(4294967295u32 as u32));
								v350 = v349;
								v351 = and_r(v339, v350);
								v352 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v354 = and_r(v349, cne_r(v352, splat(4294967295u32 as u32)));
								v355 = v354;
								v356 = and_r(v339, v355);
								v357 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v358 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v361 = bsl_r(v339, and_r(v354, cne_r(v357, v358)), splat(if false { u32::MAX } else { 0 }));
								v364 = v361;
								break 'b49;
							} else {
								v364 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v365 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v333, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						(v368, v369) = (v333, v364);
						'l55: loop {
							'b66: {
								v370 = any(&v368);
								if v370 {
									v378 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v379 = clt_r(v378, v115);
									v382 = and_r(v379, ceq_r(v369, R([vdupq_n_u32(0); 1])));
									v383 = and_r(v368, v382);
									v384 = any(&v383);
									if v384 {
										'b74: {
											v387 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v388 = cne_r(v387, v63);
											v389 = v388;
											v390 = and_r(v383, v389);
											v391 = any(&v390);
											if v391 {
												v394 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v395 = i8f2646b37f31602f(cx, fp.wrapping_add(17920), v390, a0, v92, v394);
												v396 = bsl_r(v390, v395, v388);
												v399 = v396;
												break 'b74;
											} else {
												v399 = v388;
												break 'b74;
											}
										}
										'b86: {
											v400 = v399;
											v401 = and_r(v383, v400);
											v402 = any(&v401);
											if v402 {
												v404 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v405 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v401) as u64 * 4)) as *const u32).read_unaligned();
												v406 = i30f15128b90f57dd(cx, fp.wrapping_add(17920), v401, a0, v92, v405);
												v408 = bsl_r(v401, lt64(splat64(0u64 as u64), v406), v399);
												v411 = v408;
												break 'b86;
											} else {
												v411 = v399;
												break 'b86;
											}
										}
										v412 = bsl_r(v383, v411, v369);
										v413 = bic_r(v383, v88);
										v414 = any(&v413);
										if v414 {
											v416 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
											{ let v = add_r(v416, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v413, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											(v368, v369) = (v413, v412);
											continue 'l55;
										} else {
											v372 = v412;
											break 'b66;
										}
									} else {
										v372 = v369;
										break 'b66;
									}
								} else {
									v372 = v369;
									break 'b66;
								}
							}
							v373 = bic_r(v333, v88);
							v374 = v372;
							v375 = and_r(v373, v374);
							v376 = bsl_r(v375, splat(1u32 as u32), splat(0u32 as u32));
							v343 = v376;
							break 'b45;
						}
					} else {
						v343 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v344 = any(&v334);
					if v344 {
						v422 = cne_r(v330, splat(4u32 as u32));
						v423 = and_r(v334, v422);
						v424 = any(&v423);
						if v424 {
							v429 = add_r(v48, splat(408u32 as u32));
							v432 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v429), 1);
							v433 = add_r(v48, splat(0u32 as u32));
							v436 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v433), 1);
							v437 = v436;
							v438 = add_r(v48, splat(420u32 as u32));
							v441 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v423, v438), 1);
							v442 = cat_w(v441, R([vdupq_n_u32(0); 1]));
							v443 = v437;
							v445 = lt64(splat64(1u64 as u64), v442);
							v446 = bic_r(v423, v445);
							v448 = if5da3d5a5da37f56(cx, fp.wrapping_add(17920), v423, v443, bsl_w(v446, splat64(1u64 as u64), v442));
							v450 = lt64(splat64(1u64 as u64), v432);
							v451 = bic_r(v423, v450);
							v452 = bsl_w(v451, splat64(1u64 as u64), v432);
							(v455, v456, v457, v458) = (v423, 0u32, v452, splat(if false { u32::MAX } else { 0 }));
							'l61: loop {
								'b73: {
									v459 = any(&v455);
									if v459 {
										v467 = clt_r(splat(v456 as u32), v115);
										v468 = and_r(v455, v467);
										v469 = any(&v468);
										if v469 {
											'b83: {
												v472 = i8f2646b37f31602f(cx, fp.wrapping_add(17920), v468, a0, v92, splat(v456 as u32));
												v474 = ceq_r(v472, R([vdupq_n_u32(0); 1]));
												v475 = and_r(v468, v474);
												v476 = bic_r(v468, v475);
												v477 = bic_r(v476, v88);
												v478 = any(&v477);
												if v478 {
													'b87: {
														v481 = add_r(v48, splat(152u32 as u32));
														v482 = 4u32.wrapping_mul(v456);
														v483 = add_r(v481, splat(v482 as u32));
														v486 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v477, v483), 1);
														v487 = cat_w(v486, R([vdupq_n_u32(0); 1]));
														v488 = i30f15128b90f57dd(cx, fp.wrapping_add(17920), v477, a0, v92, v456);
														v489 = lt64(splat64(0u64 as u64), v487);
														v492 = and_r(v489, lt64(v487, v488));
														v493 = and_r(v477, v492);
														v494 = any(&v493);
														if v494 {
															v502 = if5da3d5a5da37f56(cx, fp.wrapping_add(17920), v493, v457, v488);
															v504 = bsl_w(v493, bsl_w(v493, { let w0 = l64(v502); let w1 = l64(v487); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v457);
															v507 = v504;
															break 'b87;
														} else {
															v507 = v457;
															break 'b87;
														}
													}
													v508 = eq64(v432, splat64(0u64 as u64));
													v509 = v508;
													v510 = and_r(v477, v509);
													v512 = add_r(add_r(v48, splat(88u32 as u32)), splat(v456 as u32));
													v515 = ld_u8(base_on(&v510, 0u64.wrapping_add((a3 as u64))), ix_on(v510, v512), 1);
													v518 = and_r(v508, cne_r(v515, splat(0u32 as u32)));
													v519 = v518;
													v520 = and_r(v477, v519);
													v522 = lt64(splat64(1u64 as u64), v487);
													v523 = bic_r(v520, v522);
													v528 = and_r(v518, ge64(v488, mul64(splat64(2u64 as u64), bsl_w(v523, splat64(1u64 as u64), v487))));
													v529 = and_r(v477, v528);
													v530 = bsl_r(v529, splat(if true { u32::MAX } else { 0 }), v458);
													(v497, v498) = (v507, v530);
													break 'b83;
												} else {
													(v497, v498) = (v457, v458);
													break 'b83;
												}
											}
											v499 = bic_r(v468, v88);
											v500 = any(&v499);
											if v500 {
												v532 = v456.wrapping_add(1u32);
												(v455, v456, v457, v458) = (v499, v532, v497, v498);
												continue 'l61;
											} else {
												(v461, v462) = (v497, v498);
												break 'b73;
											}
										} else {
											(v461, v462) = (v457, v458);
											break 'b73;
										}
									} else {
										(v461, v462) = (v457, v458);
										break 'b73;
									}
								}
								v463 = bic_r(v423, v88);
								v464 = any(&v463);
								if v464 {
									'b92: {
										v535 = and_r(v463, v287);
										v536 = any(&v535);
										if v536 {
											'b95: {
												v539 = lt64(v448, splat64(250u64 as u64));
												v541 = and_r(v539, ge64(v432, splat64(250u64 as u64)));
												v542 = v541;
												v543 = bic_r(v535, v542);
												v544 = any(&v543);
												if v544 {
													v558 = i734da80121c0f068(cx, fp.wrapping_add(17920), v543, 8u64, v448);
													v560 = bsl_r(v543, lt64(v558, v432), v541);
													v563 = v560;
													break 'b95;
												} else {
													v563 = v541;
													break 'b95;
												}
											}
											v564 = bsl_r(v535, v563, v122);
											v547 = v564;
											break 'b92;
										} else {
											v547 = v122;
											break 'b92;
										}
									}
									v548 = v547;
									v549 = and_r(v463, v548);
									v550 = bic_r(v463, v548);
									v551 = bsl_r(v549, splat(2u32 as u32), v343);
									v554 = orr_r(ge64(v461, splat64(250u64 as u64)), v462);
									v555 = and_r(v550, v554);
									v556 = bsl_r(v555, splat(1u32 as u32), v551);
									v427 = v556;
									break 'b58;
								} else {
									v427 = v343;
									break 'b58;
								}
							}
						} else {
							v427 = v343;
							break 'b58;
						}
					} else {
						v427 = v343;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words1(v56); stj_u32(v89, v427, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba7082399a580d12(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>) {
	let mut v0: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v23 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v25 = add64(v23, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v27 = fla((fp as u64).wrapping_add(18944), 280);
	v28 = add64(v27, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba924a2a95ee583b(cx: Cx) {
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
	ib2fed54582677464(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba9f12256a6f9ff6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v39: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v104: u32;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	v2 = k;
	(v16, v17, v18, v19, v20, v21, v22) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v16);
			if v23 {
				v39 = lda_u64(add64(a0, splat64(176u64 as u64)), v16);
				v43 = lda_u32(add64(v39, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v16);
				v44 = clt_r(splat(v17 as u32), v43);
				v47 = and_r(v44, clt_r(v18, splat(2u32 as u32)));
				v48 = and_r(v16, v47);
				v49 = any(&v48);
				if v49 {
					'b11: {
						v53 = lda_u64(add64(a0, splat64(184u64 as u64)), v48);
						v54 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(46592), v48, v53, a3, splat(v17 as u32));
						v55 = ceq_r(v54, splat(4294967295u32 as u32));
						v56 = v55;
						v57 = bic_r(v48, v56);
						v58 = any(&v57);
						if v58 {
							v61 = i7d83d6ff39fb8f79(cx, fp.wrapping_add(46592), v57, a0, a1, a2, v17);
							v63 = bsl_r(v57, ceq_r(v61, R([vdupq_n_u32(0); 1])), v55);
							v66 = v63;
							break 'b11;
						} else {
							v66 = v55;
							break 'b11;
						}
					}
					'b17: {
						v67 = v66;
						v68 = and_r(v48, v67);
						v69 = bic_r(v48, v68);
						v70 = any(&v69);
						if v70 {
							'b18: {
								v73 = ceq_r(v18, splat(0u32 as u32));
								v74 = and_r(v69, v73);
								v75 = bic_r(v69, v73);
								v76 = any(&v74);
								if v76 {
									v85 = bsl_r(v74, v54, v19);
									v86 = ibc977b2b0b4087ec(cx, fp.wrapping_add(46592), v74, a0, a1, a2, v17);
									v87 = bsl_w(v74, v86, v20);
									(v90, v91) = (v85, v87);
									break 'b18;
								} else {
									(v90, v91) = (v19, v20);
									break 'b18;
								}
							}
							'b23: {
								v92 = any(&v75);
								if v92 {
									v94 = bsl_r(v75, v54, v21);
									v95 = ibc977b2b0b4087ec(cx, fp.wrapping_add(46592), v75, a0, a1, a2, v17);
									v96 = bsl_w(v75, v95, v22);
									(v99, v100) = (v94, v96);
									break 'b23;
								} else {
									(v99, v100) = (v21, v22);
									break 'b23;
								}
							}
							v102 = bsl_r(v69, add_r(v18, splat(1u32 as u32)), v18);
							(v79, v80, v81, v82, v83) = (v102, v90, v91, v99, v100);
							break 'b17;
						} else {
							(v79, v80, v81, v82, v83) = (v18, v19, v20, v21, v22);
							break 'b17;
						}
					}
					if v49 {
						v104 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19, v20, v21, v22) = (v48, v104, v79, v80, v81, v82, v83);
						continue 'l1;
					} else {
						(v25, v26, v27, v28, v29) = (v79, v80, v82, v81, v83);
						break 'b6;
					}
				} else {
					(v25, v26, v27, v28, v29) = (v18, v19, v21, v20, v22);
					break 'b6;
				}
			} else {
				(v25, v26, v27, v28, v29) = (v18, v19, v21, v20, v22);
				break 'b6;
			}
		}
		'b12: {
			v30 = fla((fp as u64).wrapping_add(11264), 368);
			v31 = fla((fp as u64).wrapping_add(23040), 368);
			v32 = (l64(a0)[first(&v2) & 7] as u64);
			v34 = eq64(a0, splat64(v32 as u64));
			v35 = bic_r(v2, v34);
			v36 = any(&v35);
			if v36 {
				i12b1d164e3362e19(cx, fp.wrapping_add(46592), v2, a0, a4);
				v108 = fla((fp as u64).wrapping_add(64512), 368);
				cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			} else {
				i2038aa69780055a3(cx, fp.wrapping_add(46592), v2, v32, a4);
				v112 = fla((fp as u64).wrapping_add(64512), 368);
				cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			}
		}
		cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23040), &v2, 368);
		v116 = fla((fp as u64).wrapping_add(11568), 368);
		stj_u32(v2, v25, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 368)) as *mut u8);
		v118 = fla((fp as u64).wrapping_add(11544), 368);
		v119 = cat_w(v26, R([vdupq_n_u32(0); 1]));
		stj_u64(v2, orr_r(v119, shl64(cat_w(v27, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 368)) as *mut u8);
		v124 = fla((fp as u64).wrapping_add(11528), 368);
		stj_u64(v2, v28, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 368)) as *mut u8);
		v126 = fla((fp as u64).wrapping_add(11536), 368);
		stj_u64(v2, v29, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 368)) as *mut u8);
		v128 = fla((fp as u64).wrapping_add(34816), 368);
		cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa83e93e8dbf2b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v9 as u64))) as *const u32, v12.0[r], v0.0[r]) }]);
	v17 = i6c2029adf23c09f0(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = ic3769cb257134eb6(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa9328fcc78a32e(cx: Cx) {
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
	i024a74e6d99aa5f4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibacf2b23f0d553f8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v65: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	'b5: {
		v1 = k;
		v21 = (l64(a0)[first(&v1) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v37 = ceq_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = add64(a0, splat64(184u64 as u64));
					v47 = lda_u64(v46, v39);
					v48 = (a5 > (0i64 as i32));
					if v48 {
						v53 = 3u32;
						break 'b8;
					} else {
						v53 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v54 = mul_r(splat(8u32 as u32), a3);
					v60 = lda_u32_o(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(v53 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
					v61 = lda_u64(v46, v39);
					if v48 {
						v65 = 2u32;
						break 'b11;
					} else {
						v65 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v71 = lda_u32_o(add64(v61, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(v65 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
					v72 = i60b2153b76f15f7b(cx, fp.wrapping_add(11264), v39, a0, a1, a2, a3, v60, a4, v71);
					v73 = ceq_r(v72, splat(4294967295u32 as u32));
					v74 = v73;
					v75 = and_r(v39, v74);
					v76 = any(&v75);
					if v76 {
						v78 = i60b2153b76f15f7b(cx, fp.wrapping_add(11264), v75, a0, a1, a2, a3, v60, a4, v60);
						v80 = bsl_r(v75, ceq_r(v78, a4), v73);
						v83 = v80;
						break 'b14;
					} else {
						v83 = v73;
						break 'b14;
					}
				}
				v84 = bsl_r(v39, v83, splat(if true { u32::MAX } else { 0 }));
				v44 = v84;
				break 'b5;
			} else {
				v44 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v42 = iddf07b36cdcaefce(cx, fp.wrapping_add(0), v1, v21, a1, a2, a3, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb2282acfcd6ed2d(cx: Cx) {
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
	i018dc2029be2b84e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb40e7100ecb2571(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i0a2658300bb46fcb(cx, fp.wrapping_add(10752), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `delta_group_scan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb65f610edc4e040(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v32: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = fla((fp as u64).wrapping_add(2560), 8);
					v25 = fla((fp as u64).wrapping_add(2816), 4);
					i75b5a0e5c2315c4b(cx, fp.wrapping_add(3584), v0, v23, a3, a4, a5);
					v27 = fla((fp as u64).wrapping_add(6656), 8);
					cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(6656), &v0, 8);
					v30 = any(&v16);
					if v30 {
						v36 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words1(v19); stj_u32(v16, add_r(v12, v36), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v41 = fla((fp as u64).wrapping_add(2564), 8);
				v42 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v43 = add_r(v12, v42);
				v44 = any(&v0);
				if v44 {
					v46 = v11.wrapping_add(a4);
					if v44 {
						if ((v46 < a2)) {
							(v11, v12) = (v46, v43);
							continue 'l3;
						} else {
							v32 = v43;
							break 'b4;
						}
					} else {
						v32 = v43;
						break 'b4;
					}
				} else {
					v32 = v43;
					break 'b4;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb88b9a8842bc5ed(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(30208), v5);
	v53 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v5, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(24576), 144);
				id2cae4a3d823a210(cx, fp.wrapping_add(30208), v99, v50, v64, v67);
				v104 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(30208), v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v99)] as u64));
				v117 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				i9034cff5125b3161(cx, fp.wrapping_add(30208), v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7810f9b3373e81(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i228986678d9b777d(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						icf935a467d784e4e(cx, fp.wrapping_add(9728), v14, a0, v11);
						v30 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						i835d92126de305a2(cx, fp.wrapping_add(9728), v14, v22, v11);
						v34 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i2bab02318b8c4dc6(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i354235ad28b18497(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc8f9c8b049138d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 368);
			v19 = (fp as u64).wrapping_add(39680);
			v20 = (fp as u64).wrapping_add(51456);
			i5b811087219a0c20(cx, fp.wrapping_add(75264), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(93184);
			core::ptr::copy((v22 as u64) as *const u8, (v19 as u64) as *mut u8, 368);
			v25 = (fp as u64).wrapping_add(39984);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(39960);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(39944);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(39952);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(63488);
			v35 = (fp as u64).wrapping_add(19968);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 368), [(v19 as u64); 8], &v1, 368);
			v38 = ic9aa805bd7720dc1(cx, fp.wrapping_add(32768), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ibcc5c47fffe10d12(cx, fp.wrapping_add(32768), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, a3);
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ibcc5c47fffe10d12(cx, fp.wrapping_add(32768), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, a4), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = ic9aa805bd7720dc1(cx, fp.wrapping_add(32768), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc9702004c354aa6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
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
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				i2d427db78708113b(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 4);
				id73a473afb4cb312(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(59904), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 4);
				icc07355d9e3b8d73(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				ia83c1fe96b41820b(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				i36db0dd3619204e0(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc97662d75e6f941(cx: Cx) {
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
	id9c04213fc93b434(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc977b2b0b4087ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v14: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v24 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3))) as u32));
				v26 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v29 = lda_u32_o(add64(v26, cat_w(v24, R([vdupq_n_u32(0); 1]))), v0);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v0, v31);
				v33 = any(&v32);
				if v33 {
					v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v32);
					v42 = lda_u32(add64(a0, splat64(264u64 as u64)), v32);
					v44 = lda_u32(add64(a0, splat64(268u64 as u64)), v32);
					v46 = lda_u32(add64(a0, splat64(272u64 as u64)), v32);
					v47 = idac2df5704d85cc7(cx, fp.wrapping_add(10752), v32, a0, a1, a3);
					v48 = i1093222ef49d2dd3(cx, fp.wrapping_add(10752), v32, a0, v40, v42, v44, v46, v47);
					(v51, v52) = (v32, v48);
					break 'b6;
				} else {
					(v51, v52) = (v5, splat64(v14 as u64));
					break 'b6;
				}
			}
			v53 = bic_r(v0, v51);
			v54 = any(&v53);
			if v54 {
				v56 = i71653f2cdde46f3b(cx, fp.wrapping_add(10752), v53, a0, a1, v24);
				v57 = bsl_w(v53, v56, v52);
				v37 = v57;
				break 'b5;
			} else {
				v37 = v52;
				break 'b5;
			}
		} else {
			v35 = ie9694cc1c134c03f(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcbc98eecf6d14f5(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v41: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v459: u64;
	let mut v460: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v317: R<2>;
	let mut v198: u32;
	let mut v271: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v282: u32;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v451: u32;
	let mut v209: u32;
	let mut v283: bool;
	let mut v307: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v222: u32;
	let mut v289: R<1>;
	let mut v287: R<1>;
	let mut v347: u32;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v295: R<1>;
	let mut v301: R<1>;
	let mut v299: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v443: u32;
	let mut v372: u32;
	let mut v378: u32;
	let mut v379: bool;
	let mut v380: bool;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v390: R<1>;
	let mut v388: R<1>;
	let mut v391: bool;
	let mut v435: u32;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v397: i32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v433: R<2>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(24576), v10);
	v69 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v128 = i3da52405010071fc(cx, fp.wrapping_add(24576), v122, v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = i3da52405010071fc(cx, fp.wrapping_add(24576), v122, v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v138 = (v135 == 4u32);
						if v138 {
							'b17: {
								v142 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v142 == 0u32)) {
									break 'b17;
								} else {
									v154 = (((v131.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v154 != 0u32)) {
										break 'b17;
									} else {
										if v123 {
											v160 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v162 = (((v131.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v123 {
												if ((0u32 < v137)) {
													v165 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v166 = 8u32.wrapping_mul(v165);
																v171 = v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v198 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b75: {
																				if ((!v179)) {
																					v209 = 5u32;
																					break 'b75;
																				} else {
																					if ((4294967295u32.wrapping_sub(v178) <= v162)) {
																						v209 = 2u32;
																						break 'b75;
																					} else {
																						v209 = 7u32;
																						break 'b75;
																					}
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned(v209);
																			break 'b67;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v160 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v123 {
															v222 = v165.wrapping_add(1u32);
															if v123 {
																if ((v222 < v137)) {
																	v165 = v222;
																	continue 'l36;
																} else {
																	(v146, v147) = (v122, v121);
																	break 'b16;
																}
															} else {
																(v146, v147) = (v122, v121);
																break 'b16;
															}
														} else {
															(v146, v147) = (v122, v121);
															break 'b16;
														}
													}
												} else {
													(v146, v147) = (v122, v121);
													break 'b16;
												}
											} else {
												(v146, v147) = (v122, v121);
												break 'b16;
											}
										} else {
											(v146, v147) = (v122, v121);
											break 'b16;
										}
									}
								}
							}
							v150 = orr_r(v121, v122);
							(v146, v147) = (v41, v150);
							break 'b16;
						} else {
							(v146, v147) = (v122, v121);
							break 'b16;
						}
					}
					v148 = any(&v146);
					if v148 {
						'b29: {
							if v148 {
								(v232, v233, v234) = (v146, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v232);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245, v246) = (v232, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b59: {
														v247 = ia570fbb5e7cd6f21(cx, fp.wrapping_add(24576), v243, splat64(v128 as u64), v131, splat(v244 as u32), v133, v135);
														v249 = cne_r(v247, splat(v233 as u32));
														v250 = and_r(v243, v249);
														v251 = bic_r(v243, v250);
														v252 = bic_r(v251, v147);
														v253 = any(&v252);
														if v253 {
															'b68: {
																v271 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v244).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v271 != 6u32)) {
																	v282 = 1u32;
																	break 'b68;
																} else {
																	v282 = 0u32;
																	break 'b68;
																}
															}
															'b92: {
																v283 = (v271 == 6u32);
																if v283 {
																	v289 = splat(if v283 { u32::MAX } else { 0 });
																	break 'b92;
																} else {
																	v287 = bsl_r(v252, splat(if ((v271 == 7u32)) { u32::MAX } else { 0 }), splat(if v283 { u32::MAX } else { 0 }));
																	v289 = v287;
																	break 'b92;
																}
															}
															'b102: {
																v290 = v289;
																v291 = bic_r(v252, v290);
																v295 = bsl_r(v252, add_r(v245, add_r(splat(v282 as u32), bsl_r(v291, splat(0u32 as u32), splat(1u32 as u32)))), v245);
																if v283 {
																	v301 = splat(if v283 { u32::MAX } else { 0 });
																	break 'b102;
																} else {
																	v299 = bsl_r(v252, splat(if ((v271 == 7u32)) { u32::MAX } else { 0 }), splat(if v283 { u32::MAX } else { 0 }));
																	v301 = v299;
																	break 'b102;
																}
															}
															v302 = v301;
															v303 = and_r(v252, v302);
															v305 = bsl_r(v303, add_r(v246, splat(1u32 as u32)), v246);
															(v275, v276) = (v295, v305);
															break 'b59;
														} else {
															(v275, v276) = (v245, v246);
															break 'b59;
														}
													}
													v277 = bic_r(v243, v147);
													v278 = any(&v277);
													if v278 {
														v307 = v244.wrapping_add(1u32);
														if v278 {
															if ((v307 < v137)) {
																(v243, v244, v245, v246) = (v277, v307, v275, v276);
																continue 'l42;
															} else {
																(v255, v256) = (v276, v275);
																break 'b39;
															}
														} else {
															(v255, v256) = (v276, v275);
															break 'b39;
														}
													} else {
														(v255, v256) = (v276, v275);
														break 'b39;
													}
												}
											} else {
												(v255, v256) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v255, v256) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v257 = bic_r(v232, v147);
										v258 = any(&v257);
										if v258 {
											'b60: {
												if v138 {
													(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned((words1(v255)[last(&v257)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v327 = ceq_r(v256, splat(0u32 as u32));
											v328 = and_r(v257, v327);
											v329 = bic_r(v257, v328);
											v330 = bic_r(v329, v147);
											v331 = any(&v330);
											if v331 {
												v337 = (((v80.wrapping_add((((2u32.wrapping_add(v233) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v338 = i3da52405010071fc(cx, fp.wrapping_add(24576), v330, v66, v337);
												v339 = (words1(v256)[first(&v330) & 7] as u32);
												v340 = i69b4bda7d3551058(cx, fp.wrapping_add(24576), v330, v338, v339);
												v342 = ceq_r(v340, splat(4294967295u32 as u32));
												v343 = bic_r(v330, v342);
												v344 = bsl_r(v343, v340, splat(268435455u32 as u32));
												if v331 {
													(v347, v348, v349) = (0u32, v344, v234);
													'l95: loop {
														'b105: {
															if v331 {
																if ((0u32 < v137)) {
																	(v353, v354, v355) = (0u32, v348, v349);
																	'l106: loop {
																		'b115: {
																			v356 = ia570fbb5e7cd6f21(cx, fp.wrapping_add(24576), v330, splat64(v128 as u64), v131, splat(v353 as u32), v133, v135);
																			v358 = cne_r(v356, splat(v233 as u32));
																			v359 = and_r(v330, v358);
																			v360 = bic_r(v330, v359);
																			v361 = bic_r(v360, v147);
																			v362 = any(&v361);
																			if v362 {
																				'b118: {
																					v372 = 8u32.wrapping_mul(v353);
																					v378 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v372.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v379 = (v378 != 6u32);
																					v380 = (v378 == 6u32);
																					if v380 {
																						v390 = splat(if v380 { u32::MAX } else { 0 });
																						break 'b118;
																					} else {
																						v388 = bsl_r(v361, splat(if ((v378 == 7u32)) { u32::MAX } else { 0 }), splat(if v380 { u32::MAX } else { 0 }));
																						v390 = v388;
																						break 'b118;
																					}
																				}
																				'b125: {
																					v391 = (v347 != 0u32);
																					if v391 {
																						v394 = and_r(ceq_r(v390, R([vdupq_n_u32(0); 1])), splat(1));
																						v399 = v394;
																						break 'b125;
																					} else {
																						v397 = (((!v379)) as i32);
																						v399 = splat(v397 as u32);
																						break 'b125;
																					}
																				}
																				v401 = cne_r(v399, R([vdupq_n_u32(0); 1]));
																				v402 = and_r(v361, v401);
																				v403 = orr_r(v359, v402);
																				v404 = bic_r(v361, v403);
																				v405 = bic_r(v404, v147);
																				v406 = any(&v405);
																				if v406 {
																					'b135: {
																						'b134: {
																							if v391 {
																								if v379 {
																									(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v372.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v354)[last(&v405)] as u32));
																									break 'b135;
																								} else {
																									break 'b134;
																								}
																							} else {
																								break 'b134;
																							}
																						}
																						(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v372.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v354)[last(&v405)] as u32));
																						break 'b135;
																					}
																					v428 = cne_r(v354, splat(268435455u32 as u32));
																					v429 = and_r(v405, v428);
																					v431 = bsl_r(v429, add_r(v354, splat(1u32 as u32)), v354);
																					v433 = bsl_w(v429, add64(v355, splat64(1u64 as u64)), v355);
																					(v383, v384) = (v431, v433);
																					break 'b115;
																				} else {
																					(v383, v384) = (v354, v355);
																					break 'b115;
																				}
																			} else {
																				(v383, v384) = (v354, v355);
																				break 'b115;
																			}
																		}
																		if v331 {
																			v435 = v353.wrapping_add(1u32);
																			if v331 {
																				if ((v435 < v137)) {
																					(v353, v354, v355) = (v435, v383, v384);
																					continue 'l106;
																				} else {
																					(v364, v365) = (v383, v384);
																					break 'b105;
																				}
																			} else {
																				(v364, v365) = (v383, v384);
																				break 'b105;
																			}
																		} else {
																			(v364, v365) = (v383, v384);
																			break 'b105;
																		}
																	}
																} else {
																	(v364, v365) = (v348, v349);
																	break 'b105;
																}
															} else {
																(v364, v365) = (v348, v349);
																break 'b105;
															}
														}
														if v331 {
															v443 = v347.wrapping_add(1u32);
															if v331 {
																if ((v443 < 2u32)) {
																	(v347, v348, v349) = (v443, v364, v365);
																	continue 'l95;
																} else {
																	v317 = v365;
																	break 'b52;
																}
															} else {
																v317 = v365;
																break 'b52;
															}
														} else {
															v317 = v365;
															break 'b52;
														}
													}
												} else {
													v317 = v234;
													break 'b52;
												}
											} else {
												v317 = v234;
												break 'b52;
											}
										} else {
											v317 = v234;
											break 'b52;
										}
									}
									if v258 {
										v451 = v233.wrapping_add(1u32);
										if v258 {
											if ((v451 < 8u32)) {
												(v232, v233, v234) = (v257, v451, v317);
												continue 'l28;
											} else {
												v237 = v317;
												break 'b29;
											}
										} else {
											v237 = v317;
											break 'b29;
										}
									} else {
										v237 = v317;
										break 'b29;
									}
								}
							} else {
								v237 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v238 = bic_r(v146, v147);
						v239 = any(&v238);
						if v239 {
							v459 = v131.wrapping_add(344u64);
							v460 = (((v459 as u64)) as *const u64).read_unaligned();
							(((v459 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v460 as u64), v237))[last(&v238)] as u64));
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
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcc5c47fffe10d12(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ia9fbfe65da600fea(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	i835d92126de305a2(cx, fp.wrapping_add(9728), v0, a0, v5);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i2c82e3d3c14eba47(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v10;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcdd9b7c8abb49e7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v221: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: u64;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v194: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v195: u32;
	let mut v214: R<2>;
	let mut v216: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(90112), v6);
	v59 = (fp as u64).wrapping_add(107008);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(90112), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(90112), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					ic8dff97a8b583b75(cx, fp.wrapping_add(90112), v105, v56, v70, v73, true);
					v111 = (fp as u64).wrapping_add(110080);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v111 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v118 = (fp as u64).wrapping_add(33792);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(90112), v105, v56, v120);
					v122 = (fp as u64).wrapping_add(35840);
					i2aad52c6f8475174(cx, fp.wrapping_add(90112), v105, v121, v117);
					v124 = (fp as u64).wrapping_add(93184);
					core::ptr::copy((v124 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v127 = (((v119 as u64)) as *const u32).read_unaligned();
					v128 = i3da52405010071fc(cx, fp.wrapping_add(90112), v105, v56, v127);
					v129 = fla((fp as u64).wrapping_add(38144), 4);
					v221 = (fp as u64).wrapping_add(38144);
					v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v132 = i3da52405010071fc(cx, fp.wrapping_add(90112), v105, v56, v131);
					v133 = (fp as u64).wrapping_add(90112);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v135 = (((v133 as u64)) as *const u64).read_unaligned();
					v137 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v138 = fla((fp as u64).wrapping_add(41472), 4);
					ic121bb5b21cdbf0c(cx, fp.wrapping_add(90112), v105, v132, v108, v137);
					v140 = fla((fp as u64).wrapping_add(116224), 4);
					cpyw((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(116224), &v105, 104);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v144 = (((v133 as u64)) as *const u64).read_unaligned();
					v146 = (((v144.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v148 = clt_r(v96, splat(v146 as u32));
					v149 = and_r(v105, v148);
					v150 = any(&v149);
					if v150 {
						ic8c7b7c8801a2a37(cx, fp.wrapping_add(90112), v149, v108, v118, v96);
						i62853a63aac95678(cx, fp.wrapping_add(90112), v149, v108, v118, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v157 = fla((fp as u64).wrapping_add(44800), 216);
					id40927658ef869ba(cx, fp.wrapping_add(90112), v105, v108);
					v159 = fla((fp as u64).wrapping_add(105984), 216);
					cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(105984), &v105, 216);
					v161 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
					v162 = fla((fp as u64).wrapping_add(51712), 216);
					id40927658ef869ba(cx, fp.wrapping_add(90112), v105, v108);
					cpyb((fp as u64).wrapping_add(51712), (fp as u64).wrapping_add(105984), &v105, 216);
					v166 = ld_u32(((fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v167 = add_r(v161, v166);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v169 = (((v133 as u64)) as *const u64).read_unaligned();
					v171 = (((v169.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v174 = clt_r(v96, mul_r(v167, splat(v171 as u32)));
					v175 = and_r(v105, v174);
					v176 = any(&v175);
					if v176 {
						v178 = fla((fp as u64).wrapping_add(58624), 480);
						i6e537ab75f73a185(cx, fp.wrapping_add(90112), v175, v108, v128);
						v180 = fla((fp as u64).wrapping_add(127488), 480);
						cpyb((fp as u64).wrapping_add(58624), (fp as u64).wrapping_add(127488), &v175, 480);
						i8a4ec5801f905533(cx, fp.wrapping_add(90112), v175, splat64(v128 as u64), v221, v178, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v185 = i82a11ea577231726(cx, fp.wrapping_add(90112), v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v187 = (((v133 as u64)) as *const u64).read_unaligned();
					v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v192 = v189.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v106 {
						if ((1u32 < v192)) {
							v194 = 1u32;
							'l21: loop {
								v195 = v194.wrapping_mul(2u32);
								if v106 {
									if ((v195 < v192)) {
										v194 = v195;
										continue 'l21;
									} else {
										v197 = v195;
										break 'b20;
									}
								} else {
									v197 = v195;
									break 'b20;
								}
							}
						} else {
							v197 = 1u32;
							break 'b20;
						}
					} else {
						v197 = 1u32;
						break 'b20;
					}
				}
				v200 = clt_r(v96, splat(v185.wrapping_mul(v197) as u32));
				v201 = and_r(v105, v200);
				v202 = any(&v201);
				if v202 {
					v214 = fla((fp as u64).wrapping_add(73984), 480);
					i6e537ab75f73a185(cx, fp.wrapping_add(90112), v201, v108, v128);
					v216 = fla((fp as u64).wrapping_add(127488), 480);
					cpyb((fp as u64).wrapping_add(73984), (fp as u64).wrapping_add(127488), &v201, 480);
					i7de4110a454775bd(cx, fp.wrapping_add(90112), v201, splat64(v108 as u64), splat64(v128 as u64), v214, v96);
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

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd1575b2d72d6790(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: u32;
	let mut v31: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = i5d4f6c3549a7980e(cx, fp.wrapping_add(13824), v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (fp as u64).wrapping_add(7936);
			v16 = (fp as u64).wrapping_add(7424);
			v17 = (fp as u64).wrapping_add(7680);
			v18 = (fp as u64).wrapping_add(10496);
			i070da822ba42a6b5(cx, fp.wrapping_add(13824), v1, a0, a1, v16, v17);
			v20 = (fp as u64).wrapping_add(30208);
			core::ptr::copy((v20 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = if012059263e0e9dd(cx, fp.wrapping_add(13824), v1, a0, v10, v27, a2);
				v25 = v28;
				break 'b3;
			} else {
				v30 = (((v16 as u64)) as *const u32).read_unaligned();
				v31 = if6753f5de551142e(cx, fp.wrapping_add(13824), v1, v15, v30, a2);
				v25 = v31;
				break 'b3;
			}
		}
	}
	return v25;
}

