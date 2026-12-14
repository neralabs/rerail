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
pub(super) unsafe fn icc190d86d4f08b7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v54: R<1>;
	let mut v56: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v149: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v305: bool;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: R<1>;
	let mut v203: R<2>;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v326: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v219: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v334: u32;
	let mut v337: R<1>;
	let mut v341: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v221: R<1>;
	let mut v300: u32;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v589: u64;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v363: R<1>;
	let mut v255: u32;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v366: R<2>;
	let mut v590: u64;
	let mut v367: R<2>;
	let mut v591: u64;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v364: bool;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v385: R<2>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v447: R<1>;
	let mut v276: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v390: bool;
	let mut v449: R<1>;
	let mut v452: R<2>;
	let mut v453: R<1>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v468: R<2>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v476: u32;
	let mut v477: R<2>;
	let mut v478: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v392: R<1>;
	let mut v479: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v424: R<1>;
	let mut v425: u32;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v567: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v552: u32;
	let mut v578: R<2>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v436: R<1>;
	let mut v584: R<1>;
	v10 = k;
	v54 = add_r(splat(336u32 as u32), mul_r(splat(4488u32 as u32), a4));
	v56 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v58 = add_r(splat(v56 as u32), mul_r(splat(4u32 as u32), a4));
	v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v58), 1);
	v62 = add_r(v54, splat(416u32 as u32));
	v64 = add64(splat64(a3 as u64), cat_w(v62, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v62); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v91 = ceq_r(orr_r(v88, ceq_r(v73, splat(11u32 as u32))), R([vdupq_n_u32(0); 1]));
	v93 = and_r(v91, cne_r(v73, splat(7u32 as u32)));
	v96 = ceq_r(and_r(v93, cne_r(v73, splat(9u32 as u32))), R([vdupq_n_u32(0); 1]));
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
		i06b71ca4ee3ab45c(cx, fp.wrapping_add(22016), v109, a0, a1, a2, a3, a4, v61, v113.wrapping_sub(v114));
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
			v135 = ne64(cat_w(v133, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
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
									v166 = cat_w(v165, R([vdupq_n_u32(0); 1]));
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
								v176 = cat_w(v175, R([vdupq_n_u32(0); 1]));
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
													v237 = if8add2e9ff8e41ff(cx, fp.wrapping_add(22016), v232, splat64(a0 as u64), v112, splat(v217 as u32));
													v238 = fla((fp as u64).wrapping_add(20480), 8);
													v239 = fla((fp as u64).wrapping_add(20736), 4);
													v589 = (fp as u64).wrapping_add(20736);
													ib3c4ad14617018d4(cx, fp.wrapping_add(22016), v232, splat64(a0 as u64), splat64(a1 as u64), v236, v237, v238, v589);
													v241 = ld64n((fp as u64).wrapping_add(20480) as u64);
													v242 = eq64(v241, v194);
													v243 = v242;
													v244 = and_r(v232, v243);
													v245 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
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
												v262 = add64(splat64(a3 as u64), cat_w(v260, R([vdupq_n_u32(0); 1])));
												v263 = v144.wrapping_add(1u32);
												if ((v263 < 64u32)) {
													v267 = 4u32.wrapping_mul(v263);
													v268 = add_r(v129, splat(v267 as u32));
													v271 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v225, v268), 1);
													v272 = cat_w(v271, R([vdupq_n_u32(0); 1]));
													v275 = v272;
													break 'b50;
												} else {
													v275 = splat64(0u64 as u64);
													break 'b50;
												}
											}
											v276 = ic41a12a74b98ba04(cx, fp.wrapping_add(22016), v225, v275, 65536u64);
											{ let i = words1(v260); stj_u64(v225, ({ let w0 = l64(v276); let w1 = l64(v169); let mut _o = [0u64; 8]; let mut _m = bits(&v225); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v279 = add_r(v54, splat(1448u32 as u32));
											v281 = add_r(v279, mul_r(splat(4u32 as u32), v221));
											v283 = add64(splat64(a3 as u64), cat_w(v281, R([vdupq_n_u32(0); 1])));
											v284 = add_r(v146, splat(28u32 as u32));
											v287 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v225, v284), 1);
											v288 = add_r(v146, splat(12u32 as u32));
											v291 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v225, v288), 1);
											v294 = cne_r(and_r(v291, splat(234881024u32 as u32)), splat(0u32 as u32));
											v295 = bic_r(v225, v294);
											{ let i = words1(v281); stj_u32(v225, orr_r(v287, bsl_r(v295, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v321); stj_u32(v316, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v326 = add_r(add_r(v54, splat(680u32 as u32)), splat(v320 as u32));
								{ let i = words1(v326); stj_u32(v316, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v368 = i220a849bbb286dfd(cx, fp.wrapping_add(22016), v359, splat64(a0 as u64), v112, v69, v590, v591);
									v369 = cne_r(v368, splat(4294967295u32 as u32));
									v370 = v369;
									v371 = and_r(v359, v370);
									v372 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v374 = and_r(v369, cne_r(v372, splat(4294967295u32 as u32)));
									v375 = v374;
									v376 = and_r(v359, v375);
									v377 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v378 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v381 = bsl_r(v359, and_r(v374, cne_r(v377, v378)), splat(if false { u32::MAX } else { 0 }));
									v384 = v381;
									break 'b47;
								} else {
									v384 = splat(if false { u32::MAX } else { 0 });
									break 'b47;
								}
							}
							v385 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v353, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							(v388, v389) = (v353, v384);
							'l51: loop {
								'b62: {
									v390 = any(&v388);
									if v390 {
										v398 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v399 = clt_r(v398, v118);
										v402 = and_r(v399, ceq_r(v389, R([vdupq_n_u32(0); 1])));
										v403 = and_r(v388, v402);
										v404 = any(&v403);
										if v404 {
											'b70: {
												v407 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v408 = cne_r(v407, v69);
												v409 = v408;
												v410 = and_r(v403, v409);
												v411 = any(&v410);
												if v411 {
													v414 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]);
													v415 = ieff462177e0ccd78(cx, fp.wrapping_add(22016), v410, splat64(a0 as u64), v112, v414);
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
													v424 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]);
													v425 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v421) as u64 * 4)) as *const u32).read_unaligned();
													v426 = i6375dd2ae970d309(cx, fp.wrapping_add(22016), v421, splat64(a0 as u64), v112, v425);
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
												v436 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												{ let v = add_r(v436, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v433, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
								v462 = cat_w(v461, R([vdupq_n_u32(0); 1]));
								v463 = v457;
								v465 = lt64(splat64(1u64 as u64), v462);
								v466 = bic_r(v443, v465);
								v468 = ia85e6cf51a4b2785(cx, fp.wrapping_add(22016), v443, v463, bsl_w(v466, splat64(1u64 as u64), v462));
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
													v492 = ieff462177e0ccd78(cx, fp.wrapping_add(22016), v488, splat64(a0 as u64), v112, splat(v476 as u32));
													v494 = ceq_r(v492, R([vdupq_n_u32(0); 1]));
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
															v507 = cat_w(v506, R([vdupq_n_u32(0); 1]));
															v508 = i6375dd2ae970d309(cx, fp.wrapping_add(22016), v497, splat64(a0 as u64), v112, v476);
															v509 = lt64(splat64(0u64 as u64), v507);
															v512 = and_r(v509, lt64(v507, v508));
															v513 = and_r(v497, v512);
															v514 = any(&v513);
															if v514 {
																v522 = ia85e6cf51a4b2785(cx, fp.wrapping_add(22016), v513, v477, v508);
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
														v578 = i98ea38baec1384b9(cx, fp.wrapping_add(22016), v563, 8u64, v468);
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
						{ let i = words1(v62); stj_u32(v125, v447, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ch_ctx_var`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc80dd98cddcda86(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v21: R<1>;
	let mut v45: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v48: u32;
	v0 = k;
	v11 = add_r(a1, splat(16u32 as u32));
	v14 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v16, v17, v18) = (v0, 0u32, v14);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v38 = clt_r(splat(v17 as u32), a2);
				v39 = and_r(v16, v38);
				v40 = any(&v39);
				if v40 {
					v45 = bsl_r(v39, and_r(v18, sub_r(v18, splat(1u32 as u32))), v18);
					if v40 {
						v48 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v39, v48, v45);
						continue 'l1;
					} else {
						v21 = v45;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		v23 = ceq_r(v21, splat(0u32 as u32));
		v24 = bic_r(v0, v23);
		v27 = R([{ let r = 0usize; vclzq_u32(and_r(v21, sub_r(splat(0u32 as u32), v21)).0[r]) }]);
		v29 = bsl_r(v24, sub_r(splat(31u32 as u32), v27), splat(32u32 as u32));
		v30 = add_r(a1, splat(56u32 as u32));
		v32 = add_r(v30, mul_r(splat(8u32 as u32), v29));
		v35 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v32), 1);
		return v35;
	}
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icce3460aecd997c6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd1ab3bf8fb72078(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = ibb9d0b34fcdb2df8(cx, fp.wrapping_add(1024), v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R([{ let r = 0usize; vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd2c99a3cf4326c6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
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
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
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
				v65 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v57, v63);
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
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
								v137 = i73cdd100faab693b(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v142);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd30e8dcf40d0372(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i00f19ddce24ef821(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i43f943806fd7e63a(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, splat(a8 as u32), splat(a9 as u32), splat(a10 as u32), sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd566a58382d4289(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i6c8307ce4e80357b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i80d60ece612cdf63(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i2b8d60e01dd3b74a(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd6c821a9354cc5e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(76800);
					ic1330ad1bec6ca81(cx, fp.wrapping_add(56832), v105, v48, v63, v66, true, v109.wrapping_sub(v110));
					v114 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v115 = v63.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(56832), v105, v48, v116);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(59904);
					i7e58f0dc5a9ddae0(cx, fp.wrapping_add(56832), v105, v117, v114, v118.wrapping_sub(v119));
					v122 = (((v115 as u64)) as *const u32).read_unaligned();
					v123 = i3da52405010071fc(cx, fp.wrapping_add(56832), v105, v48, v122);
					v125 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v126 = i3da52405010071fc(cx, fp.wrapping_add(56832), v105, v48, v125);
					v127 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v118 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
					v129 = (((v127 as u64)) as *const u64).read_unaligned();
					v131 = (((v129.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = (fp as u64).wrapping_add(38144);
					v133 = (fp as u64).wrapping_add(70656);
					i6f16174e505e7481(cx, fp.wrapping_add(56832), v105, v126, v109, v131, v132.wrapping_sub(v133));
					v136 = (fp as u64).wrapping_add(44800);
					v137 = (fp as u64).wrapping_add(89088);
					i43732ff45abefd63(cx, fp.wrapping_add(56832), v105, v109, v118, v123, v132, v136.wrapping_sub(v137));
					i216772fca46346b9(cx, fp.wrapping_add(56832), v105, v136, v123, v74);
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

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd71efc386037b86(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `ch_pv_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd80d6676def6945(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v18 = ceq_r(a3, splat(4294967294u32 as u32));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u32(add64(a2, splat64(32u64 as u64)), v19);
			v27 = lda_u32_o(add64(a1, cat_w(add_r(v23, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v28 = R([{ let r = 0usize; vpopcntq_u32(v27.0[r]) }]);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v36 = i3765401ca77e9107(cx, fp.wrapping_add(10240), v33, a0, a1, a2, a3);
				v38 = cne_r(v36, splat(4294967295u32 as u32));
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					v48 = lda_u32_o(add64(a1, cat_w(add_r(v36, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v39);
					v50 = bsl_r(v39, add_r(v48, splat(1u32 as u32)), v32);
					v51 = orr_r(v31, v39);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v31, v32);
					break 'b9;
				}
			}
			v56 = bic_r(v33, v54);
			v57 = any(&v56);
			if v57 {
				v59 = lda_u64(a2, v56);
				v61 = lda_u64(add64(a2, splat64(8u64 as u64)), v56);
				v62 = add64(a0, splat64(180u64 as u64));
				v63 = lda_u32(v62, v56);
				v64 = i2a8758219f01828e(cx, fp.wrapping_add(17920), v56, a0, v63, a3, splat(2u32 as u32));
				v65 = lda_u32(v62, v56);
				v66 = i2a8758219f01828e(cx, fp.wrapping_add(17920), v56, a0, v65, a3, splat(3u32 as u32));
				v67 = i5b2156cf2fa26ed3(cx, fp.wrapping_add(10240), v56, a0, v59, v61, v64, v66);
				v68 = bsl_r(v56, v67, v55);
				v43 = v68;
				break 'b8;
			} else {
				v43 = v55;
				break 'b8;
			}
		} else {
			v43 = v32;
			break 'b8;
		}
	}
	return v43;
}

/// `chains_measure`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdcae2ad55e5dbc5(cx: Cx) {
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
	ifc387a30a9a92e5c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdda9bf72adee9eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v168: R<2>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v188: R<2>;
	let mut v191: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v150: R<1>;
	v7 = k;
	v27 = add64(a2, splat64(24u64 as u64));
	v28 = lda_u32(v27, v7);
	v29 = { let w0 = words1(a4); let w1 = words1(v28); let mut _o = [0u32; 8]; let mut _m = bits(&v7); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v30 = lda_u32(v27, v7);
	v31 = { let w0 = words1(a4); let w1 = words1(v30); let mut _o = [0u32; 8]; let mut _m = bits(&v7); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v32 = lda_u32(a2, v7);
	v34 = cge_r(v29, v32);
	v35 = and_r(v7, v34);
	v36 = bic_r(v7, v35);
	v37 = any(&v36);
	if v37 {
		'b7: {
			v39 = i246f24e940490e2d(cx, fp.wrapping_add(15360), v36, a0, a2, v29);
			v40 = lda_u64(a1, v36);
			v45 = lda_u32_o(add64(v40, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v36);
			v47 = lda_u32(add64(a2, splat64(4u64 as u64)), v36);
			v49 = cge_r(v29, v47);
			v50 = and_r(v36, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v54 = lda_u32(v27, v50);
					v55 = { let w0 = words1(v45); let w1 = words1(v54); let mut _o = [0u32; 8]; let mut _m = bits(&v50); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
					v56 = add_r(v39, splat(40u32 as u32));
					v59 = cat_w(and_r(v56, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v62 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 1]))), v50);
					v66 = lo::<1, 2>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))));
					v70 = add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1])));
					v72 = lda_u32(add64(a2, splat64(28u64 as u64)), v50);
					sta_u32_o(v70, v50, add_r(v72, v55));
					v75 = add_r(v39, splat(72u32 as u32));
					v79 = lda_u32_o(add64(a0, cat_w(add_r(v75, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v50);
					v81 = cne_r(v79, splat(0u32 as u32));
					v82 = and_r(v50, v81);
					v83 = any(&v82);
					if v83 {
						v92 = cat_w(and_r(v75, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v95 = lda_u32_o(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 1]))), v82);
						v101 = add64(a0, cat_w((lo::<1, 2>(add64(v92, mul64(sx64(v95), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v103 = add64(v101, cat_w(v31, R([vdupq_n_u32(0); 1])));
						v105 = iefd76dfd842cbd64(cx, fp.wrapping_add(15360), v82, add64(a2, splat64(40u64 as u64)), v55, a0, v39);
						sta_u8_o(v103, v82, and_r(v105, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v110 = add_r(v39, splat(56u32 as u32));
					v114 = lda_u32_o(add64(a0, cat_w(add_r(v110, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v50);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = and_r(v50, v116);
					v121 = and_r(v115, ceq_r(and_r(v31, splat(63)), splat(0u32 as u32)));
					v122 = and_r(v50, v121);
					v123 = any(&v122);
					if v123 {
						v127 = cat_w(and_r(v110, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v130 = lda_u32_o(add64(a0, cat_w(v110, R([vdupq_n_u32(0); 1]))), v122);
						v134 = lo::<1, 2>(add64(v127, mul64(sx64(v130), splat64((8i64 as i64) as u64))));
						v139 = add64(a0, cat_w(add_r(v134, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(v31.0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1])));
						v140 = add64(a2, splat64(40u64 as u64));
						v144 = lda_u16_o(add64(add64(a0, cat_w(v39, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64)), v122);
						v146 = i4380eb1bdbefac2a(cx, fp.wrapping_add(15360), v122, v140, v55, v144);
						sta_u64_o(v139, v122, v146);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v150 = orr_r(v35, v50);
				v86 = v150;
				break 'b7;
			} else {
				v86 = v35;
				break 'b7;
			}
		}
		v87 = bic_r(v36, v86);
		v88 = any(&v87);
		if v88 {
			v152 = i246f24e940490e2d(cx, fp.wrapping_add(25600), v87, a0, a2, v29);
			v156 = lda_u32_o(add64(a0, cat_w(add_r(v152, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v87);
			v158 = cne_r(v156, splat(0u32 as u32));
			v159 = and_r(v87, v158);
			v160 = orr_r(v86, v159);
			v161 = bic_r(v87, v160);
			v162 = any(&v161);
			if v162 {
				v165 = add_r(v39, splat(40u32 as u32));
				v166 = (!3u32);
				v168 = cat_w(and_r(v165, splat(v166 as u32)), R([vdupq_n_u32(0); 1]));
				v171 = lda_u32_o(add64(a0, cat_w(v165, R([vdupq_n_u32(0); 1]))), v161);
				v175 = lo::<1, 2>(add64(v168, mul64(sx64(v171), splat64((4i64 as i64) as u64))));
				v176 = mul_r(splat(4u32 as u32), v31);
				v179 = add64(a0, cat_w(add_r(v175, v176), R([vdupq_n_u32(0); 1])));
				v181 = lda_u32(add64(a2, splat64(28u64 as u64)), v161);
				v182 = lda_u32(v27, v161);
				sta_u32_o(v179, v161, add_r(v181, ({ let w0 = words1(v45); let w1 = words1(v182); let mut _o = [0u32; 8]; let mut _m = bits(&v161); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) })));
				v186 = add_r(v39, splat(48u32 as u32));
				v188 = cat_w(and_r(v186, splat(v166 as u32)), R([vdupq_n_u32(0); 1]));
				v191 = lda_u32_o(add64(a0, cat_w(v186, R([vdupq_n_u32(0); 1]))), v161);
				v198 = add64(a0, cat_w(add_r((lo::<1, 2>(add64(v188, mul64(sx64(v191), splat64((4i64 as i64) as u64))))), v176), R([vdupq_n_u32(0); 1])));
				v199 = lda_u64(a1, v161);
				v201 = lda_u32(add64(a1, splat64(20u64 as u64)), v161);
				v206 = lda_u64_o(add64(v199, cat_w(add_r(v201, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 1]))), v161);
				v208 = lo::<1, 2>(shr64(v206, (32u64 as u32) % 64));
				sta_u32_o(v198, v161, and_r(v208, splat(((!1u32)) as u32)));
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
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icde8e0c7d08110ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = (fp as u64).wrapping_add(21248);
			v21 = (fp as u64).wrapping_add(66560);
			ia4ded9d5d286bccc(cx, fp.wrapping_add(34816), v1, a0, v15, 0u32, a1, 1u32, a2, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(21248), 384);
			v25 = (l64(v24)[first(&v1) & 7] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 384), [(v20 as u64); 8], &v1, 384);
			v28 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34816), v1, v19);
			(v32, v33, v34, v35, v36) = (v1, v28, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v37 = any(&v32);
				if v37 {
					v40 = cne_r(v33, splat(4294967295u32 as u32));
					v41 = and_r(v32, v40);
					v42 = any(&v41);
					if v42 {
						'b11: {
							v45 = i39a77b21ccc7692f(cx, fp.wrapping_add(34816), v41, a0, splat(v15 as u32), v33, splat(2u32 as u32));
							v46 = i39a77b21ccc7692f(cx, fp.wrapping_add(34816), v41, a0, splat(v15 as u32), v33, splat(3u32 as u32));
							v47 = (!a3);
							if v47 {
								v50 = lt64s(splat64(a4 as u64), v45);
								v51 = eq64(splat64(a4 as u64), v45);
								v56 = bsl_r(v41, ceq_r(orr_r(v50, and_r(v51, lt64s(splat64(a5 as u64), v46))), R([vdupq_n_u32(0); 1])), splat(if v47 { u32::MAX } else { 0 }));
								v59 = v56;
								break 'b11;
							} else {
								v59 = splat(if v47 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v41, v60);
							v62 = bic_r(v41, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v34, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v45, v35);
										v76 = eq64(v45, v35);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v46, v36))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v33, v34);
								v87 = bsl_w(v85, v45, v35);
								v88 = bsl_w(v85, v46, v36);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v34, v35, v36);
								break 'b16;
							}
						}
						if v42 {
							v90 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34816), v41, v19);
							(v32, v33, v34, v35, v36) = (v41, v90, v71, v72, v73);
							continue 'l4;
						} else {
							v30 = v71;
							break 'b3;
						}
					} else {
						v30 = v34;
						break 'b3;
					}
				} else {
					v30 = v34;
					break 'b3;
				}
			}
		}
	}
	return v30;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice10e73200c4272d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u64 {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v23: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v26: u64;
	let mut v28: u64;
	'b6: {
		'b5: {
			v2 = k;
			v7 = a0.wrapping_shr(32u64 as u32);
			v8 = (a0 & 4294967295u64);
			v9 = a1.wrapping_shr(32u64 as u32);
			v10 = (a1 & 4294967295u64);
			if ((v7 != 0u64)) {
				if ((v9 != 0u64)) {
					v23 = 18446744073709551615u64;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v18 = v7.wrapping_mul(v10);
		v20 = v18.wrapping_add(v8.wrapping_mul(v9));
		if ((v20 > 4294967295u64)) {
			v23 = 18446744073709551615u64;
			break 'b6;
		} else {
			v26 = v8.wrapping_mul(v10);
			v28 = v26.wrapping_add(v20.wrapping_shl(32u64 as u32));
			if ((v28 < v26)) {
				v23 = 18446744073709551615u64;
				break 'b6;
			} else {
				v23 = v28;
				break 'b6;
			}
		}
	}
	return v23;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice3c1a94e73b6605(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v16: R<1>;
	let mut v50: R<1>;
	let mut v60: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v129: R<1>;
	let mut v126: u32;
	let mut v127: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: u32;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v143: R<1>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v163: bool;
	let mut v165: u32;
	let mut v170: i64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v233: R<1>;
	let mut v230: u32;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v269: u32;
	let mut v210: u32;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v280: u32;
	let mut v213: u64;
	let mut v246: u32;
	let mut v272: u32;
	let mut v273: u32;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v292: R<1>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v322: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: u32;
	let mut v308: u32;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v310: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v357: u64;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v367: bool;
	let mut v371: u32;
	let mut v372: u32;
	let mut v378: u32;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v613: u64;
	let mut v614: u64;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: u64;
	let mut v438: u64;
	let mut v441: u64;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v467: R<1>;
	let mut v468: u32;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v477: u64;
	let mut v478: u64;
	let mut v479: u32;
	let mut v488: u32;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v495: u32;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v605: u32;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v545: R<2>;
	let mut v547: u64;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v558: R<1>;
	let mut v562: bool;
	let mut v566: u32;
	let mut v574: u32;
	let mut v575: R<1>;
	let mut v576: u32;
	let mut v577: R<1>;
	let mut v579: R<2>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v594: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v60 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(8704);
	v77 = (fp as u64).wrapping_add(46592);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(29696), v16, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(8704), 176);
	v81 = (l64(v80)[first(&v16) & 7] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = i1589d6829c219f01(cx, fp.wrapping_add(29696), v16, a29);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = i31c96e1c255d59d3(cx, fp.wrapping_add(29696), v16, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v74) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v103 = a29.wrapping_sub(v87);
			v105 = ceq_r(a30, splat(0u32 as u32));
			v106 = and_r(v16, v105);
			v107 = any(&v106);
			if v107 {
				'b8: {
					v109 = a27.wrapping_add(0u64);
					v114 = (((v101.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v115 = (v103 >= v114);
					if v115 {
						v129 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v126 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v127 = (v126 != 0u32);
							if v127 {
								v142 = splat(if v127 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v138 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v140 = bsl_r(v106, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
								v142 = v140;
								break 'b13;
							}
						}
						v143 = bsl_r(v106, v142, splat(if v115 { u32::MAX } else { 0 }));
						v129 = v143;
						break 'b8;
					}
				}
				v130 = v129;
				v131 = bic_r(v106, v130);
				v133 = (words1(bsl_r(v131, splat(0u32 as u32), splat(1u32 as u32)))[first(&v106) & 7] as u32);
				(((v109 as u64)) as *mut u32).write_unaligned(v133);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = a27.wrapping_add(0u64);
		v120 = (((v119 as u64)) as *const u32).read_unaligned();
		v121 = (v120 != 0u32);
		if v121 {
			return ;
		} else {
			v147 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v148 = i3da52405010071fc(cx, fp.wrapping_add(29696), v16, v76, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v150 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v155 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v156 = i3da52405010071fc(cx, fp.wrapping_add(29696), v16, v76, v155);
					v158 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v159 = i3da52405010071fc(cx, fp.wrapping_add(29696), v16, v76, v158);
					if v107 {
						if v107 {
							v185 = v159.wrapping_add(328u64);
							v186 = (((v185 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v186 as u32)))) {
								v165 = 0u32;
								'l25: loop {
									'b32: {
										v170 = (((v159.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v165)) as u64))) as u64)) as *const i64).read_unaligned();
										v171 = (v170 as u32);
										v172 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v106, 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v175 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v177 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v179 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v181 = (l64(v172)[first(&v106) & 7] as u64);
										v182 = if28baff0eea144e0(cx, fp.wrapping_add(31232), v106, v156, v171, 0u32, v181);
										if ((v182 == 4294967295u32)) {
											break 'b32;
										} else {
											if v107 {
												(((v156.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v201 = v156.wrapping_add(((v182.wrapping_add(8u32) as u64)));
												v202 = v156.wrapping_add(376u64);
												v203 = (((v202 as u64)) as *const u64).read_unaligned();
												(((v201 as u64)) as *mut u32).write_unaligned(((v203 as u32)));
												(((v202 as u64)) as *mut u64).write_unaligned(((v182 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v107 {
										v210 = v165.wrapping_add(1u32);
										if v107 {
											v213 = (((v185 as u64)) as *const u64).read_unaligned();
											if ((v210 < ((v213 as u32)))) {
												v165 = v210;
												continue 'l25;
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
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v163 = any(&v16);
				if v163 {
					'b31: {
						if v163 {
							(v223, v224, v225) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v230 = (((base_on(&v223, (v148.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v224)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v230 == 4294967295u32)) {
										v239 = orr_r(v225, v223);
										v242 = v239;
										break 'b41;
									} else {
										v242 = v225;
										break 'b41;
									}
								}
								v243 = bic_r(v223, v242);
								v244 = any(&v243);
								if v244 {
									v246 = v224.wrapping_add(1u32);
									if v244 {
										if ((v246 < 9u32)) {
											(v223, v224, v225) = (v243, v246, v242);
											continue 'l30;
										} else {
											v233 = v242;
											break 'b31;
										}
									} else {
										v233 = v242;
										break 'b31;
									}
								} else {
									v233 = v242;
									break 'b31;
								}
							}
						} else {
							v233 = v50;
							break 'b31;
						}
					}
					v234 = bic_r(v16, v233);
					v235 = any(&v234);
					if v235 {
						'b50: {
							v254 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v254 as u64) as *mut u8, 176);
							v256 = (((v94 as u64)) as *const u64).read_unaligned();
							v258 = i3da52405010071fc(cx, fp.wrapping_add(36352), v234, v254, ((v256 as u32)));
							v260 = (((v258.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v261 = (v260 as u32);
							v266 = (((v148.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
							v269 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v235 {
								if ((0u32 < v261)) {
									(v272, v273) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v274 = add_r(splat(v272 as u32), a30);
											v275 = clt_r(v274, splat(v261 as u32));
											v276 = v275;
											v277 = and_r(v234, v276);
											v278 = any(&v277);
											if v278 {
												v292 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v274), splat(0u32 as u32))));
												v295 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v277, v292), 1);
												v298 = if0e6297f98daec1d(cx, fp.wrapping_add(29696), v277, v156, (lo::<1, 2>(v295)));
												v300 = bsl_r(v277, ceq_r(v298, splat(4294967295u32 as u32)), v275);
												v303 = v300;
												break 'b63;
											} else {
												v303 = v275;
												break 'b63;
											}
										}
										v304 = v303;
										v305 = bic_r(v234, v304);
										v307 = i8e40625a592b06d0(cx, fp.wrapping_add(29696), v234, bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v308 = v273.wrapping_add(v307);
										if v235 {
											v310 = v272.wrapping_add(a31);
											if v235 {
												if ((v310 < v261)) {
													(v272, v273) = (v310, v308);
													continue 'l55;
												} else {
													v280 = v308;
													break 'b50;
												}
											} else {
												v280 = v308;
												break 'b50;
											}
										} else {
											v280 = v308;
											break 'b50;
										}
									}
								} else {
									v280 = 0u32;
									break 'b50;
								}
							} else {
								v280 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v281 = and_r(v234, v105);
							v282 = any(&v281);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v280);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v322 = (((v119 as u64)) as *const u32).read_unaligned();
							if v282 {
								v325 = i64fdf724a6ca5e5f(cx, fp.wrapping_add(29696), v281, v156, v322);
								v326 = bsl_r(v281, splat(v325 as u32), splat(0u32 as u32));
								v329 = v326;
								break 'b68;
							} else {
								v329 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned((words1(v329)[last(&v281)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v335 = (((v119 as u64)) as *const u32).read_unaligned();
							v337 = i782c2652971fb609(cx, fp.wrapping_add(29696), v234, v156, v322);
							v339 = (((v156.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v340 = (v339 as u32);
							if ((v340 == 0u32)) {
								v349 = 0u32;
								break 'b78;
							} else {
								v347 = (((v156.wrapping_add(((v340.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v349 = v347;
								break 'b78;
							}
						}
						'b81: {
							if ((v337 != v349)) {
								v353 = 32u32.wrapping_add(4u32.wrapping_mul(v337));
								v356 = v353;
								break 'b81;
							} else {
								v356 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v357 = v156.wrapping_add(352u64);
							v358 = (((v357 as u64)) as *const u64).read_unaligned();
							v359 = 384u64.wrapping_add(v358);
							v361 = v359.wrapping_add(((v356 as u64)));
							v362 = v322.wrapping_sub(v335);
							v363 = (v362 as u64);
							v367 = i420471b791297785(cx, fp.wrapping_add(29696), v234, v102, 13u32, v361.wrapping_add(v363.wrapping_mul(((v269 as u64)))));
							if v367 {
								v371 = 1u32;
								break 'b84;
							} else {
								v371 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v372 = i302bed9989a9f686(cx, fp.wrapping_add(29696), v234, v371, a30, a31, a27);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v372);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v378 = (((v119 as u64)) as *const u32).read_unaligned();
						if ((v378 == 0u32)) {
							return ;
						} else {
							if v235 {
								'b94: {
									if ((v356 != 0u32)) {
										i68d2eb5fd941d187(cx, fp.wrapping_add(29696), v234, v156, v337, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v390 = (((v357 as u64)) as *const u64).read_unaligned();
									v392 = 384u32.wrapping_add(((v390 as u32)));
									if v235 {
										if ((0u32 < v261)) {
											(v394, v395, v396) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v397 = add_r(splat(v394 as u32), a30);
													v398 = clt_r(v397, splat(v261 as u32));
													v399 = v398;
													v400 = and_r(v234, v399);
													v401 = any(&v400);
													if v401 {
														v412 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v397), splat(0u32 as u32))));
														v415 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v400, v412), 1);
														v418 = bsl_r(v400, (lo::<1, 2>(v415)), splat(0u32 as u32));
														v419 = if0e6297f98daec1d(cx, fp.wrapping_add(29696), v400, v156, v418);
														v420 = bsl_r(v400, v419, splat(4294967295u32 as u32));
														v422 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v397));
														v425 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v400, v422), 1);
														v426 = bsl_r(v400, v425, splat(0u32 as u32));
														(v429, v430, v431) = (v420, v426, v418);
														break 'b107;
													} else {
														(v429, v430, v431) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b110: {
													v434 = and_r(v398, ceq_r(v429, splat(4294967295u32 as u32)));
													v435 = bic_r(v234, v434);
													v436 = bsl_r(v435, splat(0u32 as u32), splat(1u32 as u32));
													v437 = (fp as u64).wrapping_add(26624);
													v438 = (fp as u64).wrapping_add(32768);
													icabe9f72f5ce9c33(cx, fp.wrapping_add(29696), v234, v436, a30, a31, a27, v437.wrapping_sub(v438));
													v441 = (fp as u64).wrapping_add(27136);
													icabe9f72f5ce9c33(cx, fp.wrapping_add(29696), v234, v430, a30, a31, a27, v441.wrapping_sub(v438));
													v445 = clt_r(v395, splat(v335 as u32));
													v446 = and_r(v234, v445);
													v447 = bic_r(v234, v445);
													v448 = any(&v446);
													if v448 {
														v450 = sub_r(splat(v335 as u32), v395);
														v451 = fla((fp as u64).wrapping_add(26628), 8);
														v452 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v454 = clt_r(v450, v452);
														v455 = bic_r(v446, v454);
														v456 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v457 = bsl_r(v455, v456, v450);
														v460 = v457;
														break 'b110;
													} else {
														v460 = splat(v60 as u32);
														break 'b110;
													}
												}
												'b114: {
													v461 = bsl_r(v447, splat(0u32 as u32), v460);
													if v282 {
														(v467, v468) = (v281, 0u32);
														'l113: loop {
															v469 = any(&v467);
															if v469 {
																v472 = clt_r(splat(v468 as u32), v461);
																v473 = and_r(v467, v472);
																v474 = any(&v473);
																if v474 {
																	v477 = v156.wrapping_add(376u64);
																	v478 = (((v477 as u64)) as *const u64).read_unaligned();
																	v479 = (v478 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v468) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v479);
																	v488 = (((v156.wrapping_add(((v479.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v477 as u64)) as *mut u64).write_unaligned(((v488 as u64)));
																	v491 = bic_r(v473, v233);
																	v492 = any(&v491);
																	if v492 {
																		v495 = v468.wrapping_add(1u32);
																		(v467, v468) = (v491, v495);
																		continue 'l113;
																	} else {
																		break 'b114;
																	}
																} else {
																	break 'b114;
																}
															} else {
																break 'b114;
															}
														}
													} else {
														break 'b114;
													}
												}
												'b123: {
													if v401 {
														'b126: {
															v498 = fla((fp as u64).wrapping_add(26624), 8);
															v499 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v500 = add_r(v395, v499);
															v502 = cne_r(v429, splat(4294967295u32 as u32));
															v503 = bic_r(v400, v502);
															v504 = any(&v503);
															if v504 {
																v516 = clt_r(v500, splat(v335 as u32));
																v517 = and_r(v503, v516);
																v518 = bic_r(v503, v516);
																v519 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v520 = add_r(splat(1u32 as u32), v519);
																v524 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v520.0[r], v517.0[r]) }]);
																v529 = bsl_r(v503, bsl_r(v518, add_r(splat(v392 as u32), mul_r(sub_r(v500, splat(v335 as u32)), splat(v269 as u32))), v524), v429);
																v532 = v529;
																break 'b126;
															} else {
																v532 = v429;
																break 'b126;
															}
														}
														'b134: {
															v533 = fla((fp as u64).wrapping_add(27136), 8);
															v534 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v535 = add_r(v396, v534);
															v536 = add_r(v532, splat(4u32 as u32));
															{ let i = words1(v536); stj_u32(v400, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v401 {
																(v541, v542) = (v400, 0u32);
																'l133: loop {
																	v545 = add64(add64(splat64(v156 as u64), cat_w(v532, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v547 = (2u32.wrapping_mul(v542) as u64);
																	{ let i = words1(v532); stj_u16(v541, splat(0u16 as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add(8u64).wrapping_add((v547 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v550 = bic_r(v541, v233);
																	v551 = any(&v550);
																	if v551 {
																		v566 = v542.wrapping_add(1u32);
																		if v551 {
																			if ((v566 < 4u32)) {
																				(v541, v542) = (v550, v566);
																				continue 'l133;
																			} else {
																				break 'b134;
																			}
																		} else {
																			break 'b134;
																		}
																	} else {
																		break 'b134;
																	}
																}
															} else {
																break 'b134;
															}
														}
														'b144: {
															v553 = bic_r(v400, v233);
															v554 = add_r(v532, splat(24u32 as u32));
															{ let i = words1(v554); stj_u32(v553, splat(9u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v558 = add_r(v532, splat(28u32 as u32));
															{ let i = words1(v558); stj_u32(v553, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v562 = any(&v553);
															if v562 {
																v574 = 0u32;
																'l143: loop {
																	v575 = add_r(v532, splat(32u32 as u32));
																	v576 = 4u32.wrapping_mul(v574);
																	v577 = add_r(v575, splat(v576 as u32));
																	v579 = add64(splat64(v156 as u64), cat_w(v577, R([vdupq_n_u32(0); 1])));
																	v581 = i6f681e472d37350f(cx, fp.wrapping_add(29696), v553, v148, v261, v266, add_r(v535, v430), v574);
																	v582 = i6f681e472d37350f(cx, fp.wrapping_add(29696), v553, v148, v261, v266, v535, v574);
																	{ let i = words1(v577); stj_u32(v553, sub_r(v581, v582), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v562 {
																		v594 = v574.wrapping_add(1u32);
																		if v562 {
																			if ((v594 < 9u32)) {
																				v574 = v594;
																				continue 'l143;
																			} else {
																				break 'b144;
																			}
																		} else {
																			break 'b144;
																		}
																	} else {
																		break 'b144;
																	}
																}
															} else {
																break 'b144;
															}
														}
														{ let i = words1(v532); stj_u32(v553, v431, |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v589 = and_r(v553, v434);
														v590 = any(&v589);
														if v590 {
															id7eac90632c22817(cx, fp.wrapping_add(29696), v589, v156, v532);
															break 'b123;
														} else {
															break 'b123;
														}
													} else {
														break 'b123;
													}
												}
												v507 = fla((fp as u64).wrapping_add(26628), 8);
												v508 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v509 = add_r(v395, v508);
												v510 = fla((fp as u64).wrapping_add(27140), 8);
												v511 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v512 = add_r(v396, v511);
												if v235 {
													v605 = v394.wrapping_add(a31);
													if v235 {
														if ((v605 < v261)) {
															(v394, v395, v396) = (v605, v509, v512);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v282 {
									v613 = v156.wrapping_add(368u64);
									v614 = (((v613 as u64)) as *const u64).read_unaligned();
									(((v613 as u64)) as *mut u64).write_unaligned(v614.wrapping_add(((v322 as u64))));
									if ((v322 > v335)) {
										(((v357 as u64)) as *mut u64).write_unaligned(((v392.wrapping_add(v362.wrapping_mul(v269)).wrapping_sub(384u32) as u64)));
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
}

/// `tr_key_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice8faed2f1c45d40(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v33: u32;
	let mut v53: u32;
	let mut v57: u32;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v42: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v44: u32;
	let mut v68: u32;
	let mut v65: u32;
	'b4: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((0u32.wrapping_add(a2) < a3)) {
			(v14, v15, v16, v17) = (0u32, a1, v6, v9);
			'l3: loop {
				'b9: {
					if ((((a0.wrapping_shr(8u32.wrapping_add(v14) as u32) & 1u32)) == 0u32)) {
						(v31, v32, v33) = (v16, v15, v17);
						break 'b9;
					} else {
						if ((v15 == 0u32)) {
							v40 = orr_r(v16, v0);
							(v31, v32, v33) = (v40, v15, v14);
							break 'b9;
						} else {
							v42 = v15.wrapping_sub(1u32);
							(v31, v32, v33) = (v16, v42, v17);
							break 'b9;
						}
					}
				}
				v34 = bic_r(v0, v31);
				v35 = any(&v34);
				if v35 {
					v44 = v14.wrapping_add(1u32);
					if v35 {
						if ((v44.wrapping_add(a2) < a3)) {
							(v14, v15, v16, v17) = (v44, v32, v31, v33);
							continue 'l3;
						} else {
							(v23, v24, v25) = (v31, v32, v33);
							break 'b4;
						}
					} else {
						(v23, v24, v25) = (v31, v32, v33);
						break 'b4;
					}
				} else {
					(v23, v24, v25) = (v31, v32, v33);
					break 'b4;
				}
			}
		} else {
			(v23, v24, v25) = (v6, a1, v9);
			break 'b4;
		}
	}
	'b14: {
		v26 = bic_r(v0, v23);
		v27 = any(&v26);
		if v27 {
			'b19: {
				v53 = (a0 & 255u32);
				if ((v53 != 0u32)) {
					if ((v24 == 0u32)) {
						v68 = if any(&v26) { v53.wrapping_sub(1u32) } else { v25 };
						(v62, v63) = (v6, v68);
						break 'b19;
					} else {
						(v62, v63) = (v26, v25);
						break 'b19;
					}
				} else {
					(v62, v63) = (v26, v25);
					break 'b19;
				}
			}
			v65 = if any(&v62) { a3.wrapping_sub(1u32) } else { v63 };
			v57 = v65;
			break 'b14;
		} else {
			v57 = v25;
			break 'b14;
		}
	}
	return v57;
}

/// `sk_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icea522d4621e4407(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v2: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icea87bda31668911(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_grow`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icebda01ad32e0f0c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v4 = k;
		v9 = (l64(a0)[first(&v4) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v4, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(320u64 as u64));
			v16 = lda_u32(v15, v4);
			v17 = lda_u32(v15, v4);
			v19 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v17));
			v20 = add64(a0, splat64(324u64 as u64));
			v21 = lda_u32(v20, v4);
			v24 = add_r(v19, mul_r(mul_r(splat(8u32 as u32), v21), v16));
			v26 = lda_u32(add64(a0, splat64(328u64 as u64)), v4);
			v28 = add_r(v24, mul_r(splat(16u32 as u32), v26));
			v29 = lda_u32(v20, v4);
			v32 = add_r(v28, mul_r(mul_r(splat(8u32 as u32), v29), a1));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i26e04a302bdbed28(cx, fp.wrapping_add(0), v4, v9, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

