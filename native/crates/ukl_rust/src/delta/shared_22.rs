//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `pl_fold`, called.
pub(super) unsafe extern "C" fn i461ee9b61d1d578a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v10: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<4>;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v152: R<4>;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v308: bool;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v197: R<4>;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v221: R<2>;
	let mut v206: R<4>;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v222: bool;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v337: u32;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v224: R<2>;
	let mut v303: u32;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v592: u64;
	let mut v242: R<4>;
	let mut v593: u64;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v258: u32;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v266: u32;
	let mut v369: R<4>;
	let mut v594: u64;
	let mut v370: R<4>;
	let mut v595: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v367: bool;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v388: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v450: R<2>;
	let mut v279: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<4>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v393: bool;
	let mut v452: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v395: R<2>;
	let mut v482: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v504: R<2>;
	let mut v505: u32;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<4>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v530: R<4>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v570: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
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
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: u32;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v439: R<2>;
	let mut v587: R<2>;
	v10 = k;
	v50 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v52 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v10);
	v57 = lda_u32_o(add64(a1, cat_w(add_r(v52, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v10);
	v58 = add_r(v50, splat(416u32 as u32));
	v60 = add64(splat64(a3 as u64), cat_w(v58, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v58); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v65 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v69 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v73 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v77 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v78 = ceq_r(v69, splat(0u32 as u32));
	v80 = orr_r(v78, ceq_r(v69, splat(5u32 as u32)));
	v82 = orr_r(v80, ceq_r(v69, splat(6u32 as u32)));
	v83 = v82;
	v84 = bic_r(v10, v83);
	v90 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v73)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v84);
	v93 = orr_r(v82, cne_r(v90, splat(0u32 as u32)));
	v94 = and_r(v10, v93);
	v95 = bic_r(v10, v94);
	v96 = any(&v95);
	if v96 {
		'b5: {
			v98 = fla((fp as u64).wrapping_add(9472), 128);
			v99 = fla((fp as u64).wrapping_add(13568), 128);
			v100 = (l64(a0)[first(&v95) & 7] as u64);
			v102 = eq64(a0, splat64(v100 as u64));
			v103 = bic_r(v95, v102);
			v104 = (l64(a1)[first(&v95) & 7] as u64);
			v106 = eq64(a1, splat64(v104 as u64));
			v107 = bic_r(v95, v106);
			v108 = orr_r(v103, v107);
			v109 = any(&v108);
			if v109 {
				{ let c0: R<4> = splat64(a2 as u64); let c1: R<4> = splat64(a3 as u64); ica2519a02058e602(cx, fp.wrapping_add(22016), v95[0], v95[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a4[0], a4[1], v57[0], v57[1]) };
				v113 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			} else {
				if7af7022a5327bd6(cx, fp.wrapping_add(22016), v95[0], v95[1], v100, v104, a2, a3, a4[0], a4[1], v57[0], v57[1]);
				v117 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(13568), &v95, 128);
		v122 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 128);
		v124 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v126 = ceq_r(v124, splat(0u32 as u32));
		v127 = and_r(v95, v126);
		v128 = orr_r(v94, v127);
		v129 = bic_r(v95, v128);
		v130 = any(&v129);
		if v130 {
			v132 = add_r(v50, splat(424u32 as u32));
			v133 = add_r(v132, splat(0u32 as u32));
			v136 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v133), 1);
			v138 = ne64(cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
			v139 = add_r(v132, splat(4u32 as u32));
			v142 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v139), 1);
			v143 = add_r(v57, splat(48u32 as u32));
			(v146, v147, v148, v149) = (v129, 0u32, splat64(0u64 as u64), v143);
			'l8: loop {
				'b13: {
					v150 = any(&v146);
					if v150 {
						v154 = clt_r(splat(v147 as u32), v77);
						v155 = (v147 < 64u32);
						v157 = and_r(v154, splat(if v155 { u32::MAX } else { 0 }));
						v158 = and_r(v146, v157);
						v159 = any(&v158);
						if v159 {
							'b17: {
								if v155 {
									v164 = 4u32.wrapping_mul(v147);
									v165 = add_r(v132, splat(v164 as u32));
									v168 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v165), 1);
									v169 = cat_w(v168, R([vdupq_n_u32(0); 2]));
									v172 = v169;
									break 'b17;
								} else {
									v172 = splat64(0u64 as u64);
									break 'b17;
								}
							}
							'b26: {
								v173 = add_r(v50, splat(680u32 as u32));
								v174 = 4u32.wrapping_mul(v147);
								v175 = add_r(v173, splat(v174 as u32));
								v178 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v175), 1);
								v179 = cat_w(v178, R([vdupq_n_u32(0); 2]));
								v181 = lt64(splat64(0u64 as u64), v172);
								v182 = and_r(v158, v181);
								v183 = any(&v182);
								if v183 {
									v186 = add64(v148, add64(v172, v179));
									v188 = lt64(v186, v148);
									v189 = bic_r(v182, v188);
									v191 = bsl_w(v182, bsl_w(v189, v186, splat64(18446744073709551615u64 as u64)), v148);
									v195 = lda_u32(add64(a1, cat_w(add_r(v149, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
									v197 = sx64(v195);
									v201 = lda_u32(add64(a1, cat_w(add_r(v149, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
									v203 = sx64(v201);
									(v219, v220, v221) = (v182, 0u32, splat(4294967295u32 as u32));
									'l25: loop {
										'b38: {
											v222 = any(&v219);
											if v222 {
												v231 = clt_r(splat(v220 as u32), v122);
												v234 = and_r(v231, ceq_r(v221, splat(4294967295u32 as u32)));
												v235 = and_r(v219, v234);
												v236 = any(&v235);
												if v236 {
													v239 = add64(v98, splat64(72u64 as u64));
													v240 = { let c0: R<2> = splat(v220 as u32); i6b7262bd3e717b37(cx, fp.wrapping_add(22016), v235[0], v235[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v239[0], v239[1], v239[2], v239[3], c0[0], c0[1]) };
													v241 = fla((fp as u64).wrapping_add(20480), 4);
													v592 = (fp as u64).wrapping_add(20480);
													v242 = fla((fp as u64).wrapping_add(20736), 4);
													v593 = (fp as u64).wrapping_add(20736);
													i64a47c3ae839e6c0(cx, fp.wrapping_add(22016), v235[0], v235[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v239[0], v239[1], v239[2], v239[3], v240[0], v240[1], v592, v593);
													v244 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v245 = eq64(v244, v197);
													v246 = v245;
													v247 = and_r(v235, v246);
													v248 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v251 = and_r(v245, eq64(v248, v203));
													v252 = and_r(v235, v251);
													v253 = bsl_r(v252, splat(v220 as u32), v221);
													v254 = bic_r(v235, v128);
													v255 = any(&v254);
													if v255 {
														v258 = v220.wrapping_add(1u32);
														(v219, v220, v221) = (v254, v258, v253);
														continue 'l25;
													} else {
														v224 = v253;
														break 'b38;
													}
												} else {
													v224 = v221;
													break 'b38;
												}
											} else {
												v224 = v221;
												break 'b38;
											}
										}
										v225 = bic_r(v182, v128);
										v227 = cne_r(v224, splat(4294967295u32 as u32));
										v228 = and_r(v225, v227);
										v229 = any(&v228);
										if v229 {
											'b53: {
												v261 = add_r(v50, splat(936u32 as u32));
												v263 = add_r(v261, mul_r(splat(8u32 as u32), v224));
												v265 = add64(splat64(a3 as u64), cat_w(v263, R([vdupq_n_u32(0); 2])));
												v266 = v147.wrapping_add(1u32);
												if ((v266 < 64u32)) {
													v270 = 4u32.wrapping_mul(v266);
													v271 = add_r(v132, splat(v270 as u32));
													v274 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v228, v271), 1);
													v275 = cat_w(v274, R([vdupq_n_u32(0); 2]));
													v278 = v275;
													break 'b53;
												} else {
													v278 = splat64(0u64 as u64);
													break 'b53;
												}
											}
											v279 = i07c44e30126233ed(cx, fp.wrapping_add(22016), v228[0], v228[1], v278[0], v278[1], v278[2], v278[3], 65536u64);
											{ let i = words2(v263); stj_u64(v228, bsl_w(v228, { let w0 = l64(v279); let w1 = l64(v172); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v282 = add_r(v50, splat(1448u32 as u32));
											v284 = add_r(v282, mul_r(splat(4u32 as u32), v224));
											v286 = add64(splat64(a3 as u64), cat_w(v284, R([vdupq_n_u32(0); 2])));
											v290 = lda_u32(add64(a1, cat_w(add_r(v149, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v228);
											v294 = lda_u32(add64(a1, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v228);
											v297 = cne_r(and_r(v294, splat(234881024u32 as u32)), splat(0u32 as u32));
											v298 = bic_r(v228, v297);
											{ let i = words2(v284); stj_u32(v228, orr_r(v290, bsl_r(v298, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v206 = v191;
											break 'b26;
										} else {
											v206 = v191;
											break 'b26;
										}
									}
								} else {
									v206 = v148;
									break 'b26;
								}
							}
							v210 = lda_u32(add64(a1, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v158);
							v215 = bsl_r(v158, add_r(v149, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v210)))), v149);
							v216 = bic_r(v158, v128);
							v217 = any(&v216);
							if v217 {
								v303 = v147.wrapping_add(1u32);
								(v146, v147, v148, v149) = (v216, v303, v206, v215);
								continue 'l8;
							} else {
								v152 = v206;
								break 'b13;
							}
						} else {
							v152 = v148;
							break 'b13;
						}
					} else {
						v152 = v148;
						break 'b13;
					}
				}
				(v306, v307) = (v129, 0u32);
				'l16: loop {
					'b24: {
						v308 = any(&v306);
						if v308 {
							v315 = clt_r(splat(v307 as u32), add_r(v77, splat(1u32 as u32)));
							v318 = and_r(v315, splat(if ((v307 < 64u32)) { u32::MAX } else { 0 }));
							v319 = and_r(v306, v318);
							v320 = any(&v319);
							if v320 {
								v323 = 4u32.wrapping_mul(v307);
								v324 = add_r(v132, splat(v323 as u32));
								{ let i = words2(v324); stj_u32(v319, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v329 = add_r(add_r(v50, splat(680u32 as u32)), splat(v323 as u32));
								{ let i = words2(v329); stj_u32(v319, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v333 = bic_r(v319, v128);
								v334 = any(&v333);
								if v334 {
									v337 = v307.wrapping_add(1u32);
									(v306, v307) = (v333, v337);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					'b35: {
						v310 = v138;
						v311 = and_r(v129, v310);
						v312 = any(&v311);
						if v312 {
							v340 = add_r(v50, splat(420u32 as u32));
							stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v340, 1, v311, v142);
							v344 = add_r(v50, splat(408u32 as u32));
							stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v344, 1, v311, v152);
							break 'b35;
						} else {
							break 'b35;
						}
					}
					'b47: {
						v350 = add_r(v50, splat(16u32 as u32));
						v353 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v350), 1);
						v355 = ceq_r(v353, splat(0u32 as u32));
						v356 = and_r(v129, v355);
						v357 = bic_r(v129, v355);
						v358 = any(&v356);
						if v358 {
							'b50: {
								v361 = cne_r(v65, splat(4294967295u32 as u32));
								v362 = and_r(v356, v361);
								v363 = any(&v362);
								if v363 {
									v369 = fla((fp as u64).wrapping_add(19456), 4);
									v594 = (fp as u64).wrapping_add(19456);
									v370 = fla((fp as u64).wrapping_add(19712), 4);
									v595 = (fp as u64).wrapping_add(19712);
									v371 = i6c55a5a6921dad11(cx, fp.wrapping_add(22016), v362[0], v362[1], a0[0], a0[1], a0[2], a0[3], v98[0], v98[1], v98[2], v98[3], v65[0], v65[1], v594, v595);
									v372 = cne_r(v371, splat(4294967295u32 as u32));
									v373 = v372;
									v374 = and_r(v362, v373);
									v375 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v377 = and_r(v372, cne_r(v375, splat(4294967295u32 as u32)));
									v378 = v377;
									v379 = and_r(v362, v378);
									v380 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v381 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v384 = bsl_r(v362, and_r(v377, cne_r(v380, v381)), splat(if false { u32::MAX } else { 0 }));
									v387 = v384;
									break 'b50;
								} else {
									v387 = splat(if false { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v388 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v356, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							(v391, v392) = (v356, v387);
							'l54: loop {
								'b65: {
									v393 = any(&v391);
									if v393 {
										v401 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v402 = clt_r(v401, v122);
										v405 = and_r(v402, ceq_r(v392, R([vdupq_n_u32(0); 2])));
										v406 = and_r(v391, v405);
										v407 = any(&v406);
										if v407 {
											'b73: {
												v410 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v411 = cne_r(v410, v65);
												v412 = v411;
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													v417 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v418 = ie7ae7c722ff39dcc(cx, fp.wrapping_add(22016), v413[0], v413[1], a0[0], a0[1], a0[2], a0[3], v98[0], v98[1], v98[2], v98[3], v417[0], v417[1]);
													v419 = bsl_r(v413, v418, v411);
													v422 = v419;
													break 'b73;
												} else {
													v422 = v411;
													break 'b73;
												}
											}
											'b85: {
												v423 = v422;
												v424 = and_r(v406, v423);
												v425 = any(&v424);
												if v425 {
													v427 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v428 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v424) as u64 * 4)) as *const u32).read_unaligned();
													v429 = ic9668bd5741fabb2(cx, fp.wrapping_add(22016), v424[0], v424[1], a0[0], a0[1], a0[2], a0[3], v98[0], v98[1], v98[2], v98[3], v428);
													v431 = bsl_r(v424, lt64(splat64(0u64 as u64), v429), v422);
													v434 = v431;
													break 'b85;
												} else {
													v434 = v422;
													break 'b85;
												}
											}
											v435 = bsl_r(v406, v434, v392);
											v436 = bic_r(v406, v128);
											v437 = any(&v436);
											if v437 {
												v439 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												{ let v = add_r(v439, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v436, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												(v391, v392) = (v436, v435);
												continue 'l54;
											} else {
												v395 = v435;
												break 'b65;
											}
										} else {
											v395 = v392;
											break 'b65;
										}
									} else {
										v395 = v392;
										break 'b65;
									}
								}
								v396 = bic_r(v356, v128);
								v397 = v395;
								v398 = and_r(v396, v397);
								v399 = bsl_r(v398, splat(1u32 as u32), splat(0u32 as u32));
								v366 = v399;
								break 'b47;
							}
						} else {
							v366 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b57: {
						v367 = any(&v357);
						if v367 {
							v445 = cne_r(v353, splat(4u32 as u32));
							v446 = and_r(v357, v445);
							v447 = any(&v446);
							if v447 {
								v452 = add_r(v50, splat(408u32 as u32));
								v455 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v452), 1);
								v456 = add_r(v50, splat(0u32 as u32));
								v459 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v456), 1);
								v460 = v459;
								v461 = add_r(v50, splat(420u32 as u32));
								v464 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v461), 1);
								v465 = cat_w(v464, R([vdupq_n_u32(0); 2]));
								v466 = v460;
								v468 = lt64(splat64(1u64 as u64), v465);
								v469 = bic_r(v446, v468);
								v471 = { let c0: R<4> = bsl_w(v469, splat64(1u64 as u64), v465); i4ff0ee04162d288b(cx, fp.wrapping_add(22016), v446[0], v446[1], v466[0], v466[1], v466[2], v466[3], c0[0], c0[1], c0[2], c0[3]) };
								v473 = lt64(splat64(1u64 as u64), v455);
								v474 = bic_r(v446, v473);
								v475 = bsl_w(v474, splat64(1u64 as u64), v455);
								(v478, v479, v480, v481) = (v446, 0u32, v475, splat(if false { u32::MAX } else { 0 }));
								'l60: loop {
									'b72: {
										v482 = any(&v478);
										if v482 {
											v490 = clt_r(splat(v479 as u32), v122);
											v491 = and_r(v478, v490);
											v492 = any(&v491);
											if v492 {
												'b82: {
													v495 = { let c0: R<2> = splat(v479 as u32); ie7ae7c722ff39dcc(cx, fp.wrapping_add(22016), v491[0], v491[1], a0[0], a0[1], a0[2], a0[3], v98[0], v98[1], v98[2], v98[3], c0[0], c0[1]) };
													v497 = ceq_r(v495, R([vdupq_n_u32(0); 2]));
													v498 = and_r(v491, v497);
													v499 = bic_r(v491, v498);
													v500 = bic_r(v499, v128);
													v501 = any(&v500);
													if v501 {
														'b86: {
															v504 = add_r(v50, splat(152u32 as u32));
															v505 = 4u32.wrapping_mul(v479);
															v506 = add_r(v504, splat(v505 as u32));
															v509 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v500, v506), 1);
															v510 = cat_w(v509, R([vdupq_n_u32(0); 2]));
															v511 = ic9668bd5741fabb2(cx, fp.wrapping_add(22016), v500[0], v500[1], a0[0], a0[1], a0[2], a0[3], v98[0], v98[1], v98[2], v98[3], v479);
															v512 = lt64(splat64(0u64 as u64), v510);
															v515 = and_r(v512, lt64(v510, v511));
															v516 = and_r(v500, v515);
															v517 = any(&v516);
															if v517 {
																v525 = i4ff0ee04162d288b(cx, fp.wrapping_add(22016), v516[0], v516[1], v480[0], v480[1], v480[2], v480[3], v511[0], v511[1], v511[2], v511[3]);
																v527 = bsl_w(v516, bsl_w(v516, { let w0 = l64(v525); let w1 = l64(v510); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v480);
																v530 = v527;
																break 'b86;
															} else {
																v530 = v480;
																break 'b86;
															}
														}
														v531 = eq64(v455, splat64(0u64 as u64));
														v532 = v531;
														v533 = and_r(v500, v532);
														v535 = add_r(add_r(v50, splat(88u32 as u32)), splat(v479 as u32));
														v538 = ld_u8(base_on(&v533, 0u64.wrapping_add((a3 as u64))), ix_on(v533, v535), 1);
														v541 = and_r(v531, cne_r(v538, splat(0u32 as u32)));
														v542 = v541;
														v543 = and_r(v500, v542);
														v545 = lt64(splat64(1u64 as u64), v510);
														v546 = bic_r(v543, v545);
														v551 = and_r(v541, ge64(v511, mul64(splat64(2u64 as u64), bsl_w(v546, splat64(1u64 as u64), v510))));
														v552 = and_r(v500, v551);
														v553 = bsl_r(v552, splat(if true { u32::MAX } else { 0 }), v481);
														(v520, v521) = (v530, v553);
														break 'b82;
													} else {
														(v520, v521) = (v480, v481);
														break 'b82;
													}
												}
												v522 = bic_r(v491, v128);
												v523 = any(&v522);
												if v523 {
													v555 = v479.wrapping_add(1u32);
													(v478, v479, v480, v481) = (v522, v555, v520, v521);
													continue 'l60;
												} else {
													(v484, v485) = (v520, v521);
													break 'b72;
												}
											} else {
												(v484, v485) = (v480, v481);
												break 'b72;
											}
										} else {
											(v484, v485) = (v480, v481);
											break 'b72;
										}
									}
									v486 = bic_r(v446, v128);
									v487 = any(&v486);
									if v487 {
										'b91: {
											v558 = and_r(v486, v310);
											v559 = any(&v558);
											if v559 {
												'b94: {
													v562 = lt64(v471, splat64(250u64 as u64));
													v564 = and_r(v562, ge64(v455, splat64(250u64 as u64)));
													v565 = v564;
													v566 = bic_r(v558, v565);
													v567 = any(&v566);
													if v567 {
														v581 = ie234a8addc60a727(cx, fp.wrapping_add(22016), v566[0], v566[1], 8u64, v471[0], v471[1], v471[2], v471[3]);
														v583 = bsl_r(v566, lt64(v581, v455), v564);
														v586 = v583;
														break 'b94;
													} else {
														v586 = v564;
														break 'b94;
													}
												}
												v587 = bsl_r(v558, v586, v138);
												v570 = v587;
												break 'b91;
											} else {
												v570 = v138;
												break 'b91;
											}
										}
										v571 = v570;
										v572 = and_r(v486, v571);
										v573 = bic_r(v486, v571);
										v574 = bsl_r(v572, splat(2u32 as u32), v366);
										v577 = orr_r(ge64(v484, splat64(250u64 as u64)), v485);
										v578 = and_r(v573, v577);
										v579 = bsl_r(v578, splat(1u32 as u32), v574);
										v450 = v579;
										break 'b57;
									} else {
										v450 = v366;
										break 'b57;
									}
								}
							} else {
								v450 = v366;
								break 'b57;
							}
						} else {
							v450 = v366;
							break 'b57;
						}
					}
					if v130 {
						{ let i = words2(v58); stj_u32(v129, v450, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `k0_nodes`, called.
pub(super) unsafe extern "C" fn i4628fac9ad5dbe3a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = ifb64803d849ff25c(cx, fp.wrapping_add(6656), v1[0], v1[1], a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `extra_col`, called.
pub(super) unsafe extern "C" fn i46435cf495ea0f93(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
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

/// `runs_row_digest`, called.
pub(super) unsafe extern "C" fn i46595f5e435578c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v15: i64;
	let mut v17: u64;
	let mut v18: bool;
	let mut v21: u64;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v15 = i1f8f171825f4db07(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, v14);
				v17 = ica033577463d1101(cx, fp.wrapping_add(2048), v3[0], v3[1], 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v21 = ica033577463d1101(cx, fp.wrapping_add(2048), v3[0], v3[1], 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `sk_counter_add`, called.
pub(super) unsafe extern "C" fn i468f5dd7e5b0ab72(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: i64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words2(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `rg_bounds`, called.
pub(super) unsafe extern "C" fn i46a3400bf9d26942(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<2>;
	let mut v13: i64;
	let mut v14: i64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: bool;
	let mut v51: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: bool;
	let mut v89: bool;
	'b5: {
		v1 = k;
		v13 = (9223372036854775808u64 as i64);
		v14 = (9223372036854775807u64 as i64);
		v15 = a1;
		v16 = bic_r(v1, v15);
		v18 = ceq_r(a0, splat(2u32 as u32));
		v19 = bic_r(v16, v18);
		v21 = ceq_r(a0, splat(3u32 as u32));
		v22 = bic_r(v19, v21);
		v24 = ceq_r(a0, splat(4u32 as u32));
		v25 = bic_r(v22, v24);
		v29 = bsl_r(v16, bsl_r(v19, bsl_r(v22, bsl_r(v25, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
		(((a3 as u64)) as *mut i64).write_unaligned(v13);
		(((a4 as u64)) as *mut i64).write_unaligned(v14);
		v33 = ceq_r(v29, splat(2u32 as u32));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v33);
		v36 = any(&v34);
		if v36 {
			'b6: {
				v39 = eq64(a2, splat64(v13 as u64));
				v40 = and_r(v34, v39);
				v41 = bic_r(v34, v39);
				v42 = any(&v40);
				if v42 {
					(((a3 as u64)) as *mut i64).write_unaligned(v14);
					(((a4 as u64)) as *mut i64).write_unaligned(v13);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v51 = any(&v41);
			if v51 {
				(((a4 as u64)) as *mut i64).write_unaligned((l64(sub64(a2, splat64((1i64 as i64) as u64)))[last(&v41)] as i64));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v45 = any(&v35);
	if v45 {
		'b13: {
			v58 = ceq_r(v29, splat(3u32 as u32));
			v59 = and_r(v35, v58);
			v60 = bic_r(v35, v58);
			v61 = any(&v59);
			if v61 {
				(((a4 as u64)) as *mut i64).write_unaligned((l64(a2)[last(&v59)] as i64));
				break 'b13;
			} else {
				break 'b13;
			}
		}
		v67 = any(&v60);
		if v67 {
			'b20: {
				v70 = ceq_r(v29, splat(4u32 as u32));
				v71 = and_r(v60, v70);
				v72 = bic_r(v60, v70);
				v73 = any(&v71);
				if v73 {
					'b21: {
						v77 = eq64(a2, splat64(v14 as u64));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							(((a3 as u64)) as *mut i64).write_unaligned(v14);
							(((a4 as u64)) as *mut i64).write_unaligned(v13);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v89 = any(&v79);
					if v89 {
						(((a3 as u64)) as *mut i64).write_unaligned((l64(add64(a2, splat64((1i64 as i64) as u64)))[last(&v79)] as i64));
						break 'b20;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			v83 = any(&v72);
			if v83 {
				(((a3 as u64)) as *mut i64).write_unaligned((l64(a2)[last(&v72)] as i64));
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

/// `atoms_find`, called.
pub(super) unsafe extern "C" fn i46be1f8dbb2a9f17(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v70: R<4>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v81: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: u64;
	let mut v144: R<4>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = (l64(a1)[first(&v3) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = lda_u64(a0, v3);
			v32 = add64(a0, splat64(8u64 as u64));
			v33 = lda_u32(v32, v3);
			v37 = lda_u32_o(add64(v31, cat_w(add_r(v33, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v38 = lda_u64(a0, v3);
			v39 = lda_u32(v32, v3);
			v43 = lda_u32_o(add64(v38, cat_w(add_r(v39, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v44 = add_r(v37, v43);
			v45 = lda_u64(a0, v3);
			v46 = lda_u32(v32, v3);
			v50 = lda_u32_o(add64(v45, cat_w(add_r(v46, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v51 = lda_u32(v32, v3);
			v52 = add_r(v51, splat(80u32 as u32));
			v55 = cat_w(and_r(v52, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v56 = lda_u64(a0, v3);
			v59 = lda_u32_o(add64(v56, cat_w(v52, R([vdupq_n_u32(0); 2]))), v3);
			v63 = lo::<2, 4>(add64(v55, mul64(sx64(v59), splat64((8i64 as i64) as u64))));
			v65 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v66 = cat_w(v50, R([vdupq_n_u32(0); 2]));
			v67 = add64(v66, splat64(1u64 as u64));
			v70 = cat_w(and_r((lo::<2, 4>(a2)), v50), R([vdupq_n_u32(0); 2]));
			(v76, v77, v78, v79, v80) = (v3, 0u64, v70, splat(v19 as u32), v7);
			'l3: loop {
				'b9: {
					v81 = any(&v76);
					if v81 {
						v89 = lt64(splat64(v77 as u64), v67);
						v90 = and_r(v76, v89);
						v91 = any(&v90);
						if v91 {
							'b14: {
								v94 = lda_u64(a0, v90);
								v97 = add_r(v63, mul_r(splat(8u32 as u32), (lo::<2, 4>(v78))));
								v100 = lda_u32(add64(v94, cat_w(v97, R([vdupq_n_u32(0); 2]))), v90);
								v102 = ceq_r(v100, splat(0u32 as u32));
								v103 = and_r(v90, v102);
								v104 = bsl_r(v103, splat(4294967295u32 as u32), v79);
								v105 = orr_r(v80, v103);
								v106 = bic_r(v90, v105);
								v107 = any(&v106);
								if v107 {
									'b15: {
										v110 = sub_r(v100, splat(1u32 as u32));
										v111 = lda_u64(a0, v106);
										v115 = lda_u32(add64(v111, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
										v116 = ceq_r(v115, v65);
										v118 = and_r(v116, cge_r(v110, v37));
										v120 = and_r(v118, clt_r(v110, v44));
										v121 = v120;
										v122 = and_r(v106, v121);
										v123 = any(&v122);
										if v123 {
											v132 = { let c0: R<2> = sub_r(v110, v37); ia43531ebcfe75fa2(cx, fp.wrapping_add(4608), v122[0], v122[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a1[0], a1[1], a1[2], a1[3]) };
											v133 = bsl_r(v122, v132, v120);
											v136 = v133;
											break 'b15;
										} else {
											v136 = v120;
											break 'b15;
										}
									}
									v137 = v136;
									v138 = and_r(v106, v137);
									v139 = bsl_r(v138, v110, v104);
									v140 = orr_r(v105, v138);
									(v126, v127) = (v140, v139);
									break 'b14;
								} else {
									(v126, v127) = (v105, v104);
									break 'b14;
								}
							}
							v128 = bic_r(v90, v126);
							v129 = any(&v128);
							if v129 {
								v142 = v77.wrapping_add(1u64);
								v144 = and_r(add64(v78, splat64(1u64 as u64)), v66);
								(v76, v77, v78, v79, v80) = (v128, v142, v144, v127, v126);
								continue 'l3;
							} else {
								(v83, v84) = (v126, v127);
								break 'b9;
							}
						} else {
							(v83, v84) = (v80, v79);
							break 'b9;
						}
					} else {
						(v83, v84) = (v80, v79);
						break 'b9;
					}
				}
				v85 = bic_r(v3, v83);
				v86 = bsl_r(v85, splat(4294967295u32 as u32), v84);
				v74 = v86;
				break 'b4;
			}
		} else {
			v72 = if2ae9c7e53a82e53(cx, fp.wrapping_add(0), v3[0], v3[1], v20, v24, a2[0], a2[1], a2[2], a2[3]);
			v74 = v72;
			break 'b4;
		}
	}
	return v74;
}

/// `wave_map_scan_inner`, called.
pub(super) unsafe extern "C" fn i4707c93c70f5486c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v221: u32;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v198: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v232: u32;
	let mut v227: u32;
	let mut v228: u64;
	let mut v230: u32;
	let mut v202: bool;
	let mut v217: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v238: u32;
	let mut v243: u64;
	let mut v244: bool;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v253: u64;
	let mut v254: bool;
	let mut v215: R<2>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v274: u64;
	let mut v275: bool;
	let mut v284: u64;
	let mut v285: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v321: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v337: u32;
	let mut v392: bool;
	let mut v379: u32;
	let mut v343: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v411: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v354: u32;
	let mut v352: u32;
	let mut v421: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v429: u32;
	let mut v435: u64;
	let mut v441: R<2>;
	let mut v443: u32;
	let mut v449: u64;
	let mut v455: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v375: u32;
	let mut v373: u32;
	let mut v457: u32;
	let mut v377: R<2>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(27136), v13[0], v13[1]);
	v70 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v13[0], v13[1], a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v13[0], v13[1], v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v13, v114);
			v116 = bic_r(v13, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v129 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v128);
					v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v136 = (((v129.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v137 = 4u32.wrapping_add(v136);
					v138 = (((v84 as u64)) as *const u32).read_unaligned();
					v139 = (fp as u64).wrapping_add(22272);
					(((v139 as u64)) as *mut u32).write_unaligned(0u32);
					v141 = (fp as u64).wrapping_add(22528);
					(((v141 as u64)) as *mut u32).write_unaligned(0u32);
					(v145, v146, v147, v148, v149, v150) = (v123, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v151 = any(&v145);
							if v151 {
								v159 = splat(if ((v146 < v134)) { u32::MAX } else { 0 });
								v160 = and_r(v145, v159);
								v161 = any(&v160);
								if v161 {
									'b24: {
										v165 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v172 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v146).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v175 = splat(if ((v172.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
										v176 = and_r(v160, v175);
										v177 = bic_r(v160, v176);
										v178 = bic_r(v177, v122);
										v179 = any(&v178);
										if v179 {
											'b27: {
												v182 = ib54aaa70aa288198(cx, fp.wrapping_add(27136), v178[0], v178[1], v129, v132, v146, v138);
												if v182 {
													v194 = bsl_r(v178, add_r(v147, splat(((v172 & 268435455u32)) as u32)), v147);
													(v200, v201) = (v194, v148);
													break 'b27;
												} else {
													v198 = bsl_r(v178, add_r(v148, splat(((v172 & 268435455u32)) as u32)), v148);
													(v200, v201) = (v147, v198);
													break 'b27;
												}
											}
											v202 = i177b73d00632dc27(cx, fp.wrapping_add(27136), v178[0], v178[1], v129, v132, v146, v138, v139, v141);
											if v202 {
												'b39: {
													v205 = bsl_r(v178, add_r(v149, splat(1u32 as u32)), v149);
													v206 = (((v141 as u64)) as *const u32).read_unaligned();
													if ((v206 == 4294967295u32)) {
														v213 = 0u32;
														break 'b39;
													} else {
														v211 = (((v141 as u64)) as *const u32).read_unaligned();
														v213 = v211;
														break 'b39;
													}
												}
												v215 = bsl_r(v178, add_r(v150, splat(v213 as u32)), v150);
												(v185, v186, v187, v188) = (v200, v201, v205, v215);
												break 'b24;
											} else {
												(v185, v186, v187, v188) = (v200, v201, v149, v150);
												break 'b24;
											}
										} else {
											(v185, v186, v187, v188) = (v147, v148, v149, v150);
											break 'b24;
										}
									}
									v189 = bic_r(v160, v122);
									v190 = any(&v189);
									if v190 {
										v217 = v146.wrapping_add(1u32);
										(v145, v146, v147, v148, v149, v150) = (v189, v217, v185, v186, v187, v188);
										continue 'l12;
									} else {
										(v153, v154, v155, v156) = (v186, v185, v187, v188);
										break 'b17;
									}
								} else {
									(v153, v154, v155, v156) = (v148, v147, v149, v150);
									break 'b17;
								}
							} else {
								(v153, v154, v155, v156) = (v148, v147, v149, v150);
								break 'b17;
							}
						}
						if v124 {
							'b30: {
								v221 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v221 != 0u32)) {
									v232 = 0u32;
									break 'b30;
								} else {
									v227 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v228 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v227);
									v230 = (((v228.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v232 = v230;
									break 'b30;
								}
							}
							v233 = v81.wrapping_add(28u64);
							v234 = (((v233 as u64)) as *const u32).read_unaligned();
							v235 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v234);
							v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v238 = 4u32.wrapping_mul(v137);
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v232 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
							v244 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v123[0], v123[1], v92, 4u32, v243);
							if ((!v244)) {
								return ;
							} else {
								if v124 {
									v253 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v237 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
									v254 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v123[0], v123[1], v92, 7u32, v253);
									if ((!v254)) {
										return ;
									} else {
										if v124 {
											v260 = v81.wrapping_add(72u64);
											v261 = (((v260 as u64)) as *const u32).read_unaligned();
											v262 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v261);
											v264 = (((v262.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v265 = v81.wrapping_add(76u64);
											v266 = (((v265 as u64)) as *const u32).read_unaligned();
											v267 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v266);
											v269 = (((v267.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v274 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v264 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
											v275 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v123[0], v123[1], v92, 18u32, v274);
											if ((!v275)) {
												return ;
											} else {
												if v124 {
													v284 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v269) as u32), v156), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
													v285 = i03eb0679bee478b4(cx, fp.wrapping_add(27136), v123[0], v123[1], v92, 19u32, v284);
													if ((!v285)) {
														return ;
													} else {
														if v124 {
															v292 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
															v293 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v292);
															i2742fcb777a18391(cx, fp.wrapping_add(27136), v123[0], v123[1], v129, v132, v293, v134, v138, 9u32);
															v295 = (((v260 as u64)) as *const u32).read_unaligned();
															v296 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v295);
															v297 = (((v265 as u64)) as *const u32).read_unaligned();
															v298 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v297);
															v300 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
															v301 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v300);
															v302 = (((v233 as u64)) as *const u32).read_unaligned();
															v303 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v123[0], v123[1], v67, v302);
															(v306, v307, v308, v309) = (v123, 0u32, splat(v264 as u32), splat(v269 as u32));
															'l52: loop {
																'b57: {
																	v310 = any(&v306);
																	if v310 {
																		v316 = splat(if ((v307 < v134)) { u32::MAX } else { 0 });
																		v317 = and_r(v306, v316);
																		v318 = any(&v317);
																		if v318 {
																			'b62: {
																				v321 = i177b73d00632dc27(cx, fp.wrapping_add(27136), v317[0], v317[1], v129, v132, v307, v138, v139, v141);
																				if ((!v321)) {
																					(v327, v328) = (v308, v309);
																					break 'b62;
																				} else {
																					if v318 {
																						'b72: {
																							v333 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v308));
																							v334 = add_r(v333, splat(8u32 as u32));
																							v336 = add64(splat64(v296 as u64), cat_w(v334, R([vdupq_n_u32(0); 2])));
																							v337 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v337 == 4294967295u32)) {
																								v343 = splat(4294967295u32 as u32);
																								break 'b72;
																							} else {
																								v343 = v309;
																								break 'b72;
																							}
																						}
																						'b82: {
																							{ let i = words2(v334); stj_u32(v317, v343, |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v345 = add_r(v333, splat(12u32 as u32));
																							v347 = add64(splat64(v296 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
																							v348 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v348 == 4294967295u32)) {
																								v354 = 0u32;
																								break 'b82;
																							} else {
																								v352 = (((v141 as u64)) as *const u32).read_unaligned();
																								v354 = v352;
																								break 'b82;
																							}
																						}
																						'b90: {
																							{ let i = words2(v345); stj_u32(v317, splat(v354 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v356 = (((v139 as u64)) as *const u32).read_unaligned();
																							v357 = 4u32.wrapping_add(v356);
																							v359 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							(((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v359.wrapping_mul(v307).wrapping_add(v357))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v308)[last(&v317)] as u32));
																							v368 = bsl_r(v317, add_r(v308, splat(1u32 as u32)), v308);
																							v369 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v369 == 4294967295u32)) {
																								v375 = 0u32;
																								break 'b90;
																							} else {
																								v373 = (((v141 as u64)) as *const u32).read_unaligned();
																								v375 = v373;
																								break 'b90;
																							}
																						}
																						v377 = bsl_r(v317, add_r(v309, splat(v375 as u32)), v309);
																						(v327, v328) = (v368, v377);
																						break 'b62;
																					} else {
																						(v327, v328) = (v308, v309);
																						break 'b62;
																					}
																				}
																			}
																			v329 = bic_r(v317, v122);
																			v330 = any(&v329);
																			if v330 {
																				v379 = v307.wrapping_add(1u32);
																				(v306, v307, v308, v309) = (v329, v379, v327, v328);
																				continue 'l52;
																			} else {
																				(v312, v313) = (v327, v328);
																				break 'b57;
																			}
																		} else {
																			(v312, v313) = (v308, v309);
																			break 'b57;
																		}
																	} else {
																		(v312, v313) = (v308, v309);
																		break 'b57;
																	}
																}
																if v124 {
																	(((v296.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v312)[last(&v123)] as u32));
																	(((v298.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v313)[last(&v123)] as u32));
																	(v388, v389, v390, v391) = (v123, 0u32, splat(v237 as u32), splat(v232 as u32));
																	'l65: loop {
																		'b75: {
																			v392 = any(&v388);
																			if v392 {
																				v398 = splat(if ((v389 < v134)) { u32::MAX } else { 0 });
																				v399 = and_r(v388, v398);
																				v400 = any(&v399);
																				if v400 {
																					'b85: {
																						v403 = v132.wrapping_add(324u64);
																						v404 = (((v403 as u64)) as *const u32).read_unaligned();
																						v411 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v404.wrapping_mul(v389).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v414 = splat(if ((v411.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																						v415 = and_r(v399, v414);
																						v416 = bic_r(v399, v415);
																						v417 = bic_r(v416, v122);
																						v418 = any(&v417);
																						if v418 {
																							v421 = ib54aaa70aa288198(cx, fp.wrapping_add(27136), v417[0], v417[1], v129, v132, v389, v138);
																							if v421 {
																								v429 = (((v403 as u64)) as *const u32).read_unaligned();
																								v435 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v429.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v435 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v390))[last(&v417)] as u32));
																								v441 = bsl_r(v417, add_r(v390, splat(((v411 & 268435455u32)) as u32)), v390);
																								(v424, v425) = (v441, v391);
																								break 'b85;
																							} else {
																								v443 = (((v403 as u64)) as *const u32).read_unaligned();
																								v449 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v443.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v449 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v391))[last(&v417)] as u32));
																								v455 = bsl_r(v417, add_r(v391, splat(((v411 & 268435455u32)) as u32)), v391);
																								(v424, v425) = (v390, v455);
																								break 'b85;
																							}
																						} else {
																							(v424, v425) = (v390, v391);
																							break 'b85;
																						}
																					}
																					v426 = bic_r(v399, v122);
																					v427 = any(&v426);
																					if v427 {
																						v457 = v389.wrapping_add(1u32);
																						(v388, v389, v390, v391) = (v426, v457, v424, v425);
																						continue 'l65;
																					} else {
																						(v394, v395) = (v425, v424);
																						break 'b75;
																					}
																				} else {
																					(v394, v395) = (v391, v390);
																					break 'b75;
																				}
																			} else {
																				(v394, v395) = (v391, v390);
																				break 'b75;
																			}
																		}
																		if v124 {
																			(((v301.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v394)[last(&v123)] as u32));
																			(((v301.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v395)[last(&v123)] as u32));
																			(((v303.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			return ;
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

/// `sk_atomic_register`, called.
pub(super) unsafe extern "C" fn i470e8eebd0aa627c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })));
				v35 = { let mut b = bits(&v27); let mut o = [0; 8]; if b != 0 { let _ix = words2(v11); let _ab: u64 = 0u64.wrapping_add((v9 as u64)); let xs = words2(v19); let ys = words2(orr_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `ch_fn_pattern`, called.
pub(super) unsafe extern "C" fn i472de7c1742b33ae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		v162 = fla((fp as u64).wrapping_add(0), 4);
		v163 = (fp as u64).wrapping_add(0);
		v164 = a5.wrapping_sub(v163);
		v165 = add64(v162, splat64(v164 as u64));
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = i09ff125e40cbf617(cx, fp.wrapping_add(4096), v20[0], v20[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v23[0], v23[1]);
			{ let v = v24; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v20, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v38 = i67be828f8f2f82a0(cx, fp.wrapping_add(4096), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], v37[0], v37[1]);
				v40 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 2]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `drop_parts_clear`'s chunk of every lane.
pub(super) unsafe fn i474b2f2b13788d8d(cx: Cx) {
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
	if4ce870b83bfadf6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `seq_line`, called.
pub(super) unsafe extern "C" fn i47740d06f0626428(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe extern "C" fn i478a804f3eb59813(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i351b23a19f9cdb54(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `house_probe_items`'s chunk of every lane.
pub(super) unsafe fn i47bd403babe59817(cx: Cx) {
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
	ia63ff11063363896(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_gate_gate_items`'s chunk of every lane.
pub(super) unsafe fn i47c53e235d4b4190(cx: Cx) {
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
	i0fb6aeeede9e3892(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `chains_measure`'s chunk of every lane.
pub(super) unsafe fn i47ed9a55b4f36ccd(cx: Cx) {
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
	i6fd868fc208ecc55(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_xknown`, called.
pub(super) unsafe extern "C" fn i481110c2119fd917(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: bool;
	let mut v17: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v23 = add_r(a1, splat(v22 as u32));
		v25 = add64(splat64(v17 as u64), cat_w(v23, R([vdupq_n_u32(0); 2])));
		v26 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v23), 1);
		v28 = ceq_r(v26, splat(1u32 as u32));
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i5aecb77b0e77bbdc(cx, fp.wrapping_add(10752), v29[0], v29[1], a0, a2);
			v33 = (v32 != 4294967295u32);
			(v36, v37) = (v29, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, v11);
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v1, v36);
		v39 = any(&v38);
		if v39 {
			v41 = ceq_r(v26, splat(2u32 as u32));
			v42 = v41;
			v43 = and_r(v38, v42);
			v44 = add_r(v23, splat(4u32 as u32));
			v47 = ldg_u32_o(base_on(&v43, 0u64.wrapping_add((v17 as u64))), ix_on(v43, v44), 1);
			v51 = and_r(v41, ceq_r(and_r(v47, splat(255u32 as u32)), splat(v19 as u32)));
			v52 = and_r(v38, v51);
			v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), splat(if v37 { u32::MAX } else { 0 }));
			v54 = orr_r(v36, v52);
			v55 = bic_r(v38, v54);
			v56 = any(&v55);
			if v56 {
				v61 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v55, v23), 1);
				v62 = ceq_r(v61, splat(2u32 as u32));
				v64 = orr_r(v62, ceq_r(v61, splat(4u32 as u32)));
				v67 = bsl_r(v55, orr_r(v64, ceq_r(v61, splat(5u32 as u32))), v53);
				v59 = v67;
				break 'b8;
			} else {
				v59 = v53;
				break 'b8;
			}
		} else {
			v59 = splat(if v37 { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v59;
}

/// `own_len`, called.
pub(super) unsafe extern "C" fn i4816197d30279b4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v16 = v15;
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v16);
			v20 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v22 = lda_u32_o(add64(v20, splat64(4u64 as u64)), v17);
			v23 = any(&v18);
			if v23 {
				v29 = lda_u64(a0, v18);
				v31 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
				v36 = lda_u32_o(add64(v29, cat_w(add_r(add_r(v31, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
				v37 = bsl_r(v18, v36, v22);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i6c5e93c4691d1d53(cx, fp.wrapping_add(0), v1[0], v1[1], v8);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

