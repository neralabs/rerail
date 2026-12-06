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
pub(super) unsafe fn ie4216b96219d5884(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: R<1>) {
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
	let mut v93: u64;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u64;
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
	let mut v285: R<1>;
	let mut v286: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v287: bool;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v188: R<2>;
	let mut v204: R<1>;
	let mut v205: u32;
	let mut v206: R<1>;
	let mut v191: R<2>;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v308: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v207: bool;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v316: u32;
	let mut v319: R<1>;
	let mut v323: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v209: R<1>;
	let mut v282: u32;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v348: R<2>;
	let mut v571: u64;
	let mut v349: R<2>;
	let mut v572: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v346: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v429: R<1>;
	let mut v247: u32;
	let mut v268: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v372: bool;
	let mut v431: R<1>;
	let mut v434: R<2>;
	let mut v435: R<1>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v457: R<1>;
	let mut v458: u32;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v374: R<1>;
	let mut v461: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v483: R<1>;
	let mut v484: u32;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<2>;
	let mut v500: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v406: R<1>;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v549: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: u32;
	let mut v560: R<2>;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v418: R<1>;
	let mut v566: R<1>;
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
			v93 = (l64(a0)[first(&v89) & 7] as u64);
			v95 = eq64(a0, splat64(v93 as u64));
			v96 = bic_r(v89, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (fp as u64).wrapping_add(9472);
				v101 = (fp as u64).wrapping_add(28672);
				ia085b928ed058e31(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55, v100.wrapping_sub(v101));
				break 'b5;
			} else {
				v105 = (fp as u64).wrapping_add(9472);
				v106 = (fp as u64).wrapping_add(28672);
				ic26f01885808eb6d(cx, fp.wrapping_add(17920), v89, v93, a1, a2, a3, a4, v55, v105.wrapping_sub(v106));
				break 'b5;
			}
		}
		v111 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 64);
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
													v224 = if1d37bd3e2cfd075(cx, fp.wrapping_add(17920), v220, a0, v111, v113, splat(v205 as u32));
													v225 = add64(a0, splat64(180u64 as u64));
													v226 = lda_u32(v225, v220);
													v227 = i9d6af60bd3c4954e(cx, fp.wrapping_add(25600), v220, a0, v226, v224, splat(2u32 as u32));
													v228 = eq64(v227, v182);
													v229 = v228;
													v230 = and_r(v220, v229);
													v231 = any(&v230);
													if v231 {
														v234 = lda_u32(v225, v230);
														v235 = i9d6af60bd3c4954e(cx, fp.wrapping_add(25600), v230, a0, v234, v224, splat(3u32 as u32));
														v237 = bsl_r(v230, eq64(v235, v188), v228);
														v240 = v237;
														break 'b46;
													} else {
														v240 = v228;
														break 'b46;
													}
												}
												v241 = v240;
												v242 = and_r(v220, v241);
												v243 = bsl_r(v242, splat(v205 as u32), v206);
												v244 = bic_r(v220, v88);
												v245 = any(&v244);
												if v245 {
													v247 = v205.wrapping_add(1u32);
													(v204, v205, v206) = (v244, v247, v243);
													continue 'l23;
												} else {
													v209 = v243;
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
											v250 = add_r(v48, splat(936u32 as u32));
											v252 = add_r(v250, mul_r(splat(8u32 as u32), v209));
											v254 = add64(splat64(a3 as u64), cat_w(v252, R([vdupq_n_u32(0); 1])));
											v255 = v130.wrapping_add(1u32);
											if ((v255 < 64u32)) {
												v259 = 4u32.wrapping_mul(v255);
												v260 = add_r(v116, splat(v259 as u32));
												v263 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v213, v260), 1);
												v264 = cat_w(v263, R([vdupq_n_u32(0); 1]));
												v267 = v264;
												break 'b54;
											} else {
												v267 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v268 = i83e385296a72f8ab(cx, fp.wrapping_add(17920), v213, v267, 65536u64);
										{ let i = words1(v252); stj_u64(v213, bsl_w(v213, { let w0 = l64(v268); let w1 = l64(v155); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v271 = add_r(v48, splat(1448u32 as u32));
										v273 = add_r(v271, mul_r(splat(4u32 as u32), v209));
										v275 = add64(splat64(a3 as u64), cat_w(v273, R([vdupq_n_u32(0); 1])));
										v276 = add_r(v132, splat(28u32 as u32));
										v279 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v213, v276), 1);
										{ let i = words1(v273); stj_u32(v213, v279, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
							v282 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v201, v282, v191, v200);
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
			(v285, v286) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v287 = any(&v285);
					if v287 {
						v294 = clt_r(splat(v286 as u32), add_r(v75, splat(1u32 as u32)));
						v297 = and_r(v294, splat(if ((v286 < 64u32)) { u32::MAX } else { 0 }));
						v298 = and_r(v285, v297);
						v299 = any(&v298);
						if v299 {
							v302 = 4u32.wrapping_mul(v286);
							v303 = add_r(v116, splat(v302 as u32));
							{ let i = words1(v303); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v308 = add_r(add_r(v48, splat(680u32 as u32)), splat(v302 as u32));
							{ let i = words1(v308); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v312 = bic_r(v298, v88);
							v313 = any(&v312);
							if v313 {
								v316 = v286.wrapping_add(1u32);
								(v285, v286) = (v312, v316);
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
					v289 = v122;
					v290 = and_r(v89, v289);
					v291 = any(&v290);
					if v291 {
						v319 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v319, 1, v290, v126);
						v323 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v323, 1, v290, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v329 = add_r(v48, splat(16u32 as u32));
					v332 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v329), 1);
					v334 = ceq_r(v332, splat(0u32 as u32));
					v335 = and_r(v89, v334);
					v336 = bic_r(v89, v334);
					v337 = any(&v335);
					if v337 {
						'b49: {
							v340 = cne_r(v63, splat(4294967295u32 as u32));
							v341 = and_r(v335, v340);
							v342 = any(&v341);
							if v342 {
								v348 = fla((fp as u64).wrapping_add(15360), 4);
								v571 = (fp as u64).wrapping_add(15360);
								v349 = fla((fp as u64).wrapping_add(15616), 4);
								v572 = (fp as u64).wrapping_add(15616);
								v350 = i1619cbc0c769e60a(cx, fp.wrapping_add(17920), v341, a0, v92, v63, v571, v572);
								v351 = cne_r(v350, splat(4294967295u32 as u32));
								v352 = v351;
								v353 = and_r(v341, v352);
								v354 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r))));
								v356 = and_r(v351, cne_r(v354, splat(4294967295u32 as u32)));
								v357 = v356;
								v358 = and_r(v341, v357);
								v359 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r))));
								v360 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
								v363 = bsl_r(v341, and_r(v356, cne_r(v359, v360)), splat(if false { u32::MAX } else { 0 }));
								v366 = v363;
								break 'b49;
							} else {
								v366 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v367 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v335, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						(v370, v371) = (v335, v366);
						'l55: loop {
							'b66: {
								v372 = any(&v370);
								if v372 {
									v380 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
									v381 = clt_r(v380, v115);
									v384 = and_r(v381, ceq_r(v371, R([vdupq_n_u32(0); 1])));
									v385 = and_r(v370, v384);
									v386 = any(&v385);
									if v386 {
										'b74: {
											v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
											v390 = cne_r(v389, v63);
											v391 = v390;
											v392 = and_r(v385, v391);
											v393 = any(&v392);
											if v393 {
												v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
												v397 = i03cab55af32287e7(cx, fp.wrapping_add(17920), v392, a0, v92, v396);
												v398 = bsl_r(v392, v397, v390);
												v401 = v398;
												break 'b74;
											} else {
												v401 = v390;
												break 'b74;
											}
										}
										'b86: {
											v402 = v401;
											v403 = and_r(v385, v402);
											v404 = any(&v403);
											if v404 {
												v406 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
												v407 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v403) as u64 * 4)) as *const u32).read_unaligned();
												v408 = iab7af8b97948729c(cx, fp.wrapping_add(17920), v403, a0, v92, v407);
												v410 = bsl_r(v403, lt64(splat64(0u64 as u64), v408), v401);
												v413 = v410;
												break 'b86;
											} else {
												v413 = v401;
												break 'b86;
											}
										}
										v414 = bsl_r(v385, v413, v371);
										v415 = bic_r(v385, v88);
										v416 = any(&v415);
										if v416 {
											v418 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
											{ let v = add_r(v418, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v415, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											(v370, v371) = (v415, v414);
											continue 'l55;
										} else {
											v374 = v414;
											break 'b66;
										}
									} else {
										v374 = v371;
										break 'b66;
									}
								} else {
									v374 = v371;
									break 'b66;
								}
							}
							v375 = bic_r(v335, v88);
							v376 = v374;
							v377 = and_r(v375, v376);
							v378 = bsl_r(v377, splat(1u32 as u32), splat(0u32 as u32));
							v345 = v378;
							break 'b45;
						}
					} else {
						v345 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v346 = any(&v336);
					if v346 {
						v424 = cne_r(v332, splat(4u32 as u32));
						v425 = and_r(v336, v424);
						v426 = any(&v425);
						if v426 {
							v431 = add_r(v48, splat(408u32 as u32));
							v434 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v425, v431), 1);
							v435 = add_r(v48, splat(0u32 as u32));
							v438 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v425, v435), 1);
							v439 = v438;
							v440 = add_r(v48, splat(420u32 as u32));
							v443 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v425, v440), 1);
							v444 = cat_w(v443, R([vdupq_n_u32(0); 1]));
							v445 = v439;
							v447 = lt64(splat64(1u64 as u64), v444);
							v448 = bic_r(v425, v447);
							v450 = if5da3d5a5da37f56(cx, fp.wrapping_add(17920), v425, v445, bsl_w(v448, splat64(1u64 as u64), v444));
							v452 = lt64(splat64(1u64 as u64), v434);
							v453 = bic_r(v425, v452);
							v454 = bsl_w(v453, splat64(1u64 as u64), v434);
							(v457, v458, v459, v460) = (v425, 0u32, v454, splat(if false { u32::MAX } else { 0 }));
							'l61: loop {
								'b73: {
									v461 = any(&v457);
									if v461 {
										v469 = clt_r(splat(v458 as u32), v115);
										v470 = and_r(v457, v469);
										v471 = any(&v470);
										if v471 {
											'b83: {
												v474 = i03cab55af32287e7(cx, fp.wrapping_add(17920), v470, a0, v92, splat(v458 as u32));
												v476 = ceq_r(v474, R([vdupq_n_u32(0); 1]));
												v477 = and_r(v470, v476);
												v478 = bic_r(v470, v477);
												v479 = bic_r(v478, v88);
												v480 = any(&v479);
												if v480 {
													'b87: {
														v483 = add_r(v48, splat(152u32 as u32));
														v484 = 4u32.wrapping_mul(v458);
														v485 = add_r(v483, splat(v484 as u32));
														v488 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v479, v485), 1);
														v489 = cat_w(v488, R([vdupq_n_u32(0); 1]));
														v490 = iab7af8b97948729c(cx, fp.wrapping_add(17920), v479, a0, v92, v458);
														v491 = lt64(splat64(0u64 as u64), v489);
														v494 = and_r(v491, lt64(v489, v490));
														v495 = and_r(v479, v494);
														v496 = any(&v495);
														if v496 {
															v504 = if5da3d5a5da37f56(cx, fp.wrapping_add(17920), v495, v459, v490);
															v506 = bsl_w(v495, bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v489); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v459);
															v509 = v506;
															break 'b87;
														} else {
															v509 = v459;
															break 'b87;
														}
													}
													v510 = eq64(v434, splat64(0u64 as u64));
													v511 = v510;
													v512 = and_r(v479, v511);
													v514 = add_r(add_r(v48, splat(88u32 as u32)), splat(v458 as u32));
													v517 = ld_u8(base_on(&v512, 0u64.wrapping_add((a3 as u64))), ix_on(v512, v514), 1);
													v520 = and_r(v510, cne_r(v517, splat(0u32 as u32)));
													v521 = v520;
													v522 = and_r(v479, v521);
													v524 = lt64(splat64(1u64 as u64), v489);
													v525 = bic_r(v522, v524);
													v530 = and_r(v520, ge64(v490, mul64(splat64(2u64 as u64), bsl_w(v525, splat64(1u64 as u64), v489))));
													v531 = and_r(v479, v530);
													v532 = bsl_r(v531, splat(if true { u32::MAX } else { 0 }), v460);
													(v499, v500) = (v509, v532);
													break 'b83;
												} else {
													(v499, v500) = (v459, v460);
													break 'b83;
												}
											}
											v501 = bic_r(v470, v88);
											v502 = any(&v501);
											if v502 {
												v534 = v458.wrapping_add(1u32);
												(v457, v458, v459, v460) = (v501, v534, v499, v500);
												continue 'l61;
											} else {
												(v463, v464) = (v499, v500);
												break 'b73;
											}
										} else {
											(v463, v464) = (v459, v460);
											break 'b73;
										}
									} else {
										(v463, v464) = (v459, v460);
										break 'b73;
									}
								}
								v465 = bic_r(v425, v88);
								v466 = any(&v465);
								if v466 {
									'b92: {
										v537 = and_r(v465, v289);
										v538 = any(&v537);
										if v538 {
											'b95: {
												v541 = lt64(v450, splat64(250u64 as u64));
												v543 = and_r(v541, ge64(v434, splat64(250u64 as u64)));
												v544 = v543;
												v545 = bic_r(v537, v544);
												v546 = any(&v545);
												if v546 {
													v560 = i734da80121c0f068(cx, fp.wrapping_add(17920), v545, 8u64, v450);
													v562 = bsl_r(v545, lt64(v560, v434), v543);
													v565 = v562;
													break 'b95;
												} else {
													v565 = v543;
													break 'b95;
												}
											}
											v566 = bsl_r(v537, v565, v122);
											v549 = v566;
											break 'b92;
										} else {
											v549 = v122;
											break 'b92;
										}
									}
									v550 = v549;
									v551 = and_r(v465, v550);
									v552 = bic_r(v465, v550);
									v553 = bsl_r(v551, splat(2u32 as u32), v345);
									v556 = orr_r(ge64(v463, splat64(250u64 as u64)), v464);
									v557 = and_r(v552, v556);
									v558 = bsl_r(v557, splat(1u32 as u32), v553);
									v429 = v558;
									break 'b58;
								} else {
									v429 = v345;
									break 'b58;
								}
							}
						} else {
							v429 = v345;
							break 'b58;
						}
					} else {
						v429 = v345;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words1(v56); stj_u32(v89, v429, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `k0_regex`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43a9b915b3bf0dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v68: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: i64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: i64;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v87: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: u64;
	let mut v122: i64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: i64;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: i64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v188: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v209: u64;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v230: bool;
	let mut v279: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v232: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v269: i64;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: i64;
	let mut v274: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = i943ef61cd2956183(cx, fp.wrapping_add(6656), v2, a0, a4, 30u32);
		v32 = cne_r(v30, splat(4294967295u32 as u32));
		v33 = and_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v36 = a0.wrapping_add(8u64);
			v37 = (((v36 as u64)) as *const u64).read_unaligned();
			v38 = a0.wrapping_add(40u64);
			v39 = (((v36 as u64)) as *const u64).read_unaligned();
			v40 = ibd0ad996606ab094(cx, fp.wrapping_add(7680), v33, v37, v38, v39, v30);
			(v64, v65, v66, v67) = (v33, v40, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v68 = any(&v64);
				if v68 {
					v71 = cne_r(v65, splat(4294967295u32 as u32));
					v72 = and_r(v64, v71);
					v73 = any(&v72);
					if v73 {
						v76 = i6fe53a2d8ab74794(cx, fp.wrapping_add(6656), v72, a0, v65);
						v77 = v76;
						v78 = and_r(v72, v77);
						v80 = ceq_r(v66, splat(0u32 as u32));
						v81 = and_r(v78, v80);
						v82 = bsl_r(v81, v65, v67);
						v84 = bsl_r(v78, add_r(v66, splat(1u32 as u32)), v66);
						if v73 {
							v87 = i96cf57ecfb5f896a(cx, fp.wrapping_add(6656), v72, a0, v30, v65);
							(v64, v65, v66, v67) = (v72, v87, v84, v82);
							continue 'l3;
						} else {
							(v43, v44) = (v84, v82);
							break 'b4;
						}
					} else {
						(v43, v44) = (v66, v67);
						break 'b4;
					}
				} else {
					(v43, v44) = (v66, v67);
					break 'b4;
				}
			}
		} else {
			(v43, v44) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v45 = ne64(a5, splat64((0i64 as i64) as u64));
		v46 = v45;
		v47 = and_r(v2, v46);
		v49 = (((base_on(&v47, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v50 = eq64(a5, splat64(v49 as u64));
		v51 = v50;
		v52 = bic_r(v47, v51);
		v53 = a0.wrapping_add(256u64);
		v54 = (((base_on(&v52, (v53 as u64)) as u64)) as *const i64).read_unaligned();
		v55 = eq64(a5, splat64(v54 as u64));
		v60 = and_r(v45, orr_r(v50, and_r(v55, ceq_r(v43, splat(3u32 as u32)))));
		v61 = and_r(v2, v60);
		v62 = any(&v61);
		if v62 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v61)] as u32));
			(v93, v94) = (v61, 19u32);
			break 'b11;
		} else {
			(v93, v94) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v95 = bic_r(v2, v93);
		v96 = any(&v95);
		if v96 {
			'b19: {
				v98 = ceq_r(v44, splat(4294967295u32 as u32));
				v99 = v98;
				v100 = bic_r(v95, v99);
				v101 = any(&v100);
				if v101 {
					v106 = fla((fp as u64).wrapping_add(3072), 24);
					v107 = i330163f19d7c3bba(cx, fp.wrapping_add(6656), v100, splat64(a0 as u64), v44, v106);
					v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 1])), v98);
					v112 = v109;
					break 'b19;
				} else {
					v112 = v98;
					break 'b19;
				}
			}
			v113 = v112;
			v114 = and_r(v95, v113);
			v115 = bsl_r(v114, splat(4294967295u32 as u32), splat(v94 as u32));
			v116 = orr_r(v93, v114);
			v117 = bic_r(v95, v116);
			v118 = any(&v117);
			if v118 {
				'b24: {
					v120 = and_r(v117, v46);
					v121 = a0.wrapping_add(248u64);
					v122 = (((base_on(&v120, (v121 as u64)) as u64)) as *const i64).read_unaligned();
					v123 = eq64(a5, splat64(v122 as u64));
					v124 = v123;
					v125 = bic_r(v120, v124);
					v126 = (((base_on(&v125, (v53 as u64)) as u64)) as *const i64).read_unaligned();
					v129 = and_r(v45, orr_r(v123, eq64(a5, splat64(v126 as u64))));
					v130 = v129;
					v131 = and_r(v117, v130);
					v132 = any(&v131);
					if v132 {
						v135 = fla((fp as u64).wrapping_add(3072), 24);
						v136 = i2c278239d73312e3(cx, fp.wrapping_add(6656), v131, v135);
						v137 = bsl_r(v131, v136, v129);
						v140 = v137;
						break 'b24;
					} else {
						v140 = v129;
						break 'b24;
					}
				}
				'b27: {
					v141 = v140;
					v142 = and_r(v117, v141);
					v143 = any(&v142);
					if v143 {
						(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v142)] as u32));
						v146 = bsl_r(v142, splat(20u32 as u32), v115);
						v147 = orr_r(v116, v142);
						(v150, v151) = (v147, v146);
						break 'b27;
					} else {
						(v150, v151) = (v116, v115);
						break 'b27;
					}
				}
				v152 = bic_r(v117, v150);
				v153 = any(&v152);
				if v153 {
					v155 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
					v157 = orr_r(v155, eq64(a5, splat64((0i64 as i64) as u64)));
					v158 = v157;
					v159 = bic_r(v152, v158);
					v160 = (((base_on(&v159, (v121 as u64)) as u64)) as *const i64).read_unaligned();
					v161 = ne64(a5, splat64(v160 as u64));
					v162 = v161;
					v163 = and_r(v159, v162);
					v164 = (((base_on(&v163, (v53 as u64)) as u64)) as *const i64).read_unaligned();
					v168 = orr_r(v157, and_r(v161, ne64(a5, splat64(v164 as u64))));
					v169 = and_r(v152, v168);
					v170 = bsl_r(v169, splat(4294967295u32 as u32), v151);
					v171 = orr_r(v150, v169);
					v172 = bic_r(v152, v171);
					v173 = any(&v172);
					if v173 {
						v176 = a0.wrapping_add(8u64);
						v177 = (((v176 as u64)) as *const u64).read_unaligned();
						v178 = a0.wrapping_add(40u64);
						v179 = (((v176 as u64)) as *const u64).read_unaligned();
						v180 = idf346ca9adf335c3(cx, fp.wrapping_add(6656), v172, v177, v178, v179, a2);
						v181 = add_r(a2, splat(1u32 as u32));
						(v184, v185) = (v172, v181);
						'l32: loop {
							'b37: {
								v186 = any(&v184);
								if v186 {
									v191 = clt_r(v185, v180);
									v192 = and_r(v184, v191);
									v193 = any(&v192);
									if v193 {
										'b42: {
											v196 = iac98dd85630c7184(cx, fp.wrapping_add(7680), v192, a0, v185);
											v199 = cne_r(and_r(v196, splat(65535u32 as u32)), splat(42u32 as u32));
											v200 = and_r(v192, v199);
											v201 = bic_r(v192, v200);
											v202 = bic_r(v201, v171);
											v203 = any(&v202);
											if v203 {
												v206 = fla((fp as u64).wrapping_add(3072), 24);
												v207 = fla((fp as u64).wrapping_add(4608), 24);
												v208 = (fp as u64).wrapping_add(4608);
												v209 = (fp as u64).wrapping_add(8192);
												iabf5049b04f59d73(cx, fp.wrapping_add(6656), v202, a0, v185, v208.wrapping_sub(v209));
												v212 = i1b90f176cdf3ac02(cx, fp.wrapping_add(6656), v202, v206, v207);
												v214 = ceq_r(v212, splat(4294967295u32 as u32));
												v215 = and_r(v202, v214);
												v216 = orr_r(v200, v215);
												v217 = bic_r(v202, v216);
												v218 = bic_r(v217, v171);
												v219 = any(&v218);
												if v219 {
													(v227, v228, v229) = (v218, v181, splat(if false { u32::MAX } else { 0 }));
													'l43: loop {
														'b50: {
															v230 = any(&v227);
															if v230 {
																v238 = clt_r(v228, v185);
																v241 = and_r(v238, ceq_r(v229, R([vdupq_n_u32(0); 1])));
																v242 = and_r(v227, v241);
																v243 = any(&v242);
																if v243 {
																	'b55: {
																		v246 = iac98dd85630c7184(cx, fp.wrapping_add(7680), v242, a0, v228);
																		v248 = ceq_r(and_r(v246, splat(65535u32 as u32)), splat(42u32 as u32));
																		v249 = v248;
																		v250 = and_r(v242, v249);
																		v251 = any(&v250);
																		if v251 {
																			v254 = iaa64c152b94178e4(cx, fp.wrapping_add(6656), v250, a0, v228);
																			v255 = iaa64c152b94178e4(cx, fp.wrapping_add(6656), v250, a0, v185);
																			v257 = bsl_r(v250, eq64(v254, v255), v248);
																			v260 = v257;
																			break 'b55;
																		} else {
																			v260 = v248;
																			break 'b55;
																		}
																	}
																	v261 = bsl_r(v242, v260, v229);
																	v262 = bic_r(v242, v171);
																	v263 = any(&v262);
																	if v263 {
																		v265 = add_r(v228, splat(1u32 as u32));
																		(v227, v228, v229) = (v262, v265, v261);
																		continue 'l43;
																	} else {
																		v232 = v261;
																		break 'b50;
																	}
																} else {
																	v232 = v229;
																	break 'b50;
																}
															} else {
																v232 = v229;
																break 'b50;
															}
														}
														v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
														v235 = and_r(v218, v234);
														v236 = any(&v235);
														if v236 {
															v269 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
															v270 = cat_w(a2, R([vdupq_n_u32(0); 1]));
															v271 = sx64(a3);
															v272 = ((-1i64 as i32) as i64);
															v274 = cat_w(add_r(v43, v212), R([vdupq_n_u32(0); 1]));
															i5e350d6714fbcb56(cx, fp.wrapping_add(6656), v235, a1, 2u32, splat64(v269 as u64), v270, v271, splat64(v272 as u64), v274, cat_w(v185, R([vdupq_n_u32(0); 1])));
															break 'b42;
														} else {
															break 'b42;
														}
													}
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										}
										v222 = bic_r(v192, v171);
										v223 = any(&v222);
										if v223 {
											v279 = add_r(v185, splat(1u32 as u32));
											(v184, v185) = (v222, v279);
											continue 'l32;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v188 = bsl_r(v172, splat(4294967295u32 as u32), v170);
							v104 = v188;
							break 'b18;
						}
					} else {
						v104 = v170;
						break 'b18;
					}
				} else {
					v104 = v151;
					break 'b18;
				}
			} else {
				v104 = v115;
				break 'b18;
			}
		} else {
			v104 = splat(v94 as u32);
			break 'b18;
		}
	}
	return v104;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4470a6687064c89(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i146dacbb2c373e3e(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v9 = i164dac5b0040c2a0(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `po_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie475a16d3fb2ed41(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v336: u64;
	let mut v117: R<2>;
	let mut v327: u64;
	let mut v119: R<2>;
	let mut v330: u64;
	let mut v121: R<2>;
	let mut v333: u64;
	let mut v123: R<2>;
	let mut v338: u64;
	let mut v125: R<2>;
	let mut v329: u64;
	let mut v127: R<2>;
	let mut v332: u64;
	let mut v129: R<2>;
	let mut v335: u64;
	let mut v131: R<2>;
	let mut v328: u64;
	let mut v133: R<2>;
	let mut v331: u64;
	let mut v135: R<2>;
	let mut v334: u64;
	let mut v137: R<2>;
	let mut v337: u64;
	let mut v150: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v277: bool;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v279: R<1>;
	let mut v195: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v196: bool;
	let mut v315: u32;
	let mut v318: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v323: R<1>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words1(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ldg_u32_o(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v86, 1, v83, splat(0u32 as u32));
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = (fp as u64).wrapping_add(10240);
			v97 = (fp as u64).wrapping_add(31232);
			ic26f01885808eb6d(cx, fp.wrapping_add(20480), v93, a0, a1, a3, a2, a5, v47, v96.wrapping_sub(v97));
			v101 = ceq_r(v53, splat(4294967295u32 as u32));
			v102 = bic_r(v93, v101);
			v105 = bsl_w(v102, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v53, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v106 = add_r(v49, splat(420u32 as u32));
			v109 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v106), 1);
			v110 = cat_w(v109, R([vdupq_n_u32(0); 1]));
			v112 = eq64(v110, splat64(0u64 as u64));
			v113 = and_r(v93, v112);
			v114 = bsl_w(v113, splat64(1u64 as u64), v110);
			v115 = fla((fp as u64).wrapping_add(14848), 4);
			v336 = (fp as u64).wrapping_add(14848);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v117 = fla((fp as u64).wrapping_add(15104), 4);
			v327 = (fp as u64).wrapping_add(15104);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v119 = fla((fp as u64).wrapping_add(15360), 4);
			v330 = (fp as u64).wrapping_add(15360);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v121 = fla((fp as u64).wrapping_add(15616), 4);
			v333 = (fp as u64).wrapping_add(15616);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v123 = fla((fp as u64).wrapping_add(16128), 4);
			v338 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v125 = fla((fp as u64).wrapping_add(16384), 4);
			v329 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v127 = fla((fp as u64).wrapping_add(16640), 4);
			v332 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v129 = fla((fp as u64).wrapping_add(16896), 4);
			v335 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(17152), 4);
			v328 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(17408), 4);
			v331 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(17664), 4);
			v334 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(17920), 4);
			v337 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				ie0c7f4f9ab9a1f94(cx, fp.wrapping_add(20480), v93, a2, v49, a6, a5);
				v150 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v144 = fla((fp as u64).wrapping_add(10240), 64);
					v145 = i00faa07cb6cd9326(cx, fp.wrapping_add(20480), v93, splat64(a0 as u64), v144, v105, splat(0u32 as u32), v327, v328, splat64(a2 as u64), false, v329);
					v146 = v145;
					v147 = and_r(v93, v146);
					v148 = any(&v147);
					if v148 {
						v178 = i00faa07cb6cd9326(cx, fp.wrapping_add(20480), v147, splat64(a0 as u64), v144, v105, splat(1u32 as u32), v330, v331, splat64(a2 as u64), false, v332);
						v179 = bsl_r(v147, v178, v145);
						v182 = v179;
						break 'b12;
					} else {
						v182 = v145;
						break 'b12;
					}
				}
				'b20: {
					v183 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
					v186 = orr_r(v183, ceq_r(v182, R([vdupq_n_u32(0); 1])));
					v187 = and_r(v93, v186);
					v188 = bic_r(v93, v186);
					v189 = any(&v187);
					if v189 {
						i3b2db4800fbce8f6(cx, fp.wrapping_add(20480), v187, a2, v49);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v187, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v187, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v195 = 3u32;
						break 'b20;
					} else {
						v195 = v32;
						break 'b20;
					}
				}
				v196 = any(&v188);
				if v196 {
					'b30: {
						v198 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r))));
						v199 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
						v200 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r))));
						v201 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
						v202 = clt_r(v198, v200);
						v203 = ceq_r(v198, v200);
						v207 = orr_r(v202, and_r(v203, lt64(v199, v201)));
						v208 = bic_r(v188, v207);
						v209 = bsl_r(v208, splat(0u32 as u32), splat(1u32 as u32));
						v210 = and_r(v188, v207);
						v211 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
						v212 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
						v213 = bsl_w(v208, v212, v211);
						v214 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r))));
						v215 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r))));
						v216 = bsl_r(v208, v215, v214);
						v218 = bsl_r(v188, bsl_r(v208, splat(1u32 as u32), splat(2u32 as u32)), splat(v195 as u32));
						v219 = ceq_r(v69, splat(2u32 as u32));
						v220 = v219;
						v221 = bic_r(v188, v220);
						v222 = any(&v221);
						if v222 {
							v225 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v227 = if5da3d5a5da37f56(cx, fp.wrapping_add(20480), v221, shr64(v225, (16u64 as u32) % 64), v114);
							v229 = bsl_r(v221, ge64(v227, splat64(250u64 as u64)), v219);
							v232 = v229;
							break 'b30;
						} else {
							v232 = v219;
							break 'b30;
						}
					}
					'b33: {
						v233 = v232;
						v234 = and_r(v188, v233);
						v235 = any(&v234);
						if v235 {
							v239 = i4f7e3aa64809d737(cx, fp.wrapping_add(20480), v234, splat64(a0 as u64), v144, v105, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v240 = bsl_r(v234, v239, v232);
							v243 = v240;
							break 'b33;
						} else {
							v243 = v232;
							break 'b33;
						}
					}
					'b36: {
						v244 = v243;
						v245 = and_r(v188, v244);
						v246 = any(&v245);
						if v246 {
							v248 = i00faa07cb6cd9326(cx, fp.wrapping_add(20480), v245, splat64(a0 as u64), v144, v105, splat(2u32 as u32), v333, v334, splat64(a2 as u64), false, v335);
							v249 = bsl_r(v245, v248, v243);
							v252 = v249;
							break 'b36;
						} else {
							v252 = v243;
							break 'b36;
						}
					}
					'b39: {
						v253 = v252;
						v254 = and_r(v188, v253);
						v255 = any(&v254);
						if v255 {
							v257 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r))));
							v258 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v259 = clt_r(v257, v216);
							v260 = ceq_r(v257, v216);
							v264 = bsl_r(v254, orr_r(v259, and_r(v260, lt64(v258, v213))), v252);
							v267 = v264;
							break 'b39;
						} else {
							v267 = v252;
							break 'b39;
						}
					}
					v268 = v267;
					v269 = and_r(v188, v268);
					v270 = bsl_r(v269, splat(2u32 as u32), v209);
					v271 = bsl_r(v269, splat(5u32 as u32), v218);
					v272 = i00faa07cb6cd9326(cx, fp.wrapping_add(20480), v188, splat64(a0 as u64), v144, v105, v270, v336, v337, splat64(a2 as u64), true, v338);
					v150 = v271;
					break 'b8;
				} else {
					v150 = splat(v195 as u32);
					break 'b8;
				}
			}
		}
		v151 = add_r(v49, splat(0u32 as u32));
		v153 = add64(splat64(a2 as u64), cat_w(v151, R([vdupq_n_u32(0); 1])));
		v154 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v151, 1, v93, shr64(v154, (16u64 as u32) % 64));
		v157 = add_r(v49, splat(8u32 as u32));
		v159 = add64(splat64(a2 as u64), cat_w(v157, R([vdupq_n_u32(0); 1])));
		v160 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v157, 1, v93, shr64(v160, (16u64 as u32) % 64));
		v163 = add_r(v49, splat(16u32 as u32));
		v165 = add64(splat64(a2 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v163); stj_u32(v93, v150, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v167 = add_r(v49, splat(20u32 as u32));
		v169 = add64(splat64(a2 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
		v170 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r))));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v167, 1, v93, v170);
		v172 = add_r(v47, splat(44u32 as u32));
		v174 = add64(splat64(a1 as u64), cat_w(v172, R([vdupq_n_u32(0); 1])));
		v175 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v172), 1);
		v176 = add_r(v47, splat(48u32 as u32));
		(v274, v275, v276) = (v93, 0u32, v176);
		'l11: loop {
			'b19: {
				v277 = any(&v274);
				if v277 {
					v292 = add_r(v47, splat(24u32 as u32));
					v295 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v274, v292), 1);
					v297 = clt_r(splat(v275 as u32), v295);
					v298 = and_r(v274, v297);
					v299 = any(&v298);
					if v299 {
						v302 = add_r(v276, splat(8u32 as u32));
						v305 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v298, v302), 1);
						v310 = bsl_r(v298, add_r(v276, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v305)))), v276);
						v311 = bic_r(v298, v92);
						v312 = any(&v311);
						if v312 {
							v315 = v275.wrapping_add(1u32);
							(v274, v275, v276) = (v311, v315, v310);
							continue 'l11;
						} else {
							v279 = v310;
							break 'b19;
						}
					} else {
						v279 = v276;
						break 'b19;
					}
				} else {
					v279 = v276;
					break 'b19;
				}
			}
			'b27: {
				v280 = add_r(v279, splat(12u32 as u32));
				v282 = add64(splat64(a1 as u64), cat_w(v280, R([vdupq_n_u32(0); 1])));
				v283 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v280), 1);
				v284 = and_r(v283, splat(16777216u32 as u32));
				v285 = add_r(v49, splat(24u32 as u32));
				v286 = i3363faa557b19db4(cx, fp.wrapping_add(20480), v93, a0, a1, v61, v65, v47, a2, v285, true);
				v288 = cne_r(v286, splat(0u32 as u32));
				v289 = and_r(v93, v288);
				v290 = any(&v289);
				if v290 {
					v318 = i3363faa557b19db4(cx, fp.wrapping_add(20480), v289, a0, a1, v61, v65, v47, a2, v285, false);
					{ let i = words1(v163); stj_u32(v289, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words1(v172); stj_u32(v93, v175, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v323 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v280), 1);
			{ let i = words1(v280); stj_u32(v93, orr_r(v323, v284), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4896b78e04c89e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v61: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i1134e30e0bc4595c(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v6, v13);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v39, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = ibe49e441a01edb89(cx, fp.wrapping_add(2560), v1, a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v39, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v39, v40);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v61 = (v38.wrapping_add(1u32) & v33);
					if v55 {
						(v38, v39, v40) = (v61, v52, v53);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4a55001e14a5ff7(cx: Cx) {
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
	i918aa6c2e6972413(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4e57059ef5c0adf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words1(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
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
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										i9034cff5125b3161(cx, fp.wrapping_add(2048), v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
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
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie55273ca78e0e935(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v26: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 368);
			v18 = fla((fp as u64).wrapping_add(19968), 368);
			v19 = (fp as u64).wrapping_add(19968);
			v20 = (fp as u64).wrapping_add(63488);
			i5ef533751258b67e(cx, fp.wrapping_add(32768), v0, a0, v13, 0u32, a1, 1u32, a2, v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v24 = i8a923691a5fd8c2f(cx, fp.wrapping_add(32768), v0, v17);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = i7b6ab567f35de9c7(cx, fp.wrapping_add(32768), v35, a0, splat(v13 as u32), v29, splat(2u32 as u32));
							v40 = eq64(v39, splat64(a3 as u64));
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i7b6ab567f35de9c7(cx, fp.wrapping_add(32768), v42, a0, splat(v13 as u32), v29, splat(3u32 as u32));
								v48 = bsl_r(v42, eq64(v46, splat64(a4 as u64)), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = i8a923691a5fd8c2f(cx, fp.wrapping_add(32768), v35, v17);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie59337736035174e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i3da52405010071fc(cx, fp.wrapping_add(9216), v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i3da52405010071fc(cx, fp.wrapping_add(15872), v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i3da52405010071fc(cx, fp.wrapping_add(9216), v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `runs_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5fac9542b670dbe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = ie250cbed1a946b99(cx, fp.wrapping_add(2048), v15, a0, a1, v16);
				v20 = ie250cbed1a946b99(cx, fp.wrapping_add(2048), v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie60af194b9ffa463(cx: Cx) {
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
	ibffd9ee5ba4087ef(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie62fb15054101943(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	'b3: {
		v0 = k;
		v15 = mul_r(splat(8u32 as u32), a2);
		v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v23 = idc409084c52b5dc6(cx, fp.wrapping_add(23552), v0, a0, (lo::<1, 2>(v21)));
		v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v37 = idc409084c52b5dc6(cx, fp.wrapping_add(23552), v0, a0, (lo::<1, 2>(v35)));
		v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v57 = idc409084c52b5dc6(cx, fp.wrapping_add(23552), v0, a0, (lo::<1, 2>(v55)));
		v58 = (l64(v23)[first(&v0) & 7] as u64);
		v60 = eq64(v23, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v37)[first(&v0) & 7] as u64);
		v64 = eq64(v37, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v57)[first(&v0) & 7] as u64);
		v69 = eq64(v57, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a3)[first(&v0) & 7] as u64);
		v74 = eq64(a3, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6656);
			v80 = (fp as u64).wrapping_add(31232);
			ic249f95f2734defd(cx, fp.wrapping_add(23552), v0, v23, v29, v37, v43, v49, v57, a3, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6656);
			v85 = (fp as u64).wrapping_add(31232);
			ieaab7c22f4231139(cx, fp.wrapping_add(23552), v0, v58, v29, v62, v43, v49, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v0, a4, |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v91 = fla((fp as u64).wrapping_add(6656), 176);
	v92 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 176);
	return ;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie63baa027d6a45fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u64) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<2>;
	'b3: {
		v0 = k;
		v14 = mul_r(splat(8u32 as u32), a3);
		v20 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v22 = idc409084c52b5dc6(cx, fp.wrapping_add(17920), v0, a0, (lo::<1, 2>(v20)));
		v28 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v34 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v36 = idc409084c52b5dc6(cx, fp.wrapping_add(17920), v0, a0, (lo::<1, 2>(v34)));
		v42 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v48 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v54 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v56 = idc409084c52b5dc6(cx, fp.wrapping_add(17920), v0, a0, (lo::<1, 2>(v54)));
		v57 = fla((fp as u64).wrapping_add(6400), 176);
		v58 = (l64(v22)[first(&v0) & 7] as u64);
		v60 = eq64(v22, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v36)[first(&v0) & 7] as u64);
		v64 = eq64(v36, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v56)[first(&v0) & 7] as u64);
		v69 = eq64(v56, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a2)[first(&v0) & 7] as u64);
		v74 = eq64(a2, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6400);
			v80 = (fp as u64).wrapping_add(25600);
			ic249f95f2734defd(cx, fp.wrapping_add(17920), v0, v22, v28, v36, v42, v48, v56, a2, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6400);
			v85 = (fp as u64).wrapping_add(25600);
			ieaab7c22f4231139(cx, fp.wrapping_add(17920), v0, v58, v28, v62, v42, v48, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 176);
	return ;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie68829037bd3f200(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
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
					v41 = i81a3d1151d1619b8(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = i02d86fa48db2ddff(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i6ac374be3881b8d4(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

