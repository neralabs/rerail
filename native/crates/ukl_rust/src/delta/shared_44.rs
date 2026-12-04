//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `pl_fold`, called.
pub(super) unsafe fn i63058bc887d36920(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v29: u64;
	let mut v41: i64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v126: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v300: bool;
	let mut v208: bool;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v295: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v337: R<2>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: R<2>;
	let mut v257: R<2>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v360: bool;
	let mut v381: R<4>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v445: R<2>;
	let mut v386: bool;
	let mut v447: R<2>;
	let mut v450: R<4>;
	let mut v451: R<2>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v388: R<2>;
	let mut v478: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v509: u32;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v519: R<4>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v422: R<2>;
	let mut v423: u32;
	let mut v424: R<4>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v530: R<4>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v573: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v549: R<4>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v584: R<4>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v434: R<2>;
	let mut v590: R<2>;
	v10 = k;
	v29 = 0u64;
	v41 = 0i64;
	v47 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v51 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v53 = add_r(splat(v51 as u32), mul_r(splat(4u32 as u32), a4));
	v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v53), 1);
	v57 = add_r(v49, splat(416u32 as u32));
	v59 = add64(splat64(a3 as u64), cat_w(v57, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v57); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v61 = add_r(v56, splat(16u32 as u32));
	v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v61), 1);
	v65 = add_r(v56, splat(20u32 as u32));
	v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v65), 1);
	v69 = add_r(v56, splat(36u32 as u32));
	v72 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v69), 1);
	v73 = add_r(v56, splat(24u32 as u32));
	v76 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v73), 1);
	v77 = ceq_r(v68, splat(0u32 as u32));
	v78 = v77;
	v79 = bic_r(v10, v78);
	v82 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v72)), splat(12u32 as u32));
	v85 = ld_u32(base_on(&v79, 0u64.wrapping_add((a1 as u64))), ix_on(v79, v82), 1);
	v88 = orr_r(v77, cne_r(v85, splat(0u32 as u32)));
	v89 = and_r(v10, v88);
	v90 = bic_r(v10, v89);
	v91 = any(&v90);
	if v91 {
		v93 = fla(cx.fp as u64 + 9472, 64);
		v94 = fla(cx.fp as u64 + 11520, 64);
		ia7ea4818c84da078(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v90, a0, a1, a2, a3, a4, v56);
		v96 = fla(cx.fp as u64 + 28672, 64);
		cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v90, 64);
		cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v90, 64);
		v99 = add_r(v49, splat(424u32 as u32));
		v100 = add_r(v99, splat(0u32 as u32));
		v103 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v90, v100), 1);
		v105 = ne64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v106 = add_r(v99, splat(4u32 as u32));
		v109 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v90, v106), 1);
		v110 = add_r(v56, splat(48u32 as u32));
		(v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123) = (v90, splat(0u32 as u32), splat64(v29 as u64), splat64(v29 as u64), splat64(0u64 as u64), splat64(v29 as u64), v110, splat64(v41 as u64), splat64(v41 as u64), splat64(v29 as u64), splat64(v29 as u64));
		'l3: loop {
			'b8: {
				v124 = any(&v113);
				if v124 {
					v128 = clt_r(v114, v76);
					v129 = clt_r(v114, splat(64u32 as u32));
					v131 = and_r(v128, v129);
					v132 = and_r(v113, v131);
					v133 = any(&v132);
					if v133 {
						'b13: {
							v136 = v129;
							v137 = and_r(v132, v136);
							v138 = bic_r(v132, v136);
							v139 = mul_r(splat(4u32 as u32), v114);
							v140 = add_r(v99, v139);
							v143 = ld_u32(base_on(&v137, 0u64.wrapping_add((a3 as u64))), ix_on(v137, v140), 1);
							v146 = bsl_w(v138, splat64(0u64 as u64), bsl_w(v137, cat_w(v143, R([vdupq_n_u32(0); 2])), v115));
							v147 = bsl_w(v132, v146, v116);
							v149 = add_r(add_r(v49, splat(680u32 as u32)), v139);
							v152 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v132, v149), 1);
							v153 = cat_w(v152, R([vdupq_n_u32(0); 2]));
							v155 = lt64(splat64(0u64 as u64), v147);
							v156 = and_r(v132, v155);
							v157 = any(&v156);
							if v157 {
								v160 = add64(v147, v153);
								v162 = v117;
								v163 = add64(v162, v160);
								v165 = lt64(v163, v162);
								v166 = and_r(v156, v165);
								v167 = bic_r(v156, v165);
								v169 = bsl_w(v167, v163, bsl_w(v166, splat64(18446744073709551615u64 as u64), v118));
								v170 = bsl_w(v156, v169, v117);
								v171 = add_r(v119, splat(16u32 as u32));
								v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v156, v171), 1);
								v176 = sx64(v174);
								v177 = add_r(v119, splat(20u32 as u32));
								v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v156, v177), 1);
								v182 = sx64(v180);
								(v203, v204, v205, v206, v207) = (v156, splat(0u32 as u32), splat(4294967295u32 as u32), v120, v121);
								'l12: loop {
									'b25: {
										v208 = any(&v203);
										if v208 {
											v219 = fla(cx.fp as u64 + 9524, 64);
											v220 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
											v221 = clt_r(v204, v220);
											v224 = and_r(v221, ceq_r(v205, splat(4294967295u32 as u32)));
											v225 = and_r(v203, v224);
											v226 = any(&v225);
											if v226 {
												'b35: {
													v229 = fla(cx.fp as u64 + 9496, 64);
													v230 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 64);
													v231 = fla(cx.fp as u64 + 9504, 64);
													v232 = ld_u64(((cx.fp as u64 + 9504)) as *const u8, iota(0), 64);
													v233 = i048f4c2c1315465d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v225, a0, v230, v232, v204);
													v234 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v225, a0, v47, v233, 2u32);
													v235 = bsl_w(v225, v234, v206);
													v236 = eq64(v235, v176);
													v237 = v236;
													v238 = and_r(v225, v237);
													v239 = any(&v238);
													if v239 {
														v242 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v238, a0, v47, v233, 3u32);
														v243 = bsl_w(v238, v242, v207);
														v245 = bsl_r(v238, eq64(v243, v182), v236);
														(v248, v249) = (v245, v243);
														break 'b35;
													} else {
														(v248, v249) = (v236, v207);
														break 'b35;
													}
												}
												v250 = v248;
												v251 = and_r(v225, v250);
												v252 = bsl_r(v251, v204, v205);
												v253 = bic_r(v225, v89);
												v254 = any(&v253);
												if v254 {
													v257 = bsl_r(v253, add_r(v204, splat(1u32 as u32)), v204);
													(v203, v204, v205, v206, v207) = (v253, v257, v252, v235, v249);
													continue 'l12;
												} else {
													(v210, v211, v212) = (v252, v235, v249);
													break 'b25;
												}
											} else {
												(v210, v211, v212) = (v205, v206, v207);
												break 'b25;
											}
										} else {
											(v210, v211, v212) = (v205, v206, v207);
											break 'b25;
										}
									}
									v213 = bic_r(v156, v89);
									v215 = cne_r(v210, splat(4294967295u32 as u32));
									v216 = and_r(v213, v215);
									v217 = any(&v216);
									if v217 {
										v260 = add_r(v49, splat(936u32 as u32));
										v262 = add_r(v260, mul_r(splat(8u32 as u32), v210));
										v264 = add64(splat64(a3 as u64), cat_w(v262, R([vdupq_n_u32(0); 2])));
										v265 = add_r(v114, splat(1u32 as u32));
										v267 = clt_r(v265, splat(64u32 as u32));
										v268 = and_r(v216, v267);
										v269 = bic_r(v216, v267);
										v271 = add_r(v99, mul_r(splat(4u32 as u32), v265));
										v274 = ld_u32(base_on(&v268, 0u64.wrapping_add((a3 as u64))), ix_on(v268, v271), 1);
										v277 = bsl_w(v269, splat64(0u64 as u64), bsl_w(v268, cat_w(v274, R([vdupq_n_u32(0); 2])), v122));
										v278 = bsl_w(v216, v277, v123);
										v279 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v216, v278, 65536u64);
										{ let i = words2(v262); stj_u64(v216, bsl_w(v216, { let w0 = l64(v279); let w1 = l64(v147); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v282 = add_r(v49, splat(1448u32 as u32));
										v284 = add_r(v282, mul_r(splat(4u32 as u32), v210));
										v286 = add64(splat64(a3 as u64), cat_w(v284, R([vdupq_n_u32(0); 2])));
										v287 = add_r(v119, splat(28u32 as u32));
										v290 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v216, v287), 1);
										{ let i = words2(v284); stj_u32(v216, v290, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v185, v186, v187, v188, v189, v190) = (v170, v169, v211, v212, v277, v278);
										break 'b13;
									} else {
										(v185, v186, v187, v188, v189, v190) = (v170, v169, v211, v212, v122, v123);
										break 'b13;
									}
								}
							} else {
								(v185, v186, v187, v188, v189, v190) = (v117, v118, v120, v121, v122, v123);
								break 'b13;
							}
						}
						v191 = add_r(v119, splat(8u32 as u32));
						v194 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v132, v191), 1);
						v199 = bsl_r(v132, add_r(v119, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v194)))), v119);
						v200 = bic_r(v132, v89);
						v201 = any(&v200);
						if v201 {
							v295 = bsl_r(v200, add_r(v114, splat(1u32 as u32)), v114);
							(v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123) = (v200, v295, v146, v147, v185, v186, v199, v187, v188, v189, v190);
							continue 'l3;
						} else {
							v126 = v185;
							break 'b8;
						}
					} else {
						v126 = v117;
						break 'b8;
					}
				} else {
					v126 = v117;
					break 'b8;
				}
			}
			(v298, v299) = (v90, splat(0u32 as u32));
			'l11: loop {
				'b22: {
					v300 = any(&v298);
					if v300 {
						v307 = clt_r(v299, add_r(v76, splat(1u32 as u32)));
						v310 = and_r(v307, clt_r(v299, splat(64u32 as u32)));
						v311 = and_r(v298, v310);
						v312 = any(&v311);
						if v312 {
							v315 = mul_r(splat(4u32 as u32), v299);
							v316 = add_r(v99, v315);
							{ let i = words2(v316); stj_u32(v311, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v321 = add_r(add_r(v49, splat(680u32 as u32)), v315);
							{ let i = words2(v321); stj_u32(v311, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v325 = bic_r(v311, v89);
							v326 = any(&v325);
							if v326 {
								v330 = bsl_r(v325, add_r(v299, splat(1u32 as u32)), v299);
								(v298, v299) = (v325, v330);
								continue 'l11;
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
				'b34: {
					v302 = v105;
					v303 = and_r(v90, v302);
					v304 = any(&v303);
					if v304 {
						v333 = add_r(v49, splat(420u32 as u32));
						{ let i = words2(v333); stj_u32(v303, v109, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v337 = add_r(v49, splat(408u32 as u32));
						{ let i = words2(v337); stj_u64(v303, v126, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b34;
					} else {
						break 'b34;
					}
				}
				'b42: {
					v343 = add_r(v49, splat(16u32 as u32));
					v346 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v90, v343), 1);
					v348 = ceq_r(v346, splat(0u32 as u32));
					v349 = and_r(v90, v348);
					v350 = bic_r(v90, v348);
					v351 = any(&v349);
					if v351 {
						'b43: {
							v354 = cne_r(v64, splat(4294967295u32 as u32));
							v355 = and_r(v349, v354);
							v356 = any(&v355);
							if v356 {
								v362 = fla(cx.fp as u64 + 15360, 4);
								v363 = fla(cx.fp as u64 + 15616, 4);
								v364 = ic236b020cb154de4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v355, splat64(a0 as u64), v93, v64, v362, v363);
								v365 = cne_r(v364, splat(4294967295u32 as u32));
								v366 = v365;
								v367 = and_r(v355, v366);
								v368 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(4 * r))));
								v370 = and_r(v365, cne_r(v368, splat(4294967295u32 as u32)));
								v371 = v370;
								v372 = and_r(v355, v371);
								v373 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(4 * r))));
								v374 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
								v377 = bsl_r(v355, and_r(v370, cne_r(v373, v374)), splat(if false { u32::MAX } else { 0 }));
								v380 = v377;
								break 'b43;
							} else {
								v380 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						v381 = fla(cx.fp as u64 + 15360, 4);
						{ let i = words2(iota(0)); stj_u32(v349, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v384, v385) = (v349, v380);
						'l46: loop {
							'b57: {
								v386 = any(&v384);
								if v386 {
									v394 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
									v395 = fla(cx.fp as u64 + 9524, 64);
									v396 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
									v397 = clt_r(v394, v396);
									v400 = and_r(v397, ceq_r(v385, R([vdupq_n_u32(0); 2])));
									v401 = and_r(v384, v400);
									v402 = any(&v401);
									if v402 {
										'b65: {
											v405 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
											v406 = cne_r(v405, v64);
											v407 = v406;
											v408 = and_r(v401, v407);
											v409 = any(&v408);
											if v409 {
												v412 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
												v413 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v408, splat64(a0 as u64), v93, v412);
												v414 = bsl_r(v408, v413, v406);
												v417 = v414;
												break 'b65;
											} else {
												v417 = v406;
												break 'b65;
											}
										}
										'b77: {
											v418 = v417;
											v419 = and_r(v401, v418);
											v420 = any(&v419);
											if v420 {
												v422 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
												v423 = (((cx.fp as u64 + 15360).wrapping_add(first(&v419) as u64 * 4)) as *const u32).read_unaligned();
												v424 = ie1e1d4a204eebf0e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v419, splat64(a0 as u64), v93, v423);
												v426 = bsl_r(v419, lt64(splat64(0u64 as u64), v424), v417);
												v429 = v426;
												break 'b77;
											} else {
												v429 = v417;
												break 'b77;
											}
										}
										v430 = bsl_r(v401, v429, v385);
										v431 = bic_r(v401, v89);
										v432 = any(&v431);
										if v432 {
											v434 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v431, add_r(v434, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v384, v385) = (v431, v430);
											continue 'l46;
										} else {
											v388 = v430;
											break 'b57;
										}
									} else {
										v388 = v385;
										break 'b57;
									}
								} else {
									v388 = v385;
									break 'b57;
								}
							}
							v389 = bic_r(v349, v89);
							v390 = v388;
							v391 = and_r(v389, v390);
							v392 = bsl_r(v391, splat(1u32 as u32), splat(0u32 as u32));
							v359 = v392;
							break 'b42;
						}
					} else {
						v359 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b49: {
					v360 = any(&v350);
					if v360 {
						v440 = cne_r(v346, splat(4u32 as u32));
						v441 = and_r(v350, v440);
						v442 = any(&v441);
						if v442 {
							v447 = add_r(v49, splat(408u32 as u32));
							v450 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v441, v447), 1);
							v451 = add_r(v49, splat(0u32 as u32));
							v454 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v441, v451), 1);
							v455 = v454;
							v456 = add_r(v49, splat(420u32 as u32));
							v459 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v441, v456), 1);
							v460 = cat_w(v459, R([vdupq_n_u32(0); 2]));
							v461 = v455;
							v463 = lt64(splat64(1u64 as u64), v460);
							v464 = bic_r(v441, v463);
							v466 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v441, v461, bsl_w(v464, splat64(1u64 as u64), v460));
							v468 = lt64(splat64(1u64 as u64), v450);
							v469 = bic_r(v441, v468);
							v470 = bsl_w(v469, splat64(1u64 as u64), v450);
							(v473, v474, v475, v476, v477) = (v441, splat(0u32 as u32), v470, splat64(v29 as u64), splat(if false { u32::MAX } else { 0 }));
							'l52: loop {
								'b64: {
									v478 = any(&v473);
									if v478 {
										v485 = fla(cx.fp as u64 + 9524, 64);
										v486 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v488 = clt_r(v474, v486);
										v489 = and_r(v473, v488);
										v490 = any(&v489);
										if v490 {
											'b74: {
												v493 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v489, splat64(a0 as u64), v93, v474);
												v495 = ceq_r(v493, R([vdupq_n_u32(0); 2]));
												v496 = and_r(v489, v495);
												v497 = bic_r(v489, v496);
												v498 = bic_r(v497, v89);
												v499 = any(&v498);
												if v499 {
													'b78: {
														v502 = add_r(v49, splat(152u32 as u32));
														v504 = add_r(v502, mul_r(splat(4u32 as u32), v474));
														v507 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v498, v504), 1);
														v508 = cat_w(v507, R([vdupq_n_u32(0); 2]));
														v509 = (words2(v474)[first(&v498)] as u32);
														v510 = ie1e1d4a204eebf0e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v498, splat64(a0 as u64), v93, v509);
														v511 = lt64(splat64(0u64 as u64), v508);
														v514 = and_r(v511, lt64(v508, v510));
														v515 = and_r(v498, v514);
														v516 = any(&v515);
														if v516 {
															v525 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v515, v475, v510);
															v527 = bsl_w(v515, bsl_w(v515, { let w0 = l64(v525); let w1 = l64(v508); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v475);
															v530 = v527;
															break 'b78;
														} else {
															v530 = v475;
															break 'b78;
														}
													}
													v531 = eq64(v450, splat64(0u64 as u64));
													v532 = v531;
													v533 = and_r(v498, v532);
													v535 = add_r(add_r(v49, splat(88u32 as u32)), v474);
													v538 = ld_u8(base_on(&v533, 0u64.wrapping_add((a3 as u64))), ix_on(v533, v535), 1);
													v541 = and_r(v531, cne_r(v538, splat(0u32 as u32)));
													v542 = v541;
													v543 = and_r(v498, v542);
													v545 = lt64(splat64(1u64 as u64), v508);
													v546 = and_r(v543, v545);
													v547 = bic_r(v543, v545);
													v549 = bsl_w(v547, splat64(1u64 as u64), bsl_w(v546, v508, v476));
													v553 = and_r(v541, ge64(v510, mul64(splat64(2u64 as u64), v549)));
													v554 = and_r(v498, v553);
													v555 = bsl_r(v554, splat(if true { u32::MAX } else { 0 }), v477);
													(v519, v520, v521) = (v530, v549, v555);
													break 'b74;
												} else {
													(v519, v520, v521) = (v475, v476, v477);
													break 'b74;
												}
											}
											v522 = bic_r(v489, v89);
											v523 = any(&v522);
											if v523 {
												v558 = bsl_r(v522, add_r(v474, splat(1u32 as u32)), v474);
												(v473, v474, v475, v476, v477) = (v522, v558, v519, v520, v521);
												continue 'l52;
											} else {
												(v480, v481) = (v519, v521);
												break 'b64;
											}
										} else {
											(v480, v481) = (v475, v477);
											break 'b64;
										}
									} else {
										(v480, v481) = (v475, v477);
										break 'b64;
									}
								}
								v482 = bic_r(v441, v89);
								v483 = any(&v482);
								if v483 {
									'b83: {
										v561 = and_r(v482, v302);
										v562 = any(&v561);
										if v562 {
											'b86: {
												v565 = lt64(v466, splat64(250u64 as u64));
												v567 = and_r(v565, ge64(v450, splat64(250u64 as u64)));
												v568 = v567;
												v569 = bic_r(v561, v568);
												v570 = any(&v569);
												if v570 {
													v584 = i2dd8b019febc47f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v569, 8u64, v466);
													v586 = bsl_r(v569, lt64(v584, v450), v567);
													v589 = v586;
													break 'b86;
												} else {
													v589 = v567;
													break 'b86;
												}
											}
											v590 = bsl_r(v561, v589, v105);
											v573 = v590;
											break 'b83;
										} else {
											v573 = v105;
											break 'b83;
										}
									}
									v574 = v573;
									v575 = and_r(v482, v574);
									v576 = bic_r(v482, v574);
									v577 = bsl_r(v575, splat(2u32 as u32), v359);
									v580 = orr_r(ge64(v480, splat64(250u64 as u64)), v481);
									v581 = and_r(v576, v580);
									v582 = bsl_r(v581, splat(1u32 as u32), v577);
									v445 = v582;
									break 'b49;
								} else {
									v445 = v359;
									break 'b49;
								}
							}
						} else {
							v445 = v359;
							break 'b49;
						}
					} else {
						v445 = v359;
						break 'b49;
					}
				}
				if v91 {
					{ let i = words2(v57); stj_u32(v90, v445, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `rel_claim_rows`, called.
pub(super) unsafe fn i632c6b10c470f465(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v157: R<2>;
	let mut v188: R<2>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 2]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<2, 4>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v70, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 2]));
				v75 = shlv64(v73, and_r(lo::<2, 4>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 2]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v57);
					v99 = lo::<2, 4>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(v47, mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								{ let i = words2(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 2])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v165, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 2]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words2(v162); stj_u32(v112, (lo::<2, 4>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v191 = add_r(v28, splat(0u32 as u32));
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 2])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words2(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `layer_end`, called.
pub(super) unsafe fn i6336cf74805ee103(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `k0_pass_clear_inner`, called.
pub(super) unsafe fn i633822b23ffb6a84(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v44: u32;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v95: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v260: R<2>;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<4>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v352: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v362: R<2>;
	let mut v363: R<4>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v394: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v404: R<2>;
	let mut v405: R<4>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v422: R<4>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v428: R<2>;
	let mut v436: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v478: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v506: R<4>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v512: R<2>;
	v14 = k;
	v44 = 0u32;
	v60 = (l64(a3)[first(&v14)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v14, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 37376);
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v14, v74);
		v76 = bic_r(v14, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words2(v72)[first(&v76)] as u32);
				v82 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(8u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b12: {
					v140 = add64(v95, splat64(20u64 as u64));
					v141 = lda_u32(v140, v137);
					v145 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bic_r(v137, v145);
					v148 = any(&v146);
					if v148 {
						v152 = lda_u32(add64(v89, splat64(16u64 as u64)), v146);
						v153 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v66, v152);
						v155 = lda_u32(add64(v153, splat64(320u64 as u64)), v146);
						v156 = add_r(splat(320u32 as u32), v155);
						v158 = lda_u32(add64(v153, splat64(616u64 as u64)), v146);
						v160 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v158).0[r], vdupq_n_s32(-2))));
						v163 = v160;
						break 'b12;
					} else {
						v163 = splat(v44 as u32);
						break 'b12;
					}
				}
				'b15: {
					v166 = clt_r(v108, bsl_r(v147, splat(0u32 as u32), v163));
					v167 = and_r(v137, v166);
					v168 = any(&v167);
					if v168 {
						v170 = add64(v89, splat64(16u64 as u64));
						v171 = lda_u32(v170, v167);
						v172 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v171);
						v173 = lda_u32(v170, v167);
						v174 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v173);
						v176 = lda_u32(add64(v174, splat64(616u64 as u64)), v167);
						sta_u32(add64(v172, cat_w(add_r(v176, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v167, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v184 = lda_u32(v140, v137);
					v188 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v189 = and_r(v137, v188);
					v190 = bic_r(v137, v188);
					v191 = any(&v189);
					if v191 {
						v194 = lda_u32(add64(v89, splat64(20u64 as u64)), v189);
						v195 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, v66, v194);
						v197 = lda_u32(add64(v195, splat64(320u64 as u64)), v189);
						v198 = add_r(splat(320u32 as u32), v197);
						v200 = lda_u32(add64(v195, splat64(616u64 as u64)), v189);
						v202 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v198, v200).0[r], vdupq_n_s32(-2))));
						v205 = v202;
						break 'b18;
					} else {
						v205 = splat(v44 as u32);
						break 'b18;
					}
				}
				'b21: {
					v208 = clt_r(v108, bsl_r(v190, splat(0u32 as u32), v205));
					v209 = and_r(v137, v208);
					v210 = any(&v209);
					if v210 {
						v212 = add64(v89, splat64(20u64 as u64));
						v213 = lda_u32(v212, v209);
						v214 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v213);
						v215 = lda_u32(v212, v209);
						v216 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v215);
						v218 = lda_u32(add64(v216, splat64(616u64 as u64)), v209);
						sta_u32(add64(v214, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v209, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v226 = lda_u32(v140, v137);
					v230 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v226.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v231 = and_r(v137, v230);
					v232 = bic_r(v137, v230);
					v233 = any(&v231);
					if v233 {
						v236 = lda_u32(add64(v89, splat64(24u64 as u64)), v231);
						v237 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v231, v66, v236);
						v239 = lda_u32(add64(v237, splat64(320u64 as u64)), v231);
						v240 = add_r(splat(320u32 as u32), v239);
						v242 = lda_u32(add64(v237, splat64(616u64 as u64)), v231);
						v244 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v240, v242).0[r], vdupq_n_s32(-2))));
						v247 = v244;
						break 'b24;
					} else {
						v247 = splat(v44 as u32);
						break 'b24;
					}
				}
				'b27: {
					v250 = clt_r(v108, bsl_r(v232, splat(0u32 as u32), v247));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v254 = add64(v89, splat64(24u64 as u64));
						v255 = lda_u32(v254, v251);
						v256 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v255);
						v257 = lda_u32(v254, v251);
						v258 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v257);
						v260 = lda_u32(add64(v258, splat64(616u64 as u64)), v251);
						sta_u32(add64(v256, cat_w(add_r(v260, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v268 = lda_u32(v140, v137);
					v272 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v273 = and_r(v137, v272);
					v274 = bic_r(v137, v272);
					v275 = any(&v273);
					if v275 {
						v278 = lda_u32(add64(v89, splat64(28u64 as u64)), v273);
						v279 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v273, v66, v278);
						v281 = lda_u32(add64(v279, splat64(320u64 as u64)), v273);
						v282 = add_r(splat(320u32 as u32), v281);
						v284 = lda_u32(add64(v279, splat64(616u64 as u64)), v273);
						v286 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v282, v284).0[r], vdupq_n_s32(-2))));
						v289 = v286;
						break 'b30;
					} else {
						v289 = splat(v44 as u32);
						break 'b30;
					}
				}
				'b33: {
					v292 = clt_r(v108, bsl_r(v274, splat(0u32 as u32), v289));
					v293 = and_r(v137, v292);
					v294 = any(&v293);
					if v294 {
						v296 = add64(v89, splat64(28u64 as u64));
						v297 = lda_u32(v296, v293);
						v298 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v297);
						v299 = lda_u32(v296, v293);
						v300 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v299);
						v302 = lda_u32(add64(v300, splat64(616u64 as u64)), v293);
						sta_u32(add64(v298, cat_w(add_r(v302, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v293, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v310 = lda_u32(v140, v137);
					v314 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v310.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v315 = and_r(v137, v314);
					v316 = bic_r(v137, v314);
					v317 = any(&v315);
					if v317 {
						v320 = lda_u32(add64(v89, splat64(32u64 as u64)), v315);
						v321 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, v66, v320);
						v323 = lda_u32(add64(v321, splat64(320u64 as u64)), v315);
						v324 = add_r(splat(320u32 as u32), v323);
						v326 = lda_u32(add64(v321, splat64(616u64 as u64)), v315);
						v328 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v324, v326).0[r], vdupq_n_s32(-2))));
						v331 = v328;
						break 'b36;
					} else {
						v331 = splat(v44 as u32);
						break 'b36;
					}
				}
				'b39: {
					v334 = clt_r(v108, bsl_r(v316, splat(0u32 as u32), v331));
					v335 = and_r(v137, v334);
					v336 = any(&v335);
					if v336 {
						v338 = add64(v89, splat64(32u64 as u64));
						v339 = lda_u32(v338, v335);
						v340 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v339);
						v341 = lda_u32(v338, v335);
						v342 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v341);
						v344 = lda_u32(add64(v342, splat64(616u64 as u64)), v335);
						sta_u32(add64(v340, cat_w(add_r(v344, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v335, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v352 = lda_u32(v140, v137);
					v356 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v357 = and_r(v137, v356);
					v358 = bic_r(v137, v356);
					v359 = any(&v357);
					if v359 {
						v362 = lda_u32(add64(v89, splat64(36u64 as u64)), v357);
						v363 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v357, v66, v362);
						v365 = lda_u32(add64(v363, splat64(320u64 as u64)), v357);
						v366 = add_r(splat(320u32 as u32), v365);
						v368 = lda_u32(add64(v363, splat64(616u64 as u64)), v357);
						v370 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v366, v368).0[r], vdupq_n_s32(-2))));
						v373 = v370;
						break 'b42;
					} else {
						v373 = splat(v44 as u32);
						break 'b42;
					}
				}
				'b45: {
					v376 = clt_r(v108, bsl_r(v358, splat(0u32 as u32), v373));
					v377 = and_r(v137, v376);
					v378 = any(&v377);
					if v378 {
						v380 = add64(v89, splat64(36u64 as u64));
						v381 = lda_u32(v380, v377);
						v382 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v381);
						v383 = lda_u32(v380, v377);
						v384 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v383);
						v386 = lda_u32(add64(v384, splat64(616u64 as u64)), v377);
						sta_u32(add64(v382, cat_w(add_r(v386, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v377, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v394 = lda_u32(v140, v137);
					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v394.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v399 = and_r(v137, v398);
					v400 = bic_r(v137, v398);
					v401 = any(&v399);
					if v401 {
						v404 = lda_u32(add64(v89, splat64(40u64 as u64)), v399);
						v405 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v399, v66, v404);
						v407 = lda_u32(add64(v405, splat64(320u64 as u64)), v399);
						v408 = add_r(splat(320u32 as u32), v407);
						v410 = lda_u32(add64(v405, splat64(616u64 as u64)), v399);
						v412 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v408, v410).0[r], vdupq_n_s32(-2))));
						v415 = v412;
						break 'b48;
					} else {
						v415 = splat(v44 as u32);
						break 'b48;
					}
				}
				'b51: {
					v418 = clt_r(v108, bsl_r(v400, splat(0u32 as u32), v415));
					v419 = and_r(v137, v418);
					v420 = any(&v419);
					if v420 {
						v422 = add64(v89, splat64(40u64 as u64));
						v423 = lda_u32(v422, v419);
						v424 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v423);
						v425 = lda_u32(v422, v419);
						v426 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v425);
						v428 = lda_u32(add64(v426, splat64(616u64 as u64)), v419);
						sta_u32(add64(v424, cat_w(add_r(v428, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v419, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v436 = lda_u32(v140, v137);
					v440 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v436.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v441 = and_r(v137, v440);
					v442 = bic_r(v137, v440);
					v443 = any(&v441);
					if v443 {
						v446 = lda_u32(add64(v89, splat64(44u64 as u64)), v441);
						v447 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v66, v446);
						v449 = lda_u32(add64(v447, splat64(320u64 as u64)), v441);
						v450 = add_r(splat(320u32 as u32), v449);
						v452 = lda_u32(add64(v447, splat64(616u64 as u64)), v441);
						v454 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v450, v452).0[r], vdupq_n_s32(-2))));
						v457 = v454;
						break 'b54;
					} else {
						v457 = splat(v44 as u32);
						break 'b54;
					}
				}
				'b57: {
					v460 = clt_r(v108, bsl_r(v442, splat(0u32 as u32), v457));
					v461 = and_r(v137, v460);
					v462 = any(&v461);
					if v462 {
						v464 = add64(v89, splat64(44u64 as u64));
						v465 = lda_u32(v464, v461);
						v466 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v465);
						v467 = lda_u32(v464, v461);
						v468 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v467);
						v470 = lda_u32(add64(v468, splat64(616u64 as u64)), v461);
						sta_u32(add64(v466, cat_w(add_r(v470, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v461, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v478 = lda_u32(v140, v137);
					v482 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v478.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v483 = and_r(v137, v482);
					v484 = bic_r(v137, v482);
					v485 = any(&v483);
					if v485 {
						v488 = lda_u32(add64(v89, splat64(48u64 as u64)), v483);
						v489 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v483, v66, v488);
						v491 = lda_u32(add64(v489, splat64(320u64 as u64)), v483);
						v492 = add_r(splat(320u32 as u32), v491);
						v494 = lda_u32(add64(v489, splat64(616u64 as u64)), v483);
						v496 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v492, v494).0[r], vdupq_n_s32(-2))));
						v499 = v496;
						break 'b60;
					} else {
						v499 = splat(v44 as u32);
						break 'b60;
					}
				}
				v502 = clt_r(v108, bsl_r(v484, splat(0u32 as u32), v499));
				v503 = and_r(v137, v502);
				v504 = any(&v503);
				if v504 {
					v506 = add64(v89, splat64(48u64 as u64));
					v507 = lda_u32(v506, v503);
					v508 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v503, v66, v507);
					v509 = lda_u32(v506, v503);
					v510 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v503, v66, v509);
					v512 = lda_u32(add64(v510, splat64(616u64 as u64)), v503);
					sta_u32(add64(v508, cat_w(add_r(v512, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v503, splat(0u32 as u32));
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
		i86c47ba38b06ecb4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_scan_items_inner`, called.
pub(super) unsafe fn i63417a83314bb477(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i4f3e7b10c9a28a0a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `row_is`, called.
pub(super) unsafe fn i63494c715986c96e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v26: R<2>;
	let mut v47: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = (((v14.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, splat(v16 as u32));
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i981c8ff89e08eace(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, v19);
					v36 = if46f420efeb2f196(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i635a3c7fb5c2ee02(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v230: R<4>;
	let mut v232: u64;
	let mut v234: R<2>;
	let mut v236: u32;
	let mut v243: u32;
	let mut v251: u32;
	v7 = k;
	v61 = (l64(a3)[first(&v7)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v7, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 40448);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v7, v75);
		v77 = bic_r(v7, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words2(v73)[first(&v77)] as u32);
				v83 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				v141 = fla(cx.fp as u64 + 23808, 176);
				cpy(at((cx.fp as u64 + 23808), iota(0), 176), [(v67 as u64); 8], &v138, 176);
				v144 = lda_u32(add64(v90, splat64(0u64 as u64)), v138);
				v145 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v138, v141, v144);
				v146 = lda_u64(v96, v138);
				v148 = add64(v145, v146);
				v150 = lda_u32(add64(v148, splat64(336u64 as u64)), v138);
				v152 = lda_u32(add64(v148, splat64(332u64 as u64)), v138);
				v154 = clt_r(v150, v152);
				v155 = bic_r(v138, v154);
				v158 = cge_r(v109, bsl_r(v155, v152, v150));
				v159 = and_r(v138, v158);
				v160 = orr_r(v137, v159);
				v161 = bic_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					v165 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(0u32 as u32));
					v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, (lo::<2, 4>(v165)));
					v168 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(1u32 as u32));
					v169 = lo::<2, 4>(v168);
					v170 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v148, v109, splat(2u32 as u32));
					v171 = lo::<2, 4>(v170);
					v172 = fla(cx.fp as u64 + 20992, 32);
					zro(at((cx.fp as u64 + 20992), iota(0), 32), &v161, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1779033703u32 as u32), |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v175 = fla(cx.fp as u64 + 20996, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(3144134277u32 as u32), |j| (((cx.fp as u64 + 20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v177 = fla(cx.fp as u64 + 21000, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1013904242u32 as u32), |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v179 = fla(cx.fp as u64 + 21004, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(2773480762u32 as u32), |j| (((cx.fp as u64 + 21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v181 = fla(cx.fp as u64 + 21008, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1359893119u32 as u32), |j| (((cx.fp as u64 + 21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v183 = fla(cx.fp as u64 + 21012, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(2600822924u32 as u32), |j| (((cx.fp as u64 + 21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v185 = fla(cx.fp as u64 + 21016, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(528734635u32 as u32), |j| (((cx.fp as u64 + 21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v187 = fla(cx.fp as u64 + 21020, 32);
					{ let i = words2(iota(0)); stj_u32(v161, splat(1541459225u32 as u32), |j| (((cx.fp as u64 + 21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v191 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v171, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v194, v195) = (v161, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v196 = any(&v194);
							if v196 {
								v203 = clt_r(v195, v191);
								v204 = and_r(v194, v203);
								v205 = any(&v204);
								if v205 {
									v208 = (words2(v195)[first(&v204)] as u32);
									i483c67b270f6ccc2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v204, v172, v167, v169, v171, v208);
									v210 = bic_r(v204, v160);
									v211 = any(&v210);
									if v211 {
										v215 = bsl_r(v210, add_r(v195, splat(1u32 as u32)), v195);
										(v194, v195) = (v210, v215);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v199 = lda_u32(add64(v90, splat64(12u64 as u64)), v161);
						v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v161, v67, v199);
						if v162 {
							v218 = 0u32;
							'l22: loop {
								'b26: {
									if v162 {
										v223 = 0u32;
										'l25: loop {
											v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v109));
											v230 = add64(v200, cat_w(add_r(add_r(v225, splat(4u32.wrapping_mul(v218) as u32)), splat(v223 as u32)), R([vdupq_n_u32(0); 2])));
											v232 = ((v218 as u64)).wrapping_mul(4u64);
											v234 = ld_u32(((cx.fp as u64 + 20992).wrapping_add((v232 as u64))) as *const u8, iota(0), 32);
											v236 = 24u32.wrapping_sub(8u32.wrapping_mul(v223));
											sta_u8(v230, v161, and_r(R(core::array::from_fn(|r| vshlq_u32(v234.0[r], vdupq_n_s32(-(((v236 as u32) % 32) as i32))))), splat(0xff)));
											if v162 {
												v243 = v223.wrapping_add(1u32);
												if v162 {
													if ((v243 < 4u32)) {
														v223 = v243;
														continue 'l25;
													} else {
														break 'b26;
													}
												} else {
													break 'b26;
												}
											} else {
												break 'b26;
											}
										}
									} else {
										break 'b26;
									}
								}
								if v162 {
									v251 = v218.wrapping_add(1u32);
									if v162 {
										if ((v251 < 8u32)) {
											v218 = v251;
											continue 'l22;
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
		i1049ccfca49ec8be(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `kept_of`, called.
pub(super) unsafe fn i63b371e28bbf337b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v61: u32;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 368);
	v24 = fla(cx.fp as u64 + 19968, 368);
	i3e0ceecc0f4efe67(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v29 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = ice67457db83006cf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, a0, v22, v32, v61);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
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
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words2(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words2(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `merge_digests_items_inner`, called.
pub(super) unsafe fn i63c6b7cc36622051(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ia949b54874d1ba99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe fn i6410d8a63d3ac8b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u32;
	let mut v147: R<4>;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u32;
	let mut v154: u64;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	v7 = k;
	v48 = (l64(a3)[first(&v7)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v7, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 40960);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v7, v62);
		v64 = bic_r(v7, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words2(v60)[first(&v64)] as u32);
				v70 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 48);
					v130 = lda_u32(add64(v77, splat64(4u64 as u64)), v125);
					v131 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v125, v54, v130);
					v133 = lda_u32(add64(v83, splat64(4u64 as u64)), v125);
					v134 = lda_u32(v83, v125);
					v135 = fla(cx.fp as u64 + 21504, 48);
					v136 = (l64(v131)[first(&v125)] as u64);
					v138 = eq64(v131, splat64(v136 as u64));
					v139 = bic_r(v125, v138);
					v140 = any(&v139);
					if v140 {
						v143 = (l64(v77)[first(&v125)] as u64);
						v144 = (words2(v133)[first(&v125)] as u32);
						v145 = (words2(v134)[first(&v125)] as u32);
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v125, v143, v131, splat64(0u64 as u64), 2u32, v144, v145);
						v147 = fla(cx.fp as u64 + 27136, 48);
						cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 27136), iota(0), 48), &v125, 48);
						break 'b12;
					} else {
						v150 = (l64(v77)[first(&v125)] as u64);
						v151 = (words2(v133)[first(&v125)] as u32);
						v152 = (words2(v134)[first(&v125)] as u32);
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v125, v150, v136, 0u64, 2u32, v151, v152);
						v154 = (cx.fp as u64 + 27136);
						cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v154 as u64); 8], &v125, 48);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 21504), iota(0), 48), &v125, 48);
				v158 = if994d831c0d33372(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v125, v128, v96);
				v160 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
				v161 = and_r(v125, v160);
				v162 = orr_r(v124, v161);
				v163 = bic_r(v125, v162);
				v164 = any(&v163);
				if v164 {
					v167 = lda_u32(add64(v77, splat64(40u64 as u64)), v163);
					v168 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v163, v54, v167);
					v170 = { let a = l64(add64(v168, splat64(320u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v163); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					sta_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v170)), R([vdupq_n_u32(0); 2]))), v163, v96);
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
		iec9babbdac77e7ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `rl_find`, called.
pub(super) unsafe fn i64404c7640935b95(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31, v32, v33, v34) = (v20, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v19);
				'l6: loop {
					'b11: {
						v35 = any(&v29);
						if v35 {
							v43 = lda_u32(add64(a0, splat64(320u64 as u64)), v29);
							v44 = bsl_r(v29, v43, v31);
							v46 = clt_r(v30, v44);
							v47 = and_r(v29, v46);
							v48 = any(&v47);
							if v48 {
								v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v47);
								v58 = bsl_r(v47, v57, v32);
								v60 = ceq_r(v58, a1);
								v61 = and_r(v47, v60);
								v62 = bsl_r(v61, v30, v33);
								v63 = orr_r(v34, v61);
								v64 = bic_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v69 = bsl_r(v64, add_r(v30, splat(1u32 as u32)), v30);
									(v29, v30, v31, v32, v33, v34) = (v64, v69, v44, v58, v62, v63);
									continue 'l6;
								} else {
									(v37, v38) = (v63, v62);
									break 'b11;
								}
							} else {
								(v37, v38) = (v34, v33);
								break 'b11;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b11;
						}
					}
					v39 = bic_r(v20, v37);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v38);
					v25 = v40;
					break 'b5;
				}
			} else {
				v25 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_encsum_items_inner`, called.
pub(super) unsafe fn i644454387a27f84d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i4353c985d570a9c5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5397a87f2b62c3b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

