//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6f47a28a289279a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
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
		ie5d6eff62d2ed309(cx, fp.wrapping_add(22016), v109, a0, a1, a2, a3, a4, v61, v113.wrapping_sub(v114));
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
													v237 = i1b63e1d9ffc31b4e(cx, fp.wrapping_add(22016), v232, splat64(a0 as u64), v112, splat(v217 as u32));
													v238 = fla((fp as u64).wrapping_add(20480), 8);
													v239 = fla((fp as u64).wrapping_add(20736), 4);
													v589 = (fp as u64).wrapping_add(20736);
													ibc1bc672dbc33e3e(cx, fp.wrapping_add(22016), v232, splat64(a0 as u64), splat64(a1 as u64), v236, v237, v238, v589);
													v241 = ld64n((fp as u64).wrapping_add(20480) as u64);
													v242 = eq64(v241, v194);
													v243 = v242;
													v244 = and_r(v232, v243);
													v245 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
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
											v276 = i9c2b6f9e51659e84(cx, fp.wrapping_add(22016), v225, v275, 65536u64);
											{ let i = words1(v260); stj_u64(v225, ({ let w0 = l64(v276); let w1 = l64(v169); let mut _o = [0u64; 16]; let mut _m = bits(&v225); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									v368 = i2e2b30f4b5586a95(cx, fp.wrapping_add(22016), v359, splat64(a0 as u64), v112, v69, v590, v591);
									v369 = cne_r(v368, splat(4294967295u32 as u32));
									v370 = v369;
									v371 = and_r(v359, v370);
									v372 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v374 = and_r(v369, cne_r(v372, splat(4294967295u32 as u32)));
									v375 = v374;
									v376 = and_r(v359, v375);
									v377 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v378 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v381 = bsl_r(v359, and_r(v374, cne_r(v377, v378)), splat(if false { u32::MAX } else { 0 }));
									v384 = v381;
									break 'b47;
								} else {
									v384 = splat(if false { u32::MAX } else { 0 });
									break 'b47;
								}
							}
							v385 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v353, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							(v388, v389) = (v353, v384);
							'l51: loop {
								'b62: {
									v390 = any(&v388);
									if v390 {
										v398 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v399 = clt_r(v398, v118);
										v402 = and_r(v399, ceq_r(v389, R([vdupq_n_u32(0); 1])));
										v403 = and_r(v388, v402);
										v404 = any(&v403);
										if v404 {
											'b70: {
												v407 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v408 = cne_r(v407, v69);
												v409 = v408;
												v410 = and_r(v403, v409);
												v411 = any(&v410);
												if v411 {
													v414 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
													v415 = i1d982350b62235c8(cx, fp.wrapping_add(22016), v410, splat64(a0 as u64), v112, v414);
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
													v424 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
													v425 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v421) as u64 * 4)) as *const u32).read_unaligned();
													v426 = i5ccc31deff7c21b2(cx, fp.wrapping_add(22016), v421, splat64(a0 as u64), v112, v425);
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
												v436 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												{ let v = add_r(v436, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v433, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
								v468 = ibf4c80cc9448a805(cx, fp.wrapping_add(22016), v443, v463, bsl_w(v466, splat64(1u64 as u64), v462));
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
													v492 = i1d982350b62235c8(cx, fp.wrapping_add(22016), v488, splat64(a0 as u64), v112, splat(v476 as u32));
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
															v508 = i5ccc31deff7c21b2(cx, fp.wrapping_add(22016), v497, splat64(a0 as u64), v112, v476);
															v509 = lt64(splat64(0u64 as u64), v507);
															v512 = and_r(v509, lt64(v507, v508));
															v513 = and_r(v497, v512);
															v514 = any(&v513);
															if v514 {
																v522 = ibf4c80cc9448a805(cx, fp.wrapping_add(22016), v513, v477, v508);
																v524 = bsl_w(v513, ({ let w0 = l64(v522); let w1 = l64(v507); let mut _o = [0u64; 16]; let mut _m = bits(&v513); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v477);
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
														v578 = i22c8d78a84e7e239(cx, fp.wrapping_add(22016), v563, 8u64, v468);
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

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia718af72ff78e6e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v110: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v191: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v139: bool;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v200: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v134: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v340: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v227: u32;
	let mut v234: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v186: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v236: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v365: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v268: R<1>;
	let mut v289: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v307: R<1>;
	let mut v312: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	v7 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v27 = (l64(a0)[first(&v7) & 15] as u64);
	v29 = eq64(a0, splat64(v27 as u64));
	v30 = bic_r(v7, v29);
	v31 = (l64(a1)[first(&v7) & 15] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v7, v33);
	v35 = orr_r(v30, v34);
	v36 = any(&v35);
	if v36 {
		'b6: {
			v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v7);
			v40 = a1;
			v42 = sub64(v40, v39);
			v44 = lo::<1, 2>(({ let w0 = l64(v42); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
			v45 = add_r(v44, splat(40u32 as u32));
			v49 = lda_u32_o(add64(v39, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
			v50 = add_r(v44, splat(56u32 as u32));
			v54 = lda_u32_o(add64(v39, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
			v55 = add64(a0, splat64(340u64 as u64));
			v58 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v61 = lda_u32_o(add64(v39, cat_w(v45, R([vdupq_n_u32(0); 1]))), v7);
			sta_u32(v55, v7, (lo::<1, 2>(add64(v58, mul64(sx64(v61), splat64((4i64 as i64) as u64))))));
			v68 = cne_r(v54, splat(0u32 as u32));
			v69 = and_r(v7, v68);
			v70 = any(&v69);
			if v70 {
				v76 = cat_w(and_r(v50, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v79 = lda_u32_o(add64(v39, cat_w(v50, R([vdupq_n_u32(0); 1]))), v69);
				v83 = lo::<1, 2>(add64(v76, mul64(sx64(v79), splat64((8i64 as i64) as u64))));
				(v108, v109) = (v69, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v110 = any(&v108);
						if v110 {
							'b16: {
								v112 = clt_r(v109, v54);
								v113 = v112;
								v114 = and_r(v108, v113);
								v115 = any(&v114);
								if v115 {
									v122 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v109)), R([vdupq_n_u32(0); 1]))), v114);
									v123 = i49bc3e6e37ab0873(cx, fp.wrapping_add(4608), v114, a0, 0u32);
									v125 = bsl_r(v114, lt64s(v122, v123), v112);
									v128 = v125;
									break 'b16;
								} else {
									v128 = v112;
									break 'b16;
								}
							}
							v129 = v128;
							v130 = and_r(v108, v129);
							v131 = any(&v130);
							if v131 {
								v134 = bsl_r(v130, add_r(v109, splat(1u32 as u32)), v109);
								(v108, v109) = (v130, v134);
								continue 'l5;
							} else {
								(v137, v138) = (v69, v109);
								break 'b13;
							}
						} else {
							(v137, v138) = (v69, v109);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v139 = any(&v137);
							if v139 {
								'b32: {
									v164 = clt_r(v138, v54);
									v165 = v164;
									v166 = and_r(v137, v165);
									v167 = any(&v166);
									if v167 {
										v174 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v138)), R([vdupq_n_u32(0); 1]))), v166);
										v175 = i49bc3e6e37ab0873(cx, fp.wrapping_add(4608), v166, a0, 0u32);
										v177 = bsl_r(v166, eq64(v174, v175), v164);
										v180 = v177;
										break 'b32;
									} else {
										v180 = v164;
										break 'b32;
									}
								}
								v181 = v180;
								v182 = and_r(v137, v181);
								v183 = any(&v182);
								if v183 {
									v186 = bsl_r(v182, add_r(v138, splat(1u32 as u32)), v138);
									(v137, v138) = (v182, v186);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v142 = cgt_r(v109, splat(0u32 as u32));
						v143 = bic_r(v69, v142);
						v147 = mul64(cat_w(bsl_r(v143, splat(0u32 as u32), sub_r(v109, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v149 = mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
						v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
						v152 = lt64(v147, v150);
						v153 = bic_r(v69, v152);
						v156 = bsl_r(v69, bsl_r(v153, v49, (lo::<1, 2>(v147))), splat(0u32 as u32));
						v158 = lt64(v149, v150);
						v159 = bic_r(v69, v158);
						v162 = bsl_r(v69, bsl_r(v159, v49, (lo::<1, 2>(v149))), v49);
						(v86, v87) = (v162, v156);
						break 'b6;
					}
				}
			} else {
				(v86, v87) = (v49, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v89 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v7);
			v90 = add_r(v44, splat(72u32 as u32));
			v94 = lda_u32_o(add64(v39, cat_w(add_r(v90, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
			v95 = cne_r(v94, splat(0u32 as u32));
			v97 = and_r(v95, cle_r(v86, v94));
			v98 = v97;
			v99 = and_r(v7, v98);
			v100 = add64(a0, splat64(304u64 as u64));
			v101 = lda_u32(v100, v99);
			v104 = and_r(v97, cge_r(v101, v89));
			v105 = and_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				(v195, v196, v197) = (v105, 0u32, splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v198 = any(&v195);
						if v198 {
							v215 = clt_r(splat(v196 as u32), v89);
							v216 = and_r(v195, v215);
							v217 = any(&v216);
							if v217 {
								v220 = i49bc3e6e37ab0873(cx, fp.wrapping_add(4608), v216, a0, v196);
								v224 = bsl_w(v216, mul64(eor_r(v197, v220), splat64(15485907386658061715u64 as u64)), v197);
								if v217 {
									v227 = v196.wrapping_add(1u32);
									(v195, v196, v197) = (v216, v227, v224);
									continue 'l14;
								} else {
									v200 = v224;
									break 'b30;
								}
							} else {
								v200 = v197;
								break 'b30;
							}
						} else {
							v200 = v197;
							break 'b30;
						}
					}
					v203 = cat_w(and_r(v90, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v206 = lda_u32_o(add64(v39, cat_w(v90, R([vdupq_n_u32(0); 1]))), v105);
					v210 = lo::<1, 2>(add64(v203, mul64(sx64(v206), splat64((1i64 as i64) as u64))));
					v212 = lo::<1, 2>(shr64(v200, (56u64 as u32) % 64));
					(v230, v231, v232, v233) = (v105, v87, v86, v10);
					'l35: loop {
						'b47: {
							v234 = any(&v230);
							if v234 {
								v239 = clt_r(v231, v86);
								v240 = and_r(v230, v239);
								v241 = any(&v240);
								if v241 {
									'b57: {
										v247 = lda_u8(add64(v39, cat_w(add_r(v210, v231), R([vdupq_n_u32(0); 1]))), v240);
										v249 = ceq_r(v247, v212);
										v250 = v249;
										v251 = and_r(v240, v250);
										v252 = any(&v251);
										if v252 {
											v255 = ia876837575500a2e(cx, fp.wrapping_add(4608), v251, a0, v231, v89);
											v257 = bsl_r(v251, ceq_r(v255, splat((0i64 as i32) as u32)), v249);
											v260 = v257;
											break 'b57;
										} else {
											v260 = v249;
											break 'b57;
										}
									}
									v261 = v260;
									v262 = and_r(v240, v261);
									v263 = bsl_r(v262, v231, v232);
									v264 = orr_r(v233, v262);
									v265 = bic_r(v240, v264);
									v266 = any(&v265);
									if v266 {
										v268 = add_r(v231, splat(1u32 as u32));
										(v230, v231, v232, v233) = (v265, v268, v263, v264);
										continue 'l35;
									} else {
										v236 = v263;
										break 'b47;
									}
								} else {
									v236 = v232;
									break 'b47;
								}
							} else {
								v236 = v232;
								break 'b47;
							}
						}
						if v106 {
							'b64: {
								v272 = clt_r(v236, v86);
								v273 = and_r(v105, v272);
								v274 = any(&v273);
								if v274 {
									v277 = add_r(v236, splat(1u32 as u32));
									v278 = bsl_r(v273, v277, v236);
									(v287, v288) = (v273, v278);
									'l63: loop {
										'b71: {
											v289 = any(&v287);
											if v289 {
												v291 = clt_r(v288, v86);
												v292 = v291;
												v293 = and_r(v287, v292);
												v297 = lda_u8(add64(v39, cat_w(add_r(v210, v288), R([vdupq_n_u32(0); 1]))), v293);
												v301 = and_r(v291, ceq_r(v297, v212));
												v302 = and_r(v287, v301);
												v303 = any(&v302);
												if v303 {
													v307 = bsl_r(v302, add_r(v288, splat(1u32 as u32)), v288);
													(v287, v288) = (v302, v307);
													continue 'l63;
												} else {
													(v310, v311) = (v273, v288);
													break 'b71;
												}
											} else {
												(v310, v311) = (v273, v288);
												break 'b71;
											}
										}
										'l71: loop {
											v312 = any(&v310);
											if v312 {
												'b76: {
													v314 = cgt_r(v311, v277);
													v315 = v314;
													v316 = and_r(v310, v315);
													v317 = any(&v316);
													if v317 {
														v321 = ia876837575500a2e(cx, fp.wrapping_add(4608), v316, a0, sub_r(v311, splat(1u32 as u32)), v89);
														v323 = bsl_r(v316, cne_r(v321, splat((0i64 as i32) as u32)), v314);
														v326 = v323;
														break 'b76;
													} else {
														v326 = v314;
														break 'b76;
													}
												}
												v327 = v326;
												v328 = and_r(v310, v327);
												v329 = any(&v328);
												if v329 {
													v332 = bsl_r(v328, sub_r(v311, splat(1u32 as u32)), v311);
													(v310, v311) = (v328, v332);
													continue 'l71;
												} else {
													v281 = v311;
													break 'b64;
												}
											} else {
												v281 = v311;
												break 'b64;
											}
										}
									}
								} else {
									v281 = v236;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v105, v236);
							sta_u32(add64(a0, splat64(332u64 as u64)), v105, v281);
							v191 = v105;
							break 'b15;
						} else {
							v191 = v10;
							break 'b15;
						}
					}
				}
			} else {
				v191 = v10;
				break 'b15;
			}
		}
		v192 = bic_r(v7, v191);
		v193 = any(&v192);
		if v193 {
			(v337, v338, v339) = (v192, v87, v86);
			'l31: loop {
				'b44: {
					v340 = any(&v337);
					if v340 {
						v343 = clt_r(v338, v339);
						v344 = and_r(v337, v343);
						v345 = any(&v344);
						if v345 {
							v350 = add_r(v338, R([{ let r = 0usize; vshlq_u32(sub_r(v339, v338).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
							v351 = lda_u32(v100, v344);
							v352 = ia876837575500a2e(cx, fp.wrapping_add(4608), v344, a0, v350, v351);
							v354 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v352.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v355 = and_r(v344, v354);
							v356 = bic_r(v344, v354);
							v358 = bsl_r(v355, add_r(v350, splat(1u32 as u32)), v338);
							v359 = bsl_r(v356, v350, v339);
							v360 = bic_r(v344, v191);
							(v337, v338, v339) = (v360, v358, v359);
							continue 'l31;
						} else {
							(v363, v364) = (v192, v338);
							break 'b44;
						}
					} else {
						(v363, v364) = (v192, v338);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v365 = any(&v363);
						if v365 {
							'b60: {
								v372 = clt_r(v364, v49);
								v373 = v372;
								v374 = and_r(v363, v373);
								v375 = any(&v374);
								if v375 {
									v378 = lda_u32(v100, v374);
									v379 = ia876837575500a2e(cx, fp.wrapping_add(4608), v374, a0, v364, v378);
									v381 = bsl_r(v374, ceq_r(v379, splat((0i64 as i32) as u32)), v372);
									v384 = v381;
									break 'b60;
								} else {
									v384 = v372;
									break 'b60;
								}
							}
							v385 = v384;
							v386 = and_r(v363, v385);
							v387 = any(&v386);
							if v387 {
								v390 = bsl_r(v386, add_r(v364, splat(1u32 as u32)), v364);
								v391 = bic_r(v386, v191);
								(v363, v364) = (v391, v390);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v192, v338);
					sta_u32(add64(a0, splat64(332u64 as u64)), v192, v364);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i83a4653e9c6f9afa(cx, fp.wrapping_add(0), v7, v27, v31);
		return ;
	}
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia72c65680ae0b539(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v22: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v35: u64;
	'b5: {
		v1 = k;
		v8 = (fp as u64).wrapping_add(3072);
		iaef2c3c450e2d1b7(cx, fp.wrapping_add(17408), v1, a0, 32u32, v8);
		v10 = id7c9750a41192555(cx, fp.wrapping_add(17408), v1, v8);
		if ((v10 >= 2u64)) {
			if ((((a1 as u64)) <= v10)) {
				v17 = (fp as u64).wrapping_add(11264);
				v18 = (fp as u64).wrapping_add(30720);
				i973a9596dca7846a(cx, fp.wrapping_add(17408), v1, v8, a1, v17.wrapping_sub(v18));
				v22 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v22 == 5u32)) {
					v34 = (fp as u64).wrapping_add(15360);
					v35 = a2.wrapping_add(v34);
					core::ptr::copy((v17 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v26 = (fp as u64).wrapping_add(11264);
	v27 = (fp as u64).wrapping_add(30208);
	i64e0b93a36bad140(cx, fp.wrapping_add(17408), v1, v8, v26.wrapping_sub(v27));
	v30 = (fp as u64).wrapping_add(15360);
	v31 = a2.wrapping_add(v30);
	core::ptr::copy((v26 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	return ;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia787b76ac43c9e6d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = i96c1eee3f027d1d0(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	i66d9b3ba0075fbd4(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i005962bb8fe9c4a7(cx, fp.wrapping_add(9728), v0, v6, a2, splat(a3 as u32));
	return v11;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8151a47148cde11(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i6dae2fe2383a3799(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia828c0ba2f5673d3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v142: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v236: R<1>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v28, v15);
				v32 = v31;
				v33 = i954aa980acc44301(cx, fp.wrapping_add(4608), v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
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
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i954aa980acc44301(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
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
			v55 = i954aa980acc44301(cx, fp.wrapping_add(4608), v28, v15);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i954aa980acc44301(cx, fp.wrapping_add(4608), v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = i954aa980acc44301(cx, fp.wrapping_add(4608), v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i954aa980acc44301(cx, fp.wrapping_add(4608), v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 2]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i954aa980acc44301(cx, fp.wrapping_add(4608), v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i954aa980acc44301(cx, fp.wrapping_add(4608), v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i954aa980acc44301(cx, fp.wrapping_add(4608), v206, v15);
												v211 = v210;
												v212 = i954aa980acc44301(cx, fp.wrapping_add(4608), v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64_o(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia84e83e917360ebc(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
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
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `cache_index_room`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8711518e2e235a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia876837575500a2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(340u64 as u64)), v0);
			v21 = lda_u32_o(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = id1504c1435e8ce25(cx, fp.wrapping_add(1536), v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4a86944f0665ee75(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia897367d8419c3de(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v30 = a2;
			break 'b3;
		} else {
			v22 = ceq_r(a2, splat(0u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = ceq_r(a2, splat(1u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = bsl_r(v23, bsl_r(v26, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `ch_rank_of`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ff836df03289b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v101: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v148: R<1>;
	let mut v182: bool;
	let mut v194: bool;
	let mut v184: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v210: u64;
	let mut v211: u32;
	let mut v213: bool;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v216: u32;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v281: bool;
	let mut v229: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v308: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v325: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v385: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v387: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v370: R<1>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v425: R<1>;
	let mut v426: u32;
	let mut v427: R<1>;
	let mut v421: R<1>;
	let mut v428: bool;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v537: R<1>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v445: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v482: u32;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v478: u32;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v509: R<1>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v510: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v534: u32;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	'b3: {
		v6 = k;
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a2, splat(0u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v34), 1);
		v39 = sx64(v37);
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v40), 1);
		v44 = cne_r(v43, splat(1u32 as u32));
		v45 = v44;
		v46 = bic_r(v6, v45);
		v47 = any(&v46);
		if v47 {
			v49 = R([{ let r = 0usize; vpopcntq_u32(a6.0[r]) }]);
			v51 = bsl_r(v46, cne_r(v49, splat(1u32 as u32)), v44);
			v54 = v51;
			break 'b3;
		} else {
			v54 = v44;
			break 'b3;
		}
	}
	'b7: {
		v58 = orr_r(v54, cne_r(a7, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(a5.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))));
		v62 = orr_r(v58, cge_r(add_r(a5, splat(1u32 as u32)), splat(16u32 as u32)));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			v68 = ceq_r(a6, splat(0u32 as u32));
			v69 = bic_r(v64, v68);
			v72 = R([{ let r = 0usize; vclzq_u32(and_r(a6, sub_r(splat(0u32 as u32), a6)).0[r]) }]);
			v74 = bsl_r(v69, sub_r(splat(31u32 as u32), v72), splat(32u32 as u32));
			v75 = add_r(a2, splat(56u32 as u32));
			v77 = add_r(v75, mul_r(splat(8u32 as u32), v74));
			v80 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v64, v77), 1);
			v81 = fla((fp as u64).wrapping_add(9984), 384);
			v82 = fla((fp as u64).wrapping_add(96512), 384);
			v83 = (fp as u64).wrapping_add(96512);
			v84 = (fp as u64).wrapping_add(153088);
			v85 = v83.wrapping_sub(v84);
			i494d6f761e93c99b(cx, fp.wrapping_add(121344), v64, a0, v33, 0u32, a3, 1u32, a4, v85);
			v87 = fla((fp as u64).wrapping_add(109056), 384);
			cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v64, 384);
			v89 = fla((fp as u64).wrapping_add(22272), 4);
			cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(96512), &v64, 384);
			v92 = id8de6f534f9a2dfd(cx, fp.wrapping_add(89088), v64, v81);
			(v97, v98, v99, v100) = (v64, v92, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v101 = any(&v97);
					if v101 {
						v113 = cne_r(v98, splat(4294967295u32 as u32));
						v114 = and_r(v97, v113);
						v115 = any(&v114);
						if v115 {
							'b17: {
								v118 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v114, a0, splat(v33 as u32), v98, splat(2u32 as u32));
								v119 = eq64(v118, v39);
								v120 = v119;
								v121 = and_r(v114, v120);
								v122 = any(&v121);
								if v122 {
									v125 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v121, a0, splat(v33 as u32), v98, splat(3u32 as u32));
									v127 = bsl_r(v121, ge64s(v125, splat64((0i64 as i64) as u64)), v119);
									v130 = v127;
									break 'b17;
								} else {
									v130 = v119;
									break 'b17;
								}
							}
							'b23: {
								v131 = v130;
								v132 = and_r(v114, v131);
								v133 = any(&v132);
								if v133 {
									v135 = i91c7a40786c0b1a3(cx, fp.wrapping_add(89088), v132, a0, a1, a3, a4, v98, v80);
									v136 = bsl_r(v132, v135, v130);
									v139 = v136;
									break 'b23;
								} else {
									v139 = v130;
									break 'b23;
								}
							}
							v140 = v139;
							v141 = and_r(v114, v140);
							v143 = bsl_r(v141, add_r(v99, splat(1u32 as u32)), v99);
							v144 = bsl_r(v141, v98, v100);
							v145 = bic_r(v114, v63);
							v146 = any(&v145);
							if v146 {
								v148 = id8de6f534f9a2dfd(cx, fp.wrapping_add(89088), v145, v81);
								(v97, v98, v99, v100) = (v145, v148, v143, v144);
								continue 'l6;
							} else {
								(v103, v104) = (v143, v144);
								break 'b12;
							}
						} else {
							(v103, v104) = (v99, v100);
							break 'b12;
						}
					} else {
						(v103, v104) = (v99, v100);
						break 'b12;
					}
				}
				v106 = cne_r(v103, splat(1u32 as u32));
				v107 = and_r(v64, v106);
				v108 = orr_r(v63, v107);
				v109 = bic_r(v64, v108);
				v110 = any(&v109);
				if v110 {
					'b22: {
						v151 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v109, a0, splat(v33 as u32), v104, splat(3u32 as u32));
						v152 = ib1c45eee33ebe147(cx, fp.wrapping_add(89088), v109, a0, v33, v104, 4u32);
						v154 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v156 = ne64(v152, splat64(((v154 as i64)) as u64));
						v157 = v156;
						v158 = bic_r(v109, v157);
						v159 = any(&v158);
						if v159 {
							v162 = ibf29c35abedc7812(cx, fp.wrapping_add(89088), v158, a0, a3, a4, v39, v151);
							v164 = bsl_r(v158, cne_r(v162, splat(2u32 as u32)), v156);
							v167 = v164;
							break 'b22;
						} else {
							v167 = v156;
							break 'b22;
						}
					}
					v170 = orr_r(v167, ge64s(v151, splat64((64i64 as i64) as u64)));
					v171 = and_r(v109, v170);
					v172 = orr_r(v108, v171);
					v173 = bic_r(v109, v172);
					v174 = any(&v173);
					if v174 {
						v176 = ib1c45eee33ebe147(cx, fp.wrapping_add(89088), v173, a0, v33, v104, 5u32);
						(v179, v180, v181) = (v173, 0u32, splat(4294967295u32 as u32));
						'l28: loop {
							'b33: {
								v182 = any(&v179);
								if v182 {
									'b34: {
										v194 = (v180 < 6u32);
										if v194 {
											v198 = bsl_r(v179, ceq_r(v181, splat(4294967295u32 as u32)), splat(if v194 { u32::MAX } else { 0 }));
											v201 = v198;
											break 'b34;
										} else {
											v201 = splat(if v194 { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v202 = v201;
									v203 = and_r(v179, v202);
									v204 = any(&v203);
									if v204 {
										'b45: {
											v210 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v180))) as u64)));
											v211 = (((v210 as u64)) as *const u32).read_unaligned();
											v213 = (((v211 as i64)) != (0i64 as i64));
											if v213 {
												v216 = (((v210 as u64)) as *const u32).read_unaligned();
												v219 = bsl_r(v203, eq64(splat64(((v216 as i64)) as u64), v176), splat(if v213 { u32::MAX } else { 0 }));
												v222 = v219;
												break 'b45;
											} else {
												v222 = splat(if v213 { u32::MAX } else { 0 });
												break 'b45;
											}
										}
										v223 = v222;
										v224 = and_r(v203, v223);
										v225 = bsl_r(v224, splat(v180 as u32), v181);
										v226 = bic_r(v203, v172);
										v227 = any(&v226);
										if v227 {
											v229 = v180.wrapping_add(1u32);
											(v179, v180, v181) = (v226, v229, v225);
											continue 'l28;
										} else {
											v184 = v225;
											break 'b33;
										}
									} else {
										v184 = v181;
										break 'b33;
									}
								} else {
									v184 = v181;
									break 'b33;
								}
							}
							v185 = clt_r(v184, splat(2u32 as u32));
							v188 = orr_r(v185, cgt_r(v184, splat(5u32 as u32)));
							v189 = and_r(v173, v188);
							v190 = orr_r(v172, v189);
							v191 = bic_r(v173, v190);
							v192 = any(&v191);
							if v192 {
								v232 = fla((fp as u64).wrapping_add(35072), 8);
								v233 = ib56d2e35cdc7a906(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(0u32 as u32), v232);
								v234 = fla((fp as u64).wrapping_add(35328), 8);
								v235 = ib56d2e35cdc7a906(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(1u32 as u32), v234);
								v236 = cne_r(v233, splat(1u32 as u32));
								v239 = orr_r(v236, cne_r(v235, splat(1u32 as u32)));
								v240 = and_r(v191, v239);
								v241 = orr_r(v190, v240);
								v242 = bic_r(v191, v241);
								v243 = any(&v242);
								if v243 {
									v246 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v247 = eq64(v246, v80);
									v248 = v247;
									v249 = and_r(v242, v248);
									v250 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v253 = and_r(v247, ne64(v250, v80));
									v254 = and_r(v242, v253);
									v255 = bic_r(v242, v253);
									v256 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v257 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v258 = eq64(v257, v80);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v264 = and_r(v258, ne64(v261, v80));
									v265 = and_r(v255, v264);
									v266 = bic_r(v255, v264);
									v267 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									v268 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v269 = bsl_w(v265, v268, v256);
									v270 = orr_r(v241, v266);
									v271 = bic_r(v242, v270);
									v272 = any(&v271);
									if v272 {
										(v277, v278, v279, v280) = (v271, 0u32, splat(0u32 as u32), v270);
										'l46: loop {
											'b53: {
												v281 = any(&v277);
												if v281 {
													v289 = clt_r(splat(v278 as u32), a5);
													v290 = and_r(v277, v289);
													v291 = any(&v290);
													if v291 {
														v294 = 8u32.wrapping_mul(v278);
														v295 = add_r(v75, splat(v294 as u32));
														v298 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v290, v295), 1);
														v300 = eq64(v298, v269);
														v301 = and_r(v290, v300);
														v302 = bsl_r(v301, splat(0u32 as u32), v279);
														v303 = orr_r(v280, v301);
														v304 = bic_r(v290, v303);
														v305 = any(&v304);
														if v305 {
															v308 = v278.wrapping_add(1u32);
															(v277, v278, v279, v280) = (v304, v308, v302, v303);
															continue 'l46;
														} else {
															(v283, v284) = (v303, v302);
															break 'b53;
														}
													} else {
														(v283, v284) = (v280, v279);
														break 'b53;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b53;
												}
											}
											v285 = bic_r(v271, v283);
											v286 = any(&v285);
											if v286 {
												v311 = fla((fp as u64).wrapping_add(37120), 384);
												i494d6f761e93c99b(cx, fp.wrapping_add(121344), v285, a0, v33, 0u32, a3, 1u32, a4, v85);
												cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v285, 384);
												v314 = fla((fp as u64).wrapping_add(49408), 4);
												cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(96512), &v285, 384);
												v317 = id8de6f534f9a2dfd(cx, fp.wrapping_add(89088), v285, v311);
												(v320, v321, v322) = (v285, v317, splat(if false { u32::MAX } else { 0 }));
												'l58: loop {
													'b63: {
														v323 = any(&v320);
														if v323 {
															v334 = cne_r(v321, splat(4294967295u32 as u32));
															v337 = and_r(v334, ceq_r(v322, R([vdupq_n_u32(0); 1])));
															v338 = and_r(v320, v337);
															v339 = any(&v338);
															if v339 {
																'b68: {
																	v342 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v338, a0, splat(v33 as u32), v321, splat(2u32 as u32));
																	v343 = eq64(v342, v39);
																	v344 = v343;
																	v345 = and_r(v338, v344);
																	v346 = any(&v345);
																	if v346 {
																		v349 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v345, a0, splat(v33 as u32), v321, splat(3u32 as u32));
																		v351 = bsl_r(v345, ge64s(v349, splat64((0i64 as i64) as u64)), v343);
																		v354 = v351;
																		break 'b68;
																	} else {
																		v354 = v343;
																		break 'b68;
																	}
																}
																'b74: {
																	v356 = and_r(v354, cne_r(v321, v104));
																	v357 = v356;
																	v358 = and_r(v338, v357);
																	v359 = any(&v358);
																	if v359 {
																		v361 = i90b4ba798d917c0e(cx, fp.wrapping_add(89088), v358, a0, a1, a3, a4, v321, v269);
																		v362 = bsl_r(v358, v361, v356);
																		v365 = v362;
																		break 'b74;
																	} else {
																		v365 = v356;
																		break 'b74;
																	}
																}
																v366 = bsl_r(v338, v365, v322);
																v367 = bic_r(v338, v283);
																v368 = any(&v367);
																if v368 {
																	v370 = id8de6f534f9a2dfd(cx, fp.wrapping_add(89088), v367, v311);
																	(v320, v321, v322) = (v367, v370, v366);
																	continue 'l58;
																} else {
																	v325 = v366;
																	break 'b63;
																}
															} else {
																v325 = v322;
																break 'b63;
															}
														} else {
															v325 = v322;
															break 'b63;
														}
													}
													v327 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
													v328 = and_r(v285, v327);
													v329 = bsl_r(v328, splat(0u32 as u32), v284);
													v330 = orr_r(v283, v328);
													v331 = bic_r(v285, v330);
													v332 = any(&v331);
													if v332 {
														v373 = fla((fp as u64).wrapping_add(61952), 384);
														i494d6f761e93c99b(cx, fp.wrapping_add(121344), v331, a0, v33, 0u32, a3, 1u32, a4, v85);
														cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v331, 384);
														v376 = fla((fp as u64).wrapping_add(74240), 4);
														cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(96512), &v331, 384);
														v379 = id8de6f534f9a2dfd(cx, fp.wrapping_add(89088), v331, v373);
														(v382, v383, v384) = (v331, v379, a5);
														'l69: loop {
															'b77: {
																v385 = any(&v382);
																if v385 {
																	v390 = cne_r(v383, splat(4294967295u32 as u32));
																	v391 = and_r(v382, v390);
																	v392 = any(&v391);
																	if v392 {
																		'b84: {
																			v395 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v391, a0, splat(v33 as u32), v383, splat(2u32 as u32));
																			v396 = ne64(v395, v39);
																			v397 = v396;
																			v398 = bic_r(v391, v397);
																			v399 = any(&v398);
																			if v399 {
																				v402 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v398, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v404 = bsl_r(v398, lt64s(v402, splat64((0i64 as i64) as u64)), v396);
																				v407 = v404;
																				break 'b84;
																			} else {
																				v407 = v396;
																				break 'b84;
																			}
																		}
																		'b90: {
																			v410 = orr_r(v407, ceq_r(v383, v104));
																			v411 = and_r(v391, v410);
																			v412 = bic_r(v391, v411);
																			v413 = bic_r(v412, v330);
																			v414 = any(&v413);
																			if v414 {
																				v416 = ib1c45eee33ebe147(cx, fp.wrapping_add(89088), v413, a0, v33, v383, 4u32);
																				v417 = i5784cd38968006d9(cx, fp.wrapping_add(96768), v413, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v418 = ibf29c35abedc7812(cx, fp.wrapping_add(89088), v413, a0, a3, a4, v39, v417);
																				(v425, v426, v427) = (v413, 0u32, v384);
																				'l89: loop {
																					v428 = any(&v425);
																					if v428 {
																						v431 = clt_r(splat(v426 as u32), v418);
																						v432 = and_r(v425, v431);
																						v433 = any(&v432);
																						if v433 {
																							v436 = fla((fp as u64).wrapping_add(87552), 8);
																							v437 = ib56d2e35cdc7a906(cx, fp.wrapping_add(89088), v432, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v383, splat(v426 as u32), v436);
																							(v440, v441, v442) = (v432, 0u32, splat(if false { u32::MAX } else { 0 }));
																							'l97: loop {
																								'b102: {
																									v443 = any(&v440);
																									if v443 {
																										v453 = clt_r(splat(v441 as u32), a5);
																										v454 = and_r(v440, v453);
																										v455 = any(&v454);
																										if v455 {
																											'b107: {
																												v458 = v442;
																												v459 = bic_r(v454, v458);
																												v460 = any(&v459);
																												if v460 {
																													v463 = 8u32.wrapping_mul(v441);
																													v464 = add_r(v75, splat(v463 as u32));
																													v467 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v459, v464), 1);
																													v468 = ld64n((fp as u64).wrapping_add(87552) as u64);
																													v470 = bsl_r(v459, eq64(v467, v468), v442);
																													v473 = v470;
																													break 'b107;
																												} else {
																													v473 = v442;
																													break 'b107;
																												}
																											}
																											v474 = bsl_r(v454, v473, v442);
																											v475 = bic_r(v454, v330);
																											v476 = any(&v475);
																											if v476 {
																												v478 = v441.wrapping_add(1u32);
																												(v440, v441, v442) = (v475, v478, v474);
																												continue 'l97;
																											} else {
																												v445 = v474;
																												break 'b102;
																											}
																										} else {
																											v445 = v442;
																											break 'b102;
																										}
																									} else {
																										v445 = v442;
																										break 'b102;
																									}
																								}
																								'b108: {
																									v446 = bic_r(v432, v330);
																									v447 = ceq_r(v437, splat(6u32 as u32));
																									v448 = v447;
																									v449 = and_r(v446, v448);
																									v450 = any(&v449);
																									if v450 {
																										v482 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
																										v485 = bsl_r(v449, eq64(v416, splat64(((v482 as i64)) as u64)), v447);
																										v488 = v485;
																										break 'b108;
																									} else {
																										v488 = v447;
																										break 'b108;
																									}
																								}
																								'b115: {
																									v489 = v488;
																									v490 = and_r(v446, v489);
																									v491 = bic_r(v446, v489);
																									v493 = bsl_r(v490, add_r(v427, splat(1u32 as u32)), v427);
																									v494 = any(&v491);
																									if v494 {
																										'b116: {
																											v496 = ceq_r(v437, splat(1u32 as u32));
																											v497 = v496;
																											v498 = and_r(v491, v497);
																											v499 = ld64n((fp as u64).wrapping_add(87552) as u64);
																											v501 = and_r(v496, ne64(v499, v269));
																											v503 = and_r(v501, ceq_r(v445, R([vdupq_n_u32(0); 1])));
																											v504 = v503;
																											v505 = and_r(v491, v504);
																											v506 = any(&v505);
																											if v506 {
																												v512 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v513 = i90b4ba798d917c0e(cx, fp.wrapping_add(89088), v505, a0, a1, a3, a4, v383, v512);
																												v514 = bsl_r(v505, v513, v503);
																												v517 = v514;
																												break 'b116;
																											} else {
																												v517 = v503;
																												break 'b116;
																											}
																										}
																										'b121: {
																											v518 = v517;
																											v519 = and_r(v491, v518);
																											v520 = any(&v519);
																											if v520 {
																												v522 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v523 = i90e8b9912876ce6e(cx, fp.wrapping_add(89088), v519, a0, a1, a3, a4, v39, v104, v383, v426, v522);
																												v525 = bsl_r(v519, ceq_r(v523, R([vdupq_n_u32(0); 1])), v517);
																												v528 = v525;
																												break 'b121;
																											} else {
																												v528 = v517;
																												break 'b121;
																											}
																										}
																										v529 = v528;
																										v530 = and_r(v491, v529);
																										v532 = bsl_r(v530, add_r(v493, splat(1u32 as u32)), v493);
																										v509 = v532;
																										break 'b115;
																									} else {
																										v509 = v493;
																										break 'b115;
																									}
																								}
																								v510 = any(&v446);
																								if v510 {
																									v534 = v426.wrapping_add(1u32);
																									(v425, v426, v427) = (v446, v534, v509);
																									continue 'l89;
																								} else {
																									v421 = v509;
																									break 'b90;
																								}
																							}
																						} else {
																							v421 = v427;
																							break 'b90;
																						}
																					} else {
																						v421 = v427;
																						break 'b90;
																					}
																				}
																			} else {
																				v421 = v384;
																				break 'b90;
																			}
																		}
																		v422 = bic_r(v391, v330);
																		v423 = any(&v422);
																		if v423 {
																			v537 = id8de6f534f9a2dfd(cx, fp.wrapping_add(89088), v422, v373);
																			(v382, v383, v384) = (v422, v537, v421);
																			continue 'l69;
																		} else {
																			v387 = v421;
																			break 'b77;
																		}
																	} else {
																		v387 = v384;
																		break 'b77;
																	}
																} else {
																	v387 = v384;
																	break 'b77;
																}
															}
															if v332 {
																v541 = cgt_r(v387, splat(16u32 as u32));
																v542 = and_r(v331, v541);
																v543 = bsl_r(v542, splat(0u32 as u32), v329);
																v544 = orr_r(v330, v542);
																v545 = bic_r(v331, v544);
																v546 = any(&v545);
																if v546 {
																	v550 = add_r(v75, mul_r(splat(8u32 as u32), a5));
																	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v550, 1, v545, v269);
																	v554 = v267;
																	v555 = bic_r(v545, v554);
																	v557 = orr_r(v184, bsl_r(v555, splat(0u32 as u32), splat(8u32 as u32)));
																	v560 = orr_r(v557, R([{ let r = 0usize; vshlq_u32((lo::<1, 2>(v151)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]));
																	v562 = orr_r(v560, R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))) }]));
																	v565 = bsl_r(v545, orr_r(v562, R([{ let r = 0usize; vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), v543);
																	v95 = v565;
																	break 'b7;
																} else {
																	v95 = v543;
																	break 'b7;
																}
															} else {
																v95 = v329;
																break 'b7;
															}
														}
													} else {
														v95 = v329;
														break 'b7;
													}
												}
											} else {
												v95 = v284;
												break 'b7;
											}
										}
									} else {
										v95 = splat(0u32 as u32);
										break 'b7;
									}
								} else {
									v95 = splat(0u32 as u32);
									break 'b7;
								}
							} else {
								v95 = splat(0u32 as u32);
								break 'b7;
							}
						}
					} else {
						v95 = splat(0u32 as u32);
						break 'b7;
					}
				} else {
					v95 = splat(0u32 as u32);
					break 'b7;
				}
			}
		} else {
			v95 = splat(0u32 as u32);
			break 'b7;
		}
	}
	return v95;
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia94103670b3c8b84(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	v0 = k;
	v8 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)) % ((w1[j] as u32))) as u32); j += 1; } _o }) };
	v9 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)) / ((w1[j] as u32))) as u32); j += 1; } _o }) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = { let w0 = words1(v9); let w1 = words1(v11); let mut _o = [0u32; 16]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v13 = lda_u32(v10, v0);
	v14 = { let w0 = words1(v9); let w1 = words1(v13); let mut _o = [0u32; 16]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i25ac6410c62016d6(cx, fp.wrapping_add(14336), v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((fp as u64).wrapping_add(12544), 32);
			v26 = (l64(v15)[first(&v22) & 15] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				v33 = (fp as u64).wrapping_add(12544);
				v34 = (fp as u64).wrapping_add(19456);
				i8394d602ce7bd8b8(cx, fp.wrapping_add(14336), v22, v15, v14, v8, v12, v33.wrapping_sub(v34));
				break 'b5;
			} else {
				v38 = (fp as u64).wrapping_add(12544);
				v39 = (fp as u64).wrapping_add(19456);
				icc7e6635b40f0a1d(cx, fp.wrapping_add(14336), v22, v26, v14, v8, v12, v38.wrapping_sub(v39));
				break 'b5;
			}
		}
		v43 = fla((fp as u64).wrapping_add(14336), 104);
		cpy(at((fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v45 = fla((fp as u64).wrapping_add(14376), 104);
		v46 = ld_u32(((fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v47 = fla((fp as u64).wrapping_add(14432), 104);
		v48 = ld_u32(((fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		ia5449d79cccf66a8(cx, fp.wrapping_add(14336), v22, a0, v25, add_r(v46, mul_r(add_r(mul_r(add_r(mul_r(v14, v48), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97eb7abfe363e4f(cx: Cx) {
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
	i21433b1fecab5964(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9ce62b62c08e78d(cx: Cx) {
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
	i2dd4e663f5057cd6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

