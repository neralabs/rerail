//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `pl_fold`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia4cfdb445a1defa6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v54: R<2>;
	let mut v56: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v149: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v169: R<4>;
	let mut v305: bool;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v203: R<4>;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v326: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v219: bool;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v334: u32;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v221: R<2>;
	let mut v300: u32;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v589: u64;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v363: R<2>;
	let mut v255: u32;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<4>;
	let mut v263: u32;
	let mut v366: R<4>;
	let mut v590: u64;
	let mut v367: R<4>;
	let mut v591: u64;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v364: bool;
	let mut v267: u32;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v275: R<4>;
	let mut v385: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v447: R<2>;
	let mut v276: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v390: bool;
	let mut v449: R<2>;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<4>;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v477: R<4>;
	let mut v478: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v392: R<2>;
	let mut v479: bool;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v424: R<2>;
	let mut v425: u32;
	let mut v426: R<4>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v527: R<4>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v567: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: u32;
	let mut v578: R<4>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v436: R<2>;
	let mut v584: R<2>;
	v10 = k;
	v54 = add_r(splat(336u32 as u32), mul_r(splat(4488u32 as u32), a4));
	v56 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v58 = add_r(splat(v56 as u32), mul_r(splat(4u32 as u32), a4));
	v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v58), 1);
	v62 = add_r(v54, splat(416u32 as u32));
	v64 = add64(splat64(a3 as u64), cat_w(v62, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v62); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v66 = add_r(v61, splat(16u32 as u32));
	v69 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v66), 1);
	v70 = add_r(v61, splat(20u32 as u32));
	v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v70), 1);
	v74 = add_r(v61, splat(36u32 as u32));
	v77 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v74), 1);
	v78 = add_r(v61, splat(24u32 as u32));
	v81 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v78), 1);
	v82 = ceq_r(v73, splat(0u32 as u32));
	v84 = orr_r(v82, ceq_r(v73, splat(5u32 as u32)));
	v86 = orr_r(v84, ceq_r(v73, splat(6u32 as u32)));
	v88 = orr_r(v86, ceq_r(v73, splat(10u32 as u32)));
	v91 = ceq_r(orr_r(v88, ceq_r(v73, splat(11u32 as u32))), R([vdupq_n_u32(0); 2]));
	v93 = and_r(v91, cne_r(v73, splat(7u32 as u32)));
	v96 = ceq_r(and_r(v93, cne_r(v73, splat(9u32 as u32))), R([vdupq_n_u32(0); 2]));
	v97 = v96;
	v98 = bic_r(v10, v97);
	v101 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v77)), splat(12u32 as u32));
	v104 = ldg_u32_o(base_on(&v98, 0u64.wrapping_add((a1 as u64))), ix_on(v98, v101), 1);
	v107 = orr_r(v96, cne_r(v104, splat(0u32 as u32)));
	v108 = and_r(v10, v107);
	v109 = bic_r(v10, v108);
	v110 = any(&v109);
	if v110 {
		v112 = fla((fp as u64).wrapping_add(9472), 128);
		v113 = (fp as u64).wrapping_add(9472);
		v114 = (fp as u64).wrapping_add(34304);
		i606195a22ee9dd0b(cx, fp.wrapping_add(22016), v109, a0, a1, a2, a3, a4, v61, v113.wrapping_sub(v114));
		v118 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 128);
		v120 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v122 = ceq_r(v120, splat(0u32 as u32));
		v123 = and_r(v109, v122);
		v124 = orr_r(v108, v123);
		v125 = bic_r(v109, v124);
		v126 = any(&v125);
		if v126 {
			v129 = add_r(v54, splat(424u32 as u32));
			v130 = add_r(v129, splat(0u32 as u32));
			v133 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v125, v130), 1);
			v135 = ne64(cat_w(v133, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
			v136 = add_r(v129, splat(4u32 as u32));
			v139 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v125, v136), 1);
			v140 = add_r(v61, splat(48u32 as u32));
			(v143, v144, v145, v146) = (v125, 0u32, splat64(0u64 as u64), v140);
			'l5: loop {
				'b10: {
					v147 = any(&v143);
					if v147 {
						v151 = clt_r(splat(v144 as u32), v81);
						v152 = (v144 < 64u32);
						v154 = and_r(v151, splat(if v152 { u32::MAX } else { 0 }));
						v155 = and_r(v143, v154);
						v156 = any(&v155);
						if v156 {
							'b14: {
								if v152 {
									v161 = 4u32.wrapping_mul(v144);
									v162 = add_r(v129, splat(v161 as u32));
									v165 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v155, v162), 1);
									v166 = cat_w(v165, R([vdupq_n_u32(0); 2]));
									v169 = v166;
									break 'b14;
								} else {
									v169 = splat64(0u64 as u64);
									break 'b14;
								}
							}
							'b23: {
								v170 = add_r(v54, splat(680u32 as u32));
								v171 = 4u32.wrapping_mul(v144);
								v172 = add_r(v170, splat(v171 as u32));
								v175 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v155, v172), 1);
								v176 = cat_w(v175, R([vdupq_n_u32(0); 2]));
								v178 = lt64(splat64(0u64 as u64), v169);
								v179 = and_r(v155, v178);
								v180 = any(&v179);
								if v180 {
									v183 = add64(v145, add64(v169, v176));
									v185 = lt64(v183, v145);
									v186 = bic_r(v179, v185);
									v188 = bsl_w(v179, bsl_w(v186, v183, splat64(18446744073709551615u64 as u64)), v145);
									v189 = add_r(v146, splat(16u32 as u32));
									v192 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v179, v189), 1);
									v194 = sx64(v192);
									v195 = add_r(v146, splat(20u32 as u32));
									v198 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v179, v195), 1);
									v200 = sx64(v198);
									(v216, v217, v218) = (v179, 0u32, splat(4294967295u32 as u32));
									'l22: loop {
										'b35: {
											v219 = any(&v216);
											if v219 {
												v228 = clt_r(splat(v217 as u32), v118);
												v231 = and_r(v228, ceq_r(v218, splat(4294967295u32 as u32)));
												v232 = and_r(v216, v231);
												v233 = any(&v232);
												if v233 {
													v236 = add64(v112, splat64(72u64 as u64));
													v237 = i65ed8f504013bd8e(cx, fp.wrapping_add(22016), v232, splat64(a0 as u64), v112, splat(v217 as u32));
													v238 = fla((fp as u64).wrapping_add(20480), 8);
													v239 = fla((fp as u64).wrapping_add(20736), 4);
													v589 = (fp as u64).wrapping_add(20736);
													id1320542cd7c14c7(cx, fp.wrapping_add(22016), v232, splat64(a0 as u64), splat64(a1 as u64), v236, v237, v238, v589);
													v241 = ld64n((fp as u64).wrapping_add(20480) as u64);
													v242 = eq64(v241, v194);
													v243 = v242;
													v244 = and_r(v232, v243);
													v245 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v248 = and_r(v242, eq64(v245, v200));
													v249 = and_r(v232, v248);
													v250 = bsl_r(v249, splat(v217 as u32), v218);
													v251 = bic_r(v232, v124);
													v252 = any(&v251);
													if v252 {
														v255 = v217.wrapping_add(1u32);
														(v216, v217, v218) = (v251, v255, v250);
														continue 'l22;
													} else {
														v221 = v250;
														break 'b35;
													}
												} else {
													v221 = v218;
													break 'b35;
												}
											} else {
												v221 = v218;
												break 'b35;
											}
										}
										v222 = bic_r(v179, v124);
										v224 = cne_r(v221, splat(4294967295u32 as u32));
										v225 = and_r(v222, v224);
										v226 = any(&v225);
										if v226 {
											'b50: {
												v258 = add_r(v54, splat(936u32 as u32));
												v260 = add_r(v258, mul_r(splat(8u32 as u32), v221));
												v262 = add64(splat64(a3 as u64), cat_w(v260, R([vdupq_n_u32(0); 2])));
												v263 = v144.wrapping_add(1u32);
												if ((v263 < 64u32)) {
													v267 = 4u32.wrapping_mul(v263);
													v268 = add_r(v129, splat(v267 as u32));
													v271 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v225, v268), 1);
													v272 = cat_w(v271, R([vdupq_n_u32(0); 2]));
													v275 = v272;
													break 'b50;
												} else {
													v275 = splat64(0u64 as u64);
													break 'b50;
												}
											}
											v276 = i90f163f0eccc893d(cx, fp.wrapping_add(22016), v225, v275, 65536u64);
											{ let i = words2(v260); stj_u64(v225, ({ let w0 = l64(v276); let w1 = l64(v169); let mut _o = [0u64; 8]; let mut _m = bits(&v225); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v279 = add_r(v54, splat(1448u32 as u32));
											v281 = add_r(v279, mul_r(splat(4u32 as u32), v221));
											v283 = add64(splat64(a3 as u64), cat_w(v281, R([vdupq_n_u32(0); 2])));
											v284 = add_r(v146, splat(28u32 as u32));
											v287 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v225, v284), 1);
											v288 = add_r(v146, splat(12u32 as u32));
											v291 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v225, v288), 1);
											v294 = cne_r(and_r(v291, splat(234881024u32 as u32)), splat(0u32 as u32));
											v295 = bic_r(v225, v294);
											{ let i = words2(v281); stj_u32(v225, orr_r(v287, bsl_r(v295, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v203 = v188;
											break 'b23;
										} else {
											v203 = v188;
											break 'b23;
										}
									}
								} else {
									v203 = v145;
									break 'b23;
								}
							}
							v204 = add_r(v146, splat(8u32 as u32));
							v207 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v155, v204), 1);
							v212 = bsl_r(v155, add_r(v146, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v207)))), v146);
							v213 = bic_r(v155, v124);
							v214 = any(&v213);
							if v214 {
								v300 = v144.wrapping_add(1u32);
								(v143, v144, v145, v146) = (v213, v300, v203, v212);
								continue 'l5;
							} else {
								v149 = v203;
								break 'b10;
							}
						} else {
							v149 = v145;
							break 'b10;
						}
					} else {
						v149 = v145;
						break 'b10;
					}
				}
				(v303, v304) = (v125, 0u32);
				'l13: loop {
					'b21: {
						v305 = any(&v303);
						if v305 {
							v312 = clt_r(splat(v304 as u32), add_r(v81, splat(1u32 as u32)));
							v315 = and_r(v312, splat(if ((v304 < 64u32)) { u32::MAX } else { 0 }));
							v316 = and_r(v303, v315);
							v317 = any(&v316);
							if v317 {
								v320 = 4u32.wrapping_mul(v304);
								v321 = add_r(v129, splat(v320 as u32));
								{ let i = words2(v321); stj_u32(v316, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v326 = add_r(add_r(v54, splat(680u32 as u32)), splat(v320 as u32));
								{ let i = words2(v326); stj_u32(v316, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v330 = bic_r(v316, v124);
								v331 = any(&v330);
								if v331 {
									v334 = v304.wrapping_add(1u32);
									(v303, v304) = (v330, v334);
									continue 'l13;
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
					'b32: {
						v307 = v135;
						v308 = and_r(v125, v307);
						v309 = any(&v308);
						if v309 {
							v337 = add_r(v54, splat(420u32 as u32));
							stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v337, 1, v308, v139);
							v341 = add_r(v54, splat(408u32 as u32));
							stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v341, 1, v308, v149);
							break 'b32;
						} else {
							break 'b32;
						}
					}
					'b44: {
						v347 = add_r(v54, splat(16u32 as u32));
						v350 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v125, v347), 1);
						v352 = ceq_r(v350, splat(0u32 as u32));
						v353 = and_r(v125, v352);
						v354 = bic_r(v125, v352);
						v355 = any(&v353);
						if v355 {
							'b47: {
								v358 = cne_r(v69, splat(4294967295u32 as u32));
								v359 = and_r(v353, v358);
								v360 = any(&v359);
								if v360 {
									v366 = fla((fp as u64).wrapping_add(19456), 4);
									v590 = (fp as u64).wrapping_add(19456);
									v367 = fla((fp as u64).wrapping_add(19712), 4);
									v591 = (fp as u64).wrapping_add(19712);
									v368 = id5c8f1fb1d342935(cx, fp.wrapping_add(22016), v359, splat64(a0 as u64), v112, v69, v590, v591);
									v369 = cne_r(v368, splat(4294967295u32 as u32));
									v370 = v369;
									v371 = and_r(v359, v370);
									v372 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v374 = and_r(v369, cne_r(v372, splat(4294967295u32 as u32)));
									v375 = v374;
									v376 = and_r(v359, v375);
									v377 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v378 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v381 = bsl_r(v359, and_r(v374, cne_r(v377, v378)), splat(if false { u32::MAX } else { 0 }));
									v384 = v381;
									break 'b47;
								} else {
									v384 = splat(if false { u32::MAX } else { 0 });
									break 'b47;
								}
							}
							v385 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v353, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							(v388, v389) = (v353, v384);
							'l51: loop {
								'b62: {
									v390 = any(&v388);
									if v390 {
										v398 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v399 = clt_r(v398, v118);
										v402 = and_r(v399, ceq_r(v389, R([vdupq_n_u32(0); 2])));
										v403 = and_r(v388, v402);
										v404 = any(&v403);
										if v404 {
											'b70: {
												v407 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v408 = cne_r(v407, v69);
												v409 = v408;
												v410 = and_r(v403, v409);
												v411 = any(&v410);
												if v411 {
													v414 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v415 = ifb1bb7b2351f4d7a(cx, fp.wrapping_add(22016), v410, splat64(a0 as u64), v112, v414);
													v416 = bsl_r(v410, v415, v408);
													v419 = v416;
													break 'b70;
												} else {
													v419 = v408;
													break 'b70;
												}
											}
											'b82: {
												v420 = v419;
												v421 = and_r(v403, v420);
												v422 = any(&v421);
												if v422 {
													v424 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v425 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v421) as u64 * 4)) as *const u32).read_unaligned();
													v426 = i4aed1689f20e3ba0(cx, fp.wrapping_add(22016), v421, splat64(a0 as u64), v112, v425);
													v428 = bsl_r(v421, lt64(splat64(0u64 as u64), v426), v419);
													v431 = v428;
													break 'b82;
												} else {
													v431 = v419;
													break 'b82;
												}
											}
											v432 = bsl_r(v403, v431, v389);
											v433 = bic_r(v403, v124);
											v434 = any(&v433);
											if v434 {
												v436 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												{ let v = add_r(v436, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v433, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												(v388, v389) = (v433, v432);
												continue 'l51;
											} else {
												v392 = v432;
												break 'b62;
											}
										} else {
											v392 = v389;
											break 'b62;
										}
									} else {
										v392 = v389;
										break 'b62;
									}
								}
								v393 = bic_r(v353, v124);
								v394 = v392;
								v395 = and_r(v393, v394);
								v396 = bsl_r(v395, splat(1u32 as u32), splat(0u32 as u32));
								v363 = v396;
								break 'b44;
							}
						} else {
							v363 = splat(0u32 as u32);
							break 'b44;
						}
					}
					'b54: {
						v364 = any(&v354);
						if v364 {
							v442 = cne_r(v350, splat(4u32 as u32));
							v443 = and_r(v354, v442);
							v444 = any(&v443);
							if v444 {
								v449 = add_r(v54, splat(408u32 as u32));
								v452 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v443, v449), 1);
								v453 = add_r(v54, splat(0u32 as u32));
								v456 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v443, v453), 1);
								v457 = v456;
								v458 = add_r(v54, splat(420u32 as u32));
								v461 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v443, v458), 1);
								v462 = cat_w(v461, R([vdupq_n_u32(0); 2]));
								v463 = v457;
								v465 = lt64(splat64(1u64 as u64), v462);
								v466 = bic_r(v443, v465);
								v468 = icbb9f74aa9893f90(cx, fp.wrapping_add(22016), v443, v463, bsl_w(v466, splat64(1u64 as u64), v462));
								v470 = lt64(splat64(1u64 as u64), v452);
								v471 = bic_r(v443, v470);
								v472 = bsl_w(v471, splat64(1u64 as u64), v452);
								(v475, v476, v477, v478) = (v443, 0u32, v472, splat(if false { u32::MAX } else { 0 }));
								'l57: loop {
									'b69: {
										v479 = any(&v475);
										if v479 {
											v487 = clt_r(splat(v476 as u32), v118);
											v488 = and_r(v475, v487);
											v489 = any(&v488);
											if v489 {
												'b79: {
													v492 = ifb1bb7b2351f4d7a(cx, fp.wrapping_add(22016), v488, splat64(a0 as u64), v112, splat(v476 as u32));
													v494 = ceq_r(v492, R([vdupq_n_u32(0); 2]));
													v495 = and_r(v488, v494);
													v496 = bic_r(v488, v495);
													v497 = bic_r(v496, v124);
													v498 = any(&v497);
													if v498 {
														'b83: {
															v501 = add_r(v54, splat(152u32 as u32));
															v502 = 4u32.wrapping_mul(v476);
															v503 = add_r(v501, splat(v502 as u32));
															v506 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v497, v503), 1);
															v507 = cat_w(v506, R([vdupq_n_u32(0); 2]));
															v508 = i4aed1689f20e3ba0(cx, fp.wrapping_add(22016), v497, splat64(a0 as u64), v112, v476);
															v509 = lt64(splat64(0u64 as u64), v507);
															v512 = and_r(v509, lt64(v507, v508));
															v513 = and_r(v497, v512);
															v514 = any(&v513);
															if v514 {
																v522 = icbb9f74aa9893f90(cx, fp.wrapping_add(22016), v513, v477, v508);
																v524 = bsl_w(v513, ({ let w0 = l64(v522); let w1 = l64(v507); let mut _o = [0u64; 8]; let mut _m = bits(&v513); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v477);
																v527 = v524;
																break 'b83;
															} else {
																v527 = v477;
																break 'b83;
															}
														}
														v528 = eq64(v452, splat64(0u64 as u64));
														v529 = v528;
														v530 = and_r(v497, v529);
														v532 = add_r(add_r(v54, splat(88u32 as u32)), splat(v476 as u32));
														v535 = ld_u8(base_on(&v530, 0u64.wrapping_add((a3 as u64))), ix_on(v530, v532), 1);
														v538 = and_r(v528, cne_r(v535, splat(0u32 as u32)));
														v539 = v538;
														v540 = and_r(v497, v539);
														v542 = lt64(splat64(1u64 as u64), v507);
														v543 = bic_r(v540, v542);
														v548 = and_r(v538, ge64(v508, mul64(splat64(2u64 as u64), bsl_w(v543, splat64(1u64 as u64), v507))));
														v549 = and_r(v497, v548);
														v550 = bsl_r(v549, splat(if true { u32::MAX } else { 0 }), v478);
														(v517, v518) = (v527, v550);
														break 'b79;
													} else {
														(v517, v518) = (v477, v478);
														break 'b79;
													}
												}
												v519 = bic_r(v488, v124);
												v520 = any(&v519);
												if v520 {
													v552 = v476.wrapping_add(1u32);
													(v475, v476, v477, v478) = (v519, v552, v517, v518);
													continue 'l57;
												} else {
													(v481, v482) = (v517, v518);
													break 'b69;
												}
											} else {
												(v481, v482) = (v477, v478);
												break 'b69;
											}
										} else {
											(v481, v482) = (v477, v478);
											break 'b69;
										}
									}
									v483 = bic_r(v443, v124);
									v484 = any(&v483);
									if v484 {
										'b88: {
											v555 = and_r(v483, v307);
											v556 = any(&v555);
											if v556 {
												'b91: {
													v559 = lt64(v468, splat64(250u64 as u64));
													v561 = and_r(v559, ge64(v452, splat64(250u64 as u64)));
													v562 = v561;
													v563 = bic_r(v555, v562);
													v564 = any(&v563);
													if v564 {
														v578 = i26f23aa5dd57dc3d(cx, fp.wrapping_add(22016), v563, 8u64, v468);
														v580 = bsl_r(v563, lt64(v578, v452), v561);
														v583 = v580;
														break 'b91;
													} else {
														v583 = v561;
														break 'b91;
													}
												}
												v584 = bsl_r(v555, v583, v135);
												v567 = v584;
												break 'b88;
											} else {
												v567 = v135;
												break 'b88;
											}
										}
										v568 = v567;
										v569 = and_r(v483, v568);
										v570 = bic_r(v483, v568);
										v571 = bsl_r(v569, splat(2u32 as u32), v363);
										v574 = orr_r(ge64(v481, splat64(250u64 as u64)), v482);
										v575 = and_r(v570, v574);
										v576 = bsl_r(v575, splat(1u32 as u32), v571);
										v447 = v576;
										break 'b54;
									} else {
										v447 = v363;
										break 'b54;
									}
								}
							} else {
								v447 = v363;
								break 'b54;
							}
						} else {
							v447 = v363;
							break 'b54;
						}
					}
					if v126 {
						{ let i = words2(v62); stj_u32(v125, v447, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						return ;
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
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia502cdc949429087(cx: Cx) {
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
	ie47b84a8865ca507(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia509c897e0c5f48b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia5804d59e3278fa9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v37: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i0002d4a6b5b78774(cx, fp.wrapping_add(10752), v1, a0, a1, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = splat64(v35 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `phase_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia5df346547c21f2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v13: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v321: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v319: u64;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v275: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: u64;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v321 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v321 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v98, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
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
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v319 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words2(v42)[first(&v13) & 7] as u32);
		v79 = (words2(v77)[first(&v13) & 7] as u32);
		v80 = (words2(v48)[first(&v13) & 7] as u32);
		v81 = idb20029262cbd326(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v319, v78, v79, v80);
		v82 = (words2(v45)[first(&v13) & 7] as u32);
		v83 = i117f90a206383bcb(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v13) & 7] as u32);
		v85 = i117f90a206383bcb(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							v146 = (fp as u64).wrapping_add(20480);
							v147 = (fp as u64).wrapping_add(32256);
							i7cfd740552a3f27f(cx, fp.wrapping_add(23552), v126, a0, v130, v146.wrapping_sub(v147));
							break 'b16;
						} else {
							v151 = (fp as u64).wrapping_add(20480);
							v152 = (fp as u64).wrapping_add(32256);
							i24fd5690fc2e3f96(cx, fp.wrapping_add(23552), v126, v132, v130, v151.wrapping_sub(v152));
							break 'b16;
						}
					}
					v157 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v158 = lda_u32(v122, v126);
					v159 = lda_u32(v122, v126);
					v160 = i3156f28262064e8b(cx, fp.wrapping_add(23552), v126, a0, v159);
					v162 = lda_u64_o(add64(v160, splat64(336u64 as u64)), v126);
					v163 = lo::<2, 4>(v162);
					v164 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v126, v157);
					v168 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v168, 1, v126, v158);
					v172 = add_r(v81, splat(144u32 as u32));
					v174 = add64(splat64(a2 as u64), cat_w(v172, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v172, 1, v126, cat_w(v163, R([vdupq_n_u32(0); 2])));
					v177 = add_r(v81, splat(4u32 as u32));
					v179 = add64(splat64(a2 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
					v180 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v177), 1);
					{ let i = words2(v177); stj_u32(v126, orr_r(v180, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 20);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					v184 = (fp as u64).wrapping_add(17920);
					v185 = (fp as u64).wrapping_add(33280);
					i37c2d5f43ea20e27(cx, fp.wrapping_add(23552), v93, a0, v184.wrapping_sub(v185));
					break 'b19;
				} else {
					v189 = (fp as u64).wrapping_add(17920);
					v190 = (fp as u64).wrapping_add(33280);
					icbc0058ac61f02f4(cx, fp.wrapping_add(23552), v93, v140, v189.wrapping_sub(v190));
					break 'b19;
				}
			}
			'b22: {
				v194 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 20);
				v195 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 20)) as *const u32).read_unaligned();
				v196 = i5f4c8eab6e0769e4(cx, fp.wrapping_add(23552), v93, a2, a5, 1u32, v81, v195, true);
				v197 = ceq_r(v196, R([vdupq_n_u32(0); 2]));
				v198 = v197;
				v199 = bic_r(v93, v198);
				v200 = any(&v199);
				if v200 {
					v202 = i5f4c8eab6e0769e4(cx, fp.wrapping_add(23552), v199, a2, a5, 1u32, v83, 0u32, false);
					v204 = bsl_r(v199, ceq_r(v202, R([vdupq_n_u32(0); 2])), v197);
					v207 = v204;
					break 'b22;
				} else {
					v207 = v197;
					break 'b22;
				}
			}
			'b25: {
				v208 = v207;
				v209 = bic_r(v93, v208);
				v210 = any(&v209);
				if v210 {
					v212 = i5f4c8eab6e0769e4(cx, fp.wrapping_add(23552), v209, a2, a5, 1u32, v85, 0u32, false);
					v214 = bsl_r(v209, ceq_r(v212, R([vdupq_n_u32(0); 2])), v207);
					v217 = v214;
					break 'b25;
				} else {
					v217 = v207;
					break 'b25;
				}
			}
			v218 = v217;
			v219 = and_r(v93, v218);
			v220 = orr_r(v92, v219);
			v221 = bic_r(v93, v220);
			v222 = any(&v221);
			if v222 {
				'b30: {
					v224 = lda_u64(v39, v221);
					v226 = lda_u32_o(add64(v224, splat64(12u64 as u64)), v221);
					v227 = cne_r(v226, splat(0u32 as u32));
					v228 = ceq_r(v227, R([vdupq_n_u32(0); 2]));
					v229 = v228;
					v230 = and_r(v221, v229);
					v231 = any(&v230);
					if v231 {
						v234 = (words2(v48)[first(&v230) & 7] as u32);
						v235 = i23df016022e0e663(cx, fp.wrapping_add(23552), v230, a2, a5, 1u32, v81, v234);
						v237 = bsl_r(v230, ceq_r(v235, R([vdupq_n_u32(0); 2])), v228);
						v240 = v237;
						break 'b30;
					} else {
						v240 = v228;
						break 'b30;
					}
				}
				'b33: {
					v241 = v240;
					v242 = bic_r(v221, v241);
					v243 = any(&v242);
					if v243 {
						v245 = (words2(v49)[first(&v242) & 7] as u32);
						v246 = i23df016022e0e663(cx, fp.wrapping_add(23552), v242, a2, a5, 1u32, v85, v245);
						v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
						v251 = v248;
						break 'b33;
					} else {
						v251 = v240;
						break 'b33;
					}
				}
				v252 = v251;
				v253 = and_r(v221, v252);
				v254 = orr_r(v220, v253);
				v255 = bic_r(v221, v254);
				v256 = any(&v255);
				if v256 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v264 = a2.wrapping_add(336u64);
						(((v264 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v267 = a2.wrapping_add(344u64);
						(((v267 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v270 = a2.wrapping_add(352u64);
						(((v270 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						if v256 {
							v275 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v275 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v256 {
									v286 = v275.wrapping_add(4u32);
									if v256 {
										if ((v286 < 432u32)) {
											v275 = v286;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v280 = v227;
						v281 = and_r(v255, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words2(v48)[first(&v281) & 7] as u32);
							v295 = i470f204cc60a37c6(cx, fp.wrapping_add(23552), v281, a0, a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v254, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 2])))[last(&v300)] as u64));
								v304 = v299;
								break 'b48;
							} else {
								v304 = v299;
								break 'b48;
							}
						} else {
							v304 = v254;
							break 'b48;
						}
					}
					v305 = bic_r(v255, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v305);
						v316 = i76d19a73e3c2516c(cx, fp.wrapping_add(23552), v305, a5, a4, cat_w(v314, R([vdupq_n_u32(0); 2])));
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

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia5f275ac37aff137(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i0dc9021c4166287f(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `chg_build`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia631b9c0f6563cac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) {
	let mut v0: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v36: u32;
	let mut v38: bool;
	let mut v41: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v62: bool;
	let mut v68: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v100: u32;
	let mut v108: u32;
	let mut v112: u32;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v135: u32;
	let mut v140: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: bool;
	let mut v130: bool;
	let mut v183: u32;
	let mut v189: u32;
	let mut v190: bool;
	let mut v193: bool;
	let mut v308: u32;
	let mut v164: u32;
	let mut v169: u32;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v179: u32;
	let mut v197: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v206: u32;
	let mut v207: bool;
	let mut v226: u32;
	let mut v234: u32;
	let mut v237: u64;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v254: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: u32;
	let mut v260: u32;
	let mut v261: u32;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v273: u32;
	let mut v274: u32;
	let mut v279: u64;
	let mut v281: u32;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v286: u32;
	let mut v292: u32;
	let mut v295: u32;
	let mut v296: u32;
	let mut v297: u32;
	let mut v299: u32;
	let mut v300: u32;
	let mut v211: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v221: bool;
	'b4: {
		v0 = k;
		v22 = (fp as u64).wrapping_add(1024);
		(((v22 as u64)) as *mut u64).write_unaligned(a0);
		v24 = (fp as u64).wrapping_add(1032);
		(((v24 as u64)) as *mut u32).write_unaligned(a3);
		v26 = (fp as u64).wrapping_add(1036);
		(((v26 as u64)) as *mut u32).write_unaligned(a1);
		v28 = (fp as u64).wrapping_add(1044);
		(((v28 as u64)) as *mut u32).write_unaligned(a2);
		v30 = (fp as u64).wrapping_add(1040);
		(((v30 as u64)) as *mut u32).write_unaligned(16u32);
		v32 = 2u32.wrapping_mul(a1);
		if ((16u32 < v32)) {
			v35 = 16u32;
			'l3: loop {
				v36 = v35.wrapping_mul(2u32);
				(((v30 as u64)) as *mut u32).write_unaligned(v36);
				v38 = any(&v0);
				if v38 {
					if ((v36 < v32)) {
						v35 = v36;
						continue 'l3;
					} else {
						v40 = v36;
						break 'b4;
					}
				} else {
					v40 = v36;
					break 'b4;
				}
			}
		} else {
			v40 = 16u32;
			break 'b4;
		}
	}
	'b12: {
		v41 = 2u32.wrapping_mul(v40);
		if ((0u32 < v41)) {
			v51 = 0u32;
			'l11: loop {
				v52 = (fp as u64).wrapping_add(4096);
				core::ptr::copy((v22 as u64) as *const u8, (v52 as u64) as *mut u8, 24);
				v54 = (fp as u64).wrapping_add(4104);
				v55 = (((v54 as u64)) as *const u32).read_unaligned();
				(((a0.wrapping_add(((v55.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v51))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v62 = any(&v0);
				if v62 {
					v68 = v51.wrapping_add(1u32);
					if v62 {
						if ((v68 < v41)) {
							v51 = v68;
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
	'b20: {
		if ((0u32 < a1)) {
			v76 = 0u32;
			'l19: loop {
				'b25: {
					v77 = (fp as u64).wrapping_add(4096);
					core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
					v79 = (fp as u64).wrapping_add(4112);
					v80 = (((v79 as u64)) as *const u32).read_unaligned();
					v81 = 2u32.wrapping_mul(v80);
					v82 = (fp as u64).wrapping_add(4108);
					v83 = (((v82 as u64)) as *const u32).read_unaligned();
					v85 = v81.wrapping_add(v83.wrapping_mul(1u32));
					v86 = (fp as u64).wrapping_add(4104);
					v87 = (((v86 as u64)) as *const u32).read_unaligned();
					(((a0.wrapping_add(((v87.wrapping_add(4u32.wrapping_mul(v85.wrapping_add(v76))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
					v95 = (((v79 as u64)) as *const u32).read_unaligned();
					v96 = 2u32.wrapping_mul(v95);
					v97 = (((v82 as u64)) as *const u32).read_unaligned();
					v99 = v96.wrapping_add(v97.wrapping_mul(0u32));
					v100 = (((v86 as u64)) as *const u32).read_unaligned();
					(((a0.wrapping_add(((v100.wrapping_add(4u32.wrapping_mul(v99.wrapping_add(v76))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v108 = 2560u32.wrapping_add(24u32.wrapping_mul(v76));
					v112 = (((a0.wrapping_add(((v108.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v112 == 0u32)) {
						break 'b25;
					} else {
						'b30: {
							v135 = (((a0.wrapping_add(((v108 as u64))) as u64)) as *const u32).read_unaligned();
							v140 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v135)) as u64))) as u64)) as *const u32).read_unaligned();
							v144 = (((a0.wrapping_add(((v140.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							v147 = ((v144 ^ v144.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
							v149 = (v147 ^ v147.wrapping_shr(15u32 as u32));
							v150 = v40.wrapping_sub(1u32);
							v151 = (v149 & v150);
							v152 = 2u32.wrapping_mul(v151);
							v153 = v152.wrapping_add(1u32);
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v155 = (((v86 as u64)) as *const u32).read_unaligned();
							v161 = (((a0.wrapping_add(((v155.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v153))) as u64))) as u64)) as *const u32).read_unaligned();
							v162 = (v161 != 0u32);
							if v162 {
								core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
								v183 = (((v86 as u64)) as *const u32).read_unaligned();
								v189 = (((a0.wrapping_add(((v183.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v152))) as u64))) as u64)) as *const u32).read_unaligned();
								v190 = (v189 != v144);
								v193 = v190;
								break 'b30;
							} else {
								v193 = v162;
								break 'b30;
							}
						}
						'b38: {
							if v193 {
								v164 = v151;
								'l37: loop {
									v166 = (v164.wrapping_add(1u32) & v150);
									v167 = any(&v0);
									if v167 {
										'b45: {
											v197 = 2u32.wrapping_mul(v166);
											v198 = v197.wrapping_add(1u32);
											core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
											v200 = (((v86 as u64)) as *const u32).read_unaligned();
											v206 = (((a0.wrapping_add(((v200.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
											v207 = (v206 != 0u32);
											if v207 {
												core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
												v211 = (((v86 as u64)) as *const u32).read_unaligned();
												v217 = (((a0.wrapping_add(((v211.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v197))) as u64))) as u64)) as *const u32).read_unaligned();
												v218 = (v217 != v144);
												v221 = v218;
												break 'b45;
											} else {
												v221 = v207;
												break 'b45;
											}
										}
										if v221 {
											v164 = v166;
											continue 'l37;
										} else {
											v169 = v166;
											break 'b38;
										}
									} else {
										v169 = v166;
										break 'b38;
									}
								}
							} else {
								v169 = v151;
								break 'b38;
							}
						}
						v170 = 2u32.wrapping_mul(v169);
						v171 = v170.wrapping_add(1u32);
						core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
						v173 = (((v86 as u64)) as *const u32).read_unaligned();
						v175 = 4u32.wrapping_mul(0u32.wrapping_add(v171));
						v179 = (((a0.wrapping_add(((v173.wrapping_add(v175) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v179 == 0u32)) {
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v226 = (((v86 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v226.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v170))) as u64))) as u64)) as *mut u32).write_unaligned(v144);
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v234 = (((v86 as u64)) as *const u32).read_unaligned();
							v237 = a0.wrapping_add(((v234.wrapping_add(v175) as u64)));
							(((v237 as u64)) as *mut u32).write_unaligned(v76.wrapping_add(1u32));
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v241 = (((v79 as u64)) as *const u32).read_unaligned();
							v242 = 2u32.wrapping_mul(v241);
							v243 = (((v82 as u64)) as *const u32).read_unaligned();
							v245 = v242.wrapping_add(v243.wrapping_mul(0u32));
							v246 = (((v86 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v246.wrapping_add(4u32.wrapping_mul(v245.wrapping_add(v76))) as u64))) as u64)) as *mut u32).write_unaligned(v76);
							break 'b25;
						} else {
							v254 = v179.wrapping_sub(1u32);
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v256 = (((v79 as u64)) as *const u32).read_unaligned();
							v257 = 2u32.wrapping_mul(v256);
							v258 = (((v82 as u64)) as *const u32).read_unaligned();
							v260 = v257.wrapping_add(v258.wrapping_mul(0u32));
							v261 = (((v86 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v261.wrapping_add(4u32.wrapping_mul(v260.wrapping_add(v76))) as u64))) as u64)) as *mut u32).write_unaligned(v254);
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v269 = (((v79 as u64)) as *const u32).read_unaligned();
							v270 = 2u32.wrapping_mul(v269);
							v271 = (((v82 as u64)) as *const u32).read_unaligned();
							v273 = v270.wrapping_add(v271.wrapping_mul(1u32));
							v274 = (((v86 as u64)) as *const u32).read_unaligned();
							v279 = a0.wrapping_add(((v274.wrapping_add(4u32.wrapping_mul(v273.wrapping_add(v76))) as u64)));
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v281 = (((v79 as u64)) as *const u32).read_unaligned();
							v282 = 2u32.wrapping_mul(v281);
							v283 = (((v82 as u64)) as *const u32).read_unaligned();
							v285 = v282.wrapping_add(v283.wrapping_mul(1u32));
							v286 = (((v86 as u64)) as *const u32).read_unaligned();
							v292 = (((a0.wrapping_add(((v286.wrapping_add(4u32.wrapping_mul(v285.wrapping_add(v254))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v279 as u64)) as *mut u32).write_unaligned(v292);
							core::ptr::copy((v22 as u64) as *const u8, (v77 as u64) as *mut u8, 24);
							v295 = (((v79 as u64)) as *const u32).read_unaligned();
							v296 = 2u32.wrapping_mul(v295);
							v297 = (((v82 as u64)) as *const u32).read_unaligned();
							v299 = v296.wrapping_add(v297.wrapping_mul(1u32));
							v300 = (((v86 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v299.wrapping_add(v254))) as u64))) as u64)) as *mut u32).write_unaligned(v76);
							break 'b25;
						}
					}
				}
				v130 = any(&v0);
				if v130 {
					v308 = v76.wrapping_add(1u32);
					if v130 {
						if ((v308 < a1)) {
							v76 = v308;
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v115 = fla((fp as u64).wrapping_add(3072), 24);
	v116 = add64(splat64(a4 as u64), v115);
	stj_u64(v0, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(a3 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(a1 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(v40 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, splat(a2 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	return ;
}

/// `po_joins`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia64b39d1306eeffb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v8: R<4>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i13013ea86a90ba57(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia6717456a6126bc7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v21: u8;
	let mut v22: u32;
	let mut v25: u32;
	let mut v33: R<2>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v11 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v13 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((a2 < 64u32)) {
			v21 = (((v11.wrapping_add(((v13.wrapping_add(1968u32).wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
			v22 = (v21 as u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = 255u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 != 255u32)) {
			v33 = splat(v25 as u32);
			break 'b6;
		} else {
			v29 = a1.wrapping_add(72u64);
			v30 = ia71edaacd031379e(cx, fp.wrapping_add(12288), v0, a0, a1, a2);
			v31 = i6b40fe0dac88fb21(cx, fp.wrapping_add(12288), v0, a0, v14, v29, v30);
			v33 = v31;
			break 'b6;
		}
	}
	return v33;
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia67af696e6195af7(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `wv_key_lowest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia68918d567b18786(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v289: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = if1ec7d2038d1db45(cx, fp.wrapping_add(38912), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i2f9bb0017b83e4a5(cx, fp.wrapping_add(38912), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(12288), 384);
					v141 = fla((fp as u64).wrapping_add(24576), 384);
					v142 = (fp as u64).wrapping_add(24576);
					v143 = (fp as u64).wrapping_add(57344);
					i5e56dafe18d4ec34(cx, fp.wrapping_add(38912), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v32, 384);
					v147 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12568), 384);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v159 = ib12153af08d061e4(cx, fp.wrapping_add(38912), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i196b4d2c1768f683(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i2f9bb0017b83e4a5(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = ib12153af08d061e4(cx, fp.wrapping_add(38912), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia6fd0f1c38a728fd(cx: Cx) {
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
	if9328f4528fb3f7c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia71558c3c6042185(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: i64, a5: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 384);
			v23 = fla((fp as u64).wrapping_add(20480), 384);
			v24 = (fp as u64).wrapping_add(20480);
			v25 = (fp as u64).wrapping_add(65536);
			i68283428d3be995d(cx, fp.wrapping_add(33792), v0, a0, v18, 0u32, a1, 1u32, a2, v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v29 = ib12153af08d061e4(cx, fp.wrapping_add(33792), v0, v22);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v46, a0, splat(v18 as u32), v34, splat(2u32 as u32));
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v53, a0, splat(v18 as u32), v34, splat(3u32 as u32));
									v59 = bsl_r(v53, eq64(v57, splat64(a4 as u64)), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v64, a0, splat(v18 as u32), v34, splat(4u32 as u32));
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v74, a0, splat(v18 as u32), v34, splat(5u32 as u32));
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = ib12153af08d061e4(cx, fp.wrapping_add(33792), v85, v22);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `po_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia71edaacd031379e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v11 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v13 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((a2 < 64u32)) {
			v17 = v13.wrapping_add(1712u32);
			v22 = (((v11.wrapping_add(((v17.wrapping_add(4u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = splat(v22 as u32);
			break 'b3;
		} else {
			v25 = i7288ac8290fcf54c(cx, fp.wrapping_add(11776), v0, a0, v14, a1.wrapping_add(72u64), a2);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7388196fdf7f68b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia785badaae62bfa2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v10 = i9c899bf8822149c1(cx, fp.wrapping_add(1536), v1, a0, a1, a2, a3);
		v11 = i7bd14dd75d783ff7(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
		v12 = lo::<2, 4>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = i33e97c6701b0c6b1(cx, fp.wrapping_add(3584), v16, a0, a1, a2, (lo::<2, 4>(shr64(v11, (32u64 as u32) % 64))), v12, 2u32, 3u32, a3);
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `ch_chain_reads`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7a8377a685a5654(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v16: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v16 = a1.wrapping_add(48u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24, v25, v26) = (v16, v11, 0u32, v15);
			'l3: loop {
				'b10: {
					'b9: {
						v30 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v30 == a2)) {
							v43 = (((a0.wrapping_add(((v23.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v43 & 255u32)) == 255u32)) {
								v48 = orr_r(v24, v3);
								(v60, v61, v62) = (v48, v23, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v54 = (((a0.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v58 = v23.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v54))));
					(v60, v61, v62) = (v24, v58, v26);
					break 'b10;
				}
				v63 = bic_r(v3, v60);
				v64 = any(&v63);
				if v64 {
					v66 = v25.wrapping_add(1u32);
					if v64 {
						if ((v66 < v20)) {
							(v23, v24, v25, v26) = (v61, v60, v66, v62);
							continue 'l3;
						} else {
							(v33, v34) = (v60, v62);
							break 'b4;
						}
					} else {
						(v33, v34) = (v60, v62);
						break 'b4;
					}
				} else {
					(v33, v34) = (v60, v62);
					break 'b4;
				}
			}
		} else {
			(v33, v34) = (v11, v15);
			break 'b4;
		}
	}
	v35 = bic_r(v3, v33);
	return (if any(&v35) { false } else { v34 });
}

