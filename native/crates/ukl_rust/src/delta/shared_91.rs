//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
pub(super) unsafe fn icad89068990f91cb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v106: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: u32;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: u64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: u64;
	let mut v244: u32;
	let mut v246: R<4>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v252: u64;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: u32;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: u32;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v289: R<2>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v302: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v339: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v487: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: u32;
	let mut v498: u32;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<4>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v383: u32;
	let mut v384: R<2>;
	let mut v389: R<2>;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v352: u32;
	let mut v353: R<4>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v399: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v360: R<2>;
	let mut v363: R<4>;
	let mut v407: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v522: R<2>;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v554: R<4>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v560: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v373: R<4>;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v564: R<2>;
	let mut v570: R<2>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v431: u32;
	let mut v432: R<4>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v409: R<2>;
	let mut v411: u32;
	let mut v413: R<4>;
	let mut v418: R<4>;
	let mut v419: i32;
	let mut v423: R<2>;
	let mut v448: bool;
	let mut v444: R<2>;
	let mut v589: R<4>;
	let mut v621: R<2>;
	let mut v622: R<4>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v439: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v605: R<2>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v609: R<2>;
	let mut v627: bool;
	let mut v468: u32;
	let mut v469: R<4>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v450: R<2>;
	let mut v453: R<4>;
	let mut v615: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v476: R<2>;
	let mut v638: u32;
	let mut v639: R<4>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v646: R<2>;
	let mut v655: R<2>;
	let mut v661: R<2>;
	let mut v663: R<4>;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v675: R<2>;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v694: R<2>;
	let mut v695: R<4>;
	let mut v697: R<2>;
	v13 = k;
	v43 = 0u32;
	v71 = (l64(a3)[first(&v13)] as u64);
	v73 = eq64(a3, splat64(v71 as u64));
	v74 = bic_r(v13, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (cx.fp as u64 + 7936);
		v78 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v80 = (cx.fp as u64 + 49664);
		{ let f = [(v80 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
		v83 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v85 = ceq_r(v83, splat(4294967295u32 as u32));
		v86 = and_r(v13, v85);
		v87 = bic_r(v13, v86);
		v88 = any(&v87);
		if v88 {
			'b7: {
				v92 = (words2(v83)[first(&v87)] as u32);
				v93 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v87, a5, a3, v92);
				v95 = lda_u32(add64(a3, splat64(12u64 as u64)), v87);
				v100 = bsl_w(v87, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v83, v95), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v102 = lda_u32(add64(a3, splat64(16u64 as u64)), v87);
				v106 = bsl_w(v87, add64(splat64(a2 as u64), cat_w(mul_r(v83, v102), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v112 = mul64(cat_w(mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v114 = bsl_w(v87, add64(splat64(a4 as u64), v112), splat64(a4 as u64));
				v116 = bsl_w(v87, add64(splat64(a5 as u64), v112), splat64(a5 as u64));
				v119 = add_r(mul_r(sub_r(splat(a27 as u32), v93), splat(8u32 as u32)), a28);
				v120 = lda_u32(a3, v87);
				v125 = lda_u32(add64(v114, mul64(cat_w(add_r(splat(0u32 as u32), v120), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v87);
				v126 = cge_r(v119, v125);
				v127 = v126;
				v128 = bic_r(v87, v127);
				v129 = any(&v128);
				if v129 {
					v133 = lda_u32(add64(v116, splat64(360u64 as u64)), v128);
					v134 = cne_r(v133, splat(0u32 as u32));
					v135 = v134;
					v136 = bic_r(v128, v135);
					v138 = lda_u32(add64(v116, splat64(364u64 as u64)), v136);
					v141 = bsl_r(v128, orr_r(v134, cne_r(v138, splat(0u32 as u32))), v126);
					v144 = v141;
					break 'b7;
				} else {
					v144 = v126;
					break 'b7;
				}
			}
			v145 = v144;
			v146 = and_r(v87, v145);
			v147 = orr_r(v86, v146);
			v148 = bic_r(v87, v147);
			v149 = any(&v148);
			if v149 {
				v152 = lda_u32(add64(v100, splat64(0u64 as u64)), v148);
				v153 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v152);
				v155 = lda_u32(add64(v100, splat64(8u64 as u64)), v148);
				v156 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v155);
				v158 = lda_u32(add64(v100, splat64(12u64 as u64)), v148);
				v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v158);
				v161 = lda_u32(add64(v100, splat64(52u64 as u64)), v148);
				v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v161);
				v164 = lda_u32(add64(v100, splat64(4u64 as u64)), v148);
				v165 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v164);
				v167 = lda_u32(add64(v100, splat64(16u64 as u64)), v148);
				v168 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v167);
				v169 = add64(v165, splat64(324u64 as u64));
				v170 = lda_u32(v169, v148);
				v177 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v170, v119), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v148);
				v180 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v181 = and_r(v148, v180);
				v182 = orr_r(v147, v181);
				v183 = bic_r(v148, v182);
				v184 = any(&v183);
				if v184 {
					v187 = lda_u32(v106, v183);
					v189 = lda_u32(add64(v106, splat64(12u64 as u64)), v183);
					v190 = (words2(v187)[first(&v183)] as u32);
					v191 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v183, v153, v162, v165, v119, v190);
					v192 = (words2(v189)[first(&v183)] as u32);
					v193 = i59f8a4793265644b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v183, v153, v162, v165, v119, v190, v192);
					v194 = cne_r(v193, splat(4294967295u32 as u32));
					v196 = and_r(v194, cne_r(v193, splat(4294967294u32 as u32)));
					v198 = and_r(v196, cne_r(v193, splat(4294967293u32 as u32)));
					v202 = ceq_r(and_r(v198, cne_r(v193, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v203 = and_r(v183, v202);
					v204 = orr_r(v182, v203);
					v205 = bic_r(v183, v204);
					v206 = any(&v205);
					if v206 {
						'b16: {
							v209 = lda_u32(v169, v205);
							v216 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v209, v119), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v205);
							v217 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v153, v216, v187);
							v218 = and_r(v177, splat(268435455u32 as u32));
							v222 = lda_u32(add64(v153, cat_w(add_r(v217, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
							v223 = fla(cx.fp as u64 + 23552, 48);
							v224 = add64(v100, splat64(56u64 as u64));
							v225 = lda_u32(v224, v205);
							v226 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v77, v225);
							v227 = add64(v100, splat64(60u64 as u64));
							v228 = lda_u32(v227, v205);
							v229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v77, v228);
							v230 = fla(cx.fp as u64 + 25088, 48);
							v231 = (l64(v226)[first(&v205)] as u64);
							v233 = eq64(v226, splat64(v231 as u64));
							v234 = bic_r(v205, v233);
							v235 = (l64(v229)[first(&v205)] as u64);
							v237 = eq64(v229, splat64(v235 as u64));
							v238 = bic_r(v205, v237);
							v239 = orr_r(v234, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (l64(v100)[first(&v205)] as u64);
								v244 = (words2(v189)[first(&v205)] as u32);
								i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v243, v226, v229, 5u32, v244, 2u32);
								v246 = fla(cx.fp as u64 + 35840, 48);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v205, 48);
								break 'b16;
							} else {
								v249 = (l64(v100)[first(&v205)] as u64);
								v250 = (words2(v189)[first(&v205)] as u32);
								i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v249, v231, v235, 5u32, v250, 2u32);
								v252 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v252 as u64); 8], &v205, 48);
								break 'b16;
							}
						}
						'b21: {
							cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v205, 48);
							v257 = add_r(mul_r(v189, splat(8u32 as u32)), v193);
							v259 = lda_u32(add64(v162, splat64(324u64 as u64)), v205);
							v265 = lda_u32(add64(v162, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
							v266 = cne_r(v265, splat(0u32 as u32));
							v267 = (words2(v187)[first(&v205)] as u32);
							v268 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v153, v162, v165, v119, v267);
							v270 = cne_r(v268, splat(4294967295u32 as u32));
							v271 = and_r(v205, v270);
							v272 = any(&v271);
							if v272 {
								v274 = (words2(v187)[first(&v271)] as u32);
								v275 = (words2(v189)[first(&v271)] as u32);
								v276 = ib7cd9a8de9a8aa68(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v271, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v168, v119, v274, v275);
								v278 = ceq_r(v276, splat(4294967295u32 as u32));
								v279 = and_r(v271, v278);
								v280 = orr_r(v204, v279);
								v281 = bic_r(v271, v280);
								v282 = any(&v281);
								if v282 {
									'b27: {
										v289 = mul_r(splat(4u32 as u32), v276);
										v295 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v281);
										v296 = cat_w(v295, R([vdupq_n_u32(0); 2]));
										v302 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v281);
										v305 = add64(v296, sx64(v302));
										v306 = cne_r(v218, splat(268435455u32 as u32));
										v309 = and_r(v306, cne_r(v218, splat(268435454u32 as u32)));
										v310 = and_r(v281, v309);
										v311 = any(&v310);
										if v311 {
											v318 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v193), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v310);
											v319 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v77, v318);
											(v337, v338) = (v310, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v339 = any(&v337);
													if v339 {
														v347 = clt_r(v338, v222);
														v348 = and_r(v337, v347);
														v349 = any(&v348);
														if v349 {
															v352 = (words2(v338)[first(&v348)] as u32);
															v353 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v348, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v352);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v348, v319, v218, v338, v353);
															v355 = bic_r(v348, v280);
															v356 = any(&v355);
															if v356 {
																v360 = bsl_r(v355, add_r(v338, splat(1u32 as u32)), v338);
																(v337, v338) = (v355, v360);
																continue 'l26;
															} else {
																break 'b38;
															}
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												}
												'b50: {
													v341 = bic_r(v310, v280);
													v342 = v266;
													v343 = and_r(v341, v342);
													v344 = any(&v343);
													if v344 {
														v363 = iea9352d60f98d234(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v343, splat64(v77 as u64), v153, v162, v223, v165, v119);
														i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v343, v319, v218, v222, v363);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v368 = eq64(v296, splat64((0i64 as i64) as u64));
												v369 = bic_r(v341, v368);
												v371 = bsl_r(v369, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v373 = lda_u64(add64(v319, splat64(600u64 as u64)), v341);
												v378 = add64(v319, add64(v373, cat_w(mul_r(splat(4u32 as u32), v218), R([vdupq_n_u32(0); 2]))));
												v379 = v371;
												sta_u32(v378, v341, v379);
												ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v341, v319, v218, v379);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v327 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v281);
									v328 = eq64(v296, v305);
									v331 = orr_r(v328, ceq_r(v327, splat(268435455u32 as u32)));
									v332 = and_r(v281, v331);
									v333 = orr_r(v280, v332);
									v334 = bic_r(v281, v333);
									v335 = any(&v334);
									if v335 {
										'b47: {
											v383 = (words2(v187)[first(&v334)] as u32);
											v384 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v334, v153, v162, v165, v119, v383);
											v389 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v384), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v334);
											v390 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v334, v77, v389);
											v392 = lt64s(splat64((0i64 as i64) as u64), v296);
											v393 = and_r(v334, v392);
											v394 = any(&v393);
											if v394 {
												(v405, v406) = (v393, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v407 = any(&v405);
														if v407 {
															v426 = clt_r(v406, v222);
															v427 = and_r(v405, v426);
															v428 = any(&v427);
															if v428 {
																v431 = (words2(v406)[first(&v427)] as u32);
																v432 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v427, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v431);
																i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v427, v390, v327, v406, v432);
																v434 = bic_r(v427, v333);
																v435 = any(&v434);
																if v435 {
																	v439 = bsl_r(v434, add_r(v406, splat(1u32 as u32)), v406);
																	(v405, v406) = (v434, v439);
																	continue 'l46;
																} else {
																	break 'b60;
																}
															} else {
																break 'b60;
															}
														} else {
															break 'b60;
														}
													}
													v409 = bic_r(v393, v333);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v409, v390, v327, v222, v296);
													v411 = ((-1i64 as i32) as u32);
													v413 = lda_u64(add64(v390, splat64(600u64 as u64)), v409);
													v418 = add64(v390, add64(v413, cat_w(mul_r(splat(4u32 as u32), v327), R([vdupq_n_u32(0); 2]))));
													v419 = (v411 as i32);
													sta_u32(v418, v409, splat(v419 as u32));
													ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v409, v390, v327, splat(v419 as u32));
													v423 = bsl_r(v409, add_r(v327, splat(1u32 as u32)), v327);
													v399 = v423;
													break 'b47;
												}
											} else {
												v399 = v327;
												break 'b47;
											}
										}
										'b62: {
											v401 = lt64s(splat64((0i64 as i64) as u64), v305);
											v402 = and_r(v334, v401);
											v403 = any(&v402);
											if v403 {
												(v446, v447) = (v402, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v448 = any(&v446);
														if v448 {
															v463 = clt_r(v447, v222);
															v464 = and_r(v446, v463);
															v465 = any(&v464);
															if v465 {
																v468 = (words2(v447)[first(&v464)] as u32);
																v469 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v468);
																i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, v390, v399, v447, v469);
																v471 = bic_r(v464, v333);
																v472 = any(&v471);
																if v472 {
																	v476 = bsl_r(v471, add_r(v447, splat(1u32 as u32)), v447);
																	(v446, v447) = (v471, v476);
																	continue 'l61;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v450 = bic_r(v402, v333);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v450, v390, v399, v222, v305);
													v453 = lda_u64(add64(v390, splat64(600u64 as u64)), v450);
													sta_u32(add64(v390, add64(v453, cat_w(mul_r(splat(4u32 as u32), v399), R([vdupq_n_u32(0); 2])))), v450, splat((1i64 as i32) as u32));
													ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v450, v390, v399, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v444 = orr_r(v333, v334);
										v285 = v444;
										break 'b21;
									} else {
										v285 = v333;
										break 'b21;
									}
								} else {
									v285 = v280;
									break 'b21;
								}
							} else {
								v285 = v204;
								break 'b21;
							}
						}
						v286 = bic_r(v205, v285);
						v287 = any(&v286);
						if v287 {
							v480 = ceq_r(v218, splat(268435455u32 as u32));
							v481 = and_r(v286, v480);
							v482 = orr_r(v285, v481);
							v483 = bic_r(v286, v482);
							v484 = any(&v483);
							if v484 {
								'b41: {
									v487 = lda_u32(v169, v483);
									v494 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v487, v119), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v483);
									v496 = v494;
									v497 = (words2(v187)[first(&v483)] as u32);
									v498 = (words2(v189)[first(&v483)] as u32);
									v499 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v483, v153, v162, v165, v119, v497, v498);
									v500 = i6c7e9085b7b87d9b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v483, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v168, v119, v217, v499, v497, v498);
									v501 = v266;
									v502 = and_r(v483, v501);
									v503 = fla(cx.fp as u64 + 23584, 48);
									v504 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v506 = and_r(v266, cne_r(v504, splat(0u32 as u32)));
									v507 = v506;
									v508 = and_r(v483, v507);
									v509 = any(&v508);
									if v509 {
										v512 = fla(cx.fp as u64 + 27648, 128);
										v513 = i9acfd6d6108418a2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v508, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v512);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v516 = v496;
									v518 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v516.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v519 = and_r(v483, v518);
									v520 = any(&v519);
									if v520 {
										'b63: {
											v522 = lda_u32(v224, v519);
											v523 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v519, v77, v522);
											v524 = i269670c4d7aab6be(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v519, splat64(v77 as u64), v162, v168, v500, v222, v191);
											v525 = mul_r(splat(8u32 as u32), v218);
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v519, v191);
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v519, v524);
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v519, splat(0u32 as u32));
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v519, splat(268435455u32 as u32));
											v554 = add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
											v555 = and_r(v519, v507);
											v556 = bic_r(v519, v507);
											v557 = any(&v555);
											if v557 {
												v564 = mul_r(splat(8u32 as u32), v191);
												v570 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v564, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v555);
												v576 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v564, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v555);
												v578 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v555, v77, v570, v524, sub_r(v576, splat(1u32 as u32)));
												v579 = lo::<2, 4>(v578);
												v582 = v579;
												break 'b63;
											} else {
												v582 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v554, v519, bsl_r(v556, splat(0u32 as u32), v582));
											v589 = add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
											sta_u32(v589, v519, bsl_r(v556, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v519, splat(0u32 as u32));
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v519, splat(0u32 as u32));
											if v557 {
												v605 = lda_u32(v227, v555);
												v606 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v555, v77, v605);
												v607 = fla(cx.fp as u64 + 27648, 128);
												v609 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i818294a6de9c1644(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v555, splat64(v77 as u64), v162, v223, v606, v193, v607, v222, splat(if false { u32::MAX } else { 0 }), orr_r(v609, add_r(v218, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v615 = orr_r(v482, v519);
										v560 = v615;
										break 'b57;
									} else {
										v560 = v482;
										break 'b57;
									}
								}
								v561 = bic_r(v483, v560);
								v562 = any(&v561);
								if v562 {
									v621 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v193), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v561);
									v622 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v561, v77, v621);
									(v625, v626) = (v561, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v627 = any(&v625);
											if v627 {
												v633 = clt_r(v626, v222);
												v634 = and_r(v625, v633);
												v635 = any(&v634);
												if v635 {
													v638 = (words2(v626)[first(&v634)] as u32);
													v639 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v638);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, v622, v218, v626, v639);
													v641 = bic_r(v634, v560);
													v642 = any(&v641);
													if v642 {
														v646 = bsl_r(v641, add_r(v626, splat(1u32 as u32)), v626);
														(v625, v626) = (v641, v646);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v629 = and_r(v561, v501);
											v630 = any(&v629);
											if v630 {
												v655 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v500), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v629);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v629, v622, v218, v222, cat_w(sub_r(splat(4294967295u32 as u32), v655), R([vdupq_n_u32(0); 2])));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v661 = v516;
											v663 = lda_u64(add64(v622, splat64(600u64 as u64)), v561);
											v668 = add64(v622, add64(v663, cat_w(mul_r(splat(4u32 as u32), v218), R([vdupq_n_u32(0); 2]))));
											v669 = v661;
											sta_u32(v668, v561, v669);
											ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v561, v622, v218, v669);
											v672 = and_r(v561, v507);
											v673 = any(&v672);
											if v673 {
												v675 = lda_u32(v227, v672);
												v676 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, v77, v675);
												v677 = fla(cx.fp as u64 + 27648, 128);
												v678 = i269670c4d7aab6be(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, splat64(v77 as u64), v162, v168, v500, v222, v191);
												v679 = cne_r(v678, splat(4294967295u32 as u32));
												v680 = R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i818294a6de9c1644(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, splat64(v77 as u64), v162, v223, v676, v193, v677, v222, v679, orr_r(v680, add_r(v218, splat(1u32 as u32))));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v688 = and_r(v506, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v516.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v689 = and_r(v561, v688);
										v690 = any(&v689);
										if v690 {
											v692 = lda_u32(v227, v689);
											v693 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v689, v77, v692);
											v694 = lda_u32(v224, v689);
											v695 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v689, v77, v694);
											v697 = lda_u32(add64(v695, splat64(360u64 as u64)), v689);
											ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v689, v693, v697, v193, v622, v218);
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
		} else {
			return ;
		}
	} else {
		ie5cf7a0029b691b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v71, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f17_size`, called.
pub(super) unsafe fn icadbd9a609c30c02(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i1aa0ba8139ab61a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `wave_join_count_inner`, called.
pub(super) unsafe fn icb266051a71e292a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v158: R<4>;
	let mut v162: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v178: u32;
	let mut v182: R<2>;
	let mut v184: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i36e9aaa82034b0f9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, splat64(v118 as u64), splat64(v124 as u64), splat64(v121 as u64), v85, v125, 2u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v148 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v149 = bic_r(v131, v148);
					v151 = splat(if ((v141 == v141)) { u32::MAX } else { 0 });
					v152 = bic_r(v131, v151);
					v153 = orr_r(v149, v152);
					v154 = any(&v153);
					if v154 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, splat64(v138 as u64), splat64(v141 as u64), 8u32, v143, v145);
						v158 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v162 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v162 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v167 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v167);
				v170 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v170);
				v172 = (((v122 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v172);
				v174 = (((v136 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v174);
				v176 = i540fc0ba7e3bd0b8(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), splat64(v118 as u64), splat64(v168 as u64), splat64(v171 as u64), splat64(v173 as u64), splat64(v175 as u64), v135, splat64(v121 as u64), v85, v126, 2u32);
				v178 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v85), splat(3u32 as u32))));
				v184 = add64(splat64(v121 as u64), cat_w(v182, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v182); stj_u32(v131, orr_r(splat(536870912u32 as u32), v176), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn icb3a924709618719(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v4, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v52 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
				v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
				v58 = clt_r(v56, v54);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, splat(0u32 as u32), v54);
				v61 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v62 = fla(cx.fp as u64 + 25600, 216);
				v63 = (l64(v11)[first(&v47)] as u64);
				v65 = eq64(v11, splat64(v63 as u64));
				v66 = bic_r(v47, v65);
				v67 = any(&v66);
				if v67 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v73 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v77 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v80 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v81 = fla(cx.fp as u64 + 32512, 216);
				if v67 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v11);
					v84 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, v63);
					v88 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v92 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v93 = add_r(v80, v92);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v95 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(4u64 as u64)), v47);
			v98 = mul_r(v93, v97);
			v100 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v102 = clt_r(v100, v98);
			v103 = bic_r(v47, v102);
			v106 = bsl_r(v47, add_r(v60, bsl_r(v103, splat(0u32 as u32), v98)), splat(0u32 as u32));
			v70 = v106;
			break 'b8;
		} else {
			v70 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v70;
}

/// `probe_bound`, called.
pub(super) unsafe fn icb3b68ccbfdf0544(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v115: R<4>;
	let mut v117: u64;
	let mut v121: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v129: R<4>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: bool;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v164: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v176: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v178: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v246: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v179: R<2>;
	let mut v255: u32;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v260: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v212: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v268: bool;
	let mut v277: u32;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v270: R<2>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v271: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v315: R<2>;
	let mut v330: bool;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v332: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v400: bool;
	let mut v355: bool;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: u32;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v433: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: u32;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v444: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v511: R<4>;
	let mut v513: u64;
	let mut v517: R<2>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v452: R<4>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v460: u64;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v544: u64;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<4>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v472: R<2>;
	let mut v476: u32;
	let mut v477: u32;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v552: R<4>;
	let mut v556: R<4>;
	let mut v571: bool;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v585: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v485: R<2>;
	let mut v593: u32;
	let mut v594: R<4>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v602: u32;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v612: bool;
	let mut v623: u32;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v631: R<4>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v639: u64;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v651: R<2>;
	let mut v656: R<2>;
	let mut v672: u32;
	let mut v665: R<4>;
	let mut v658: R<4>;
	let mut v659: u32;
	let mut v666: R<4>;
	let mut v667: u32;
	let mut v668: R<4>;
	let mut v670: R<2>;
	let mut v688: R<2>;
	let mut v660: R<4>;
	let mut v661: R<4>;
	let mut v663: R<4>;
	let mut v678: u32;
	let mut v681: u32;
	v12 = k;
	v15 = 0u32;
	v31 = 0u64;
	v33 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v12, splat(v33 as u32), splat(v15 as u32), splat64(v31 as u64), splat(0u32 as u32), splat64(v31 as u64), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32));
	'l1: loop {
		v53 = any(&v35);
		if v53 {
			v56 = cne_r(v36, splat(4294967295u32 as u32));
			v57 = and_r(v35, v56);
			v58 = any(&v57);
			if v58 {
				'b8: {
					v61 = fla(cx.fp as u64 + 768, 80);
					v62 = fla(cx.fp as u64 + 3328, 80);
					v64 = splat(if ((a0 == a0)) { u32::MAX } else { 0 });
					v65 = bic_r(v57, v64);
					v66 = any(&v65);
					if v66 {
						iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v57, splat64(a0 as u64), v36);
						v70 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v57, 80);
						break 'b8;
					} else {
						ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v57, a0, v36);
						v74 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v57, 80);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v57, 80);
				v78 = fla(cx.fp as u64 + 816, 80);
				v79 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
				v80 = fla(cx.fp as u64 + 812, 80);
				v81 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
				v82 = sub_r(v79, v81);
				v83 = fla(cx.fp as u64 + 820, 80);
				v84 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
				v85 = bsl_r(v57, v84, v36);
				v86 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64 + 768), iota(0), 80); core::ptr::copy(f[first(&v57)] as *const u8, (v86 as u64) as *mut u8, 80); }
				v89 = ceq_r(v82, splat(0u32 as u32));
				v90 = and_r(v57, v89);
				v91 = bic_r(v57, v90);
				v92 = any(&v91);
				if v92 {
					'b15: {
						v94 = fla(cx.fp as u64 + 832, 80);
						v95 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v96 = v95;
						v97 = and_r(v91, v96);
						v98 = any(&v97);
						if v98 {
							'b16: {
								v101 = a0.wrapping_add(304u64);
								v102 = (((v101 as u64)) as *const u32).read_unaligned();
								if ((v102 != 0u32)) {
									v115 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
									v117 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v121 = bsl_r(v97, splat(((((v117.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v37);
									v126 = lda_u64(add64(v115, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v121)), R([vdupq_n_u32(0); 2]))), v97);
									v127 = bsl_w(v97, v126, v38);
									(v131, v132) = (v127, v121);
									break 'b16;
								} else {
									v129 = bsl_w(v97, splat64(0u64 as u64), v38);
									(v131, v132) = (v129, v37);
									break 'b16;
								}
							}
							v134 = eq64(v131, splat64(0u64 as u64));
							v135 = and_r(v97, v134);
							v137 = bsl_r(v135, add_r(v39, v82), v39);
							v138 = orr_r(v90, v135);
							v139 = bic_r(v97, v138);
							v140 = any(&v139);
							if v140 {
								v142 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v144 = lda_u32(add64(v142, splat64(632u64 as u64)), v139);
								v146 = v131;
								v154 = bsl_w(v139, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v40);
								v155 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v156 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v139, splat64(a0 as u64), 0u32);
								v164 = bsl_r(v139, and_r((lo::<2, 4>(shr64(mul64(v156, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v144), v41);
								v170 = lda_u32(add64(v155, add64(v131, cat_w(mul_r(splat(4u32 as u32), v164), R([vdupq_n_u32(0); 2])))), v139);
								(v173, v174, v175) = (v139, v170, v137);
								'l23: loop {
									'b31: {
										v176 = any(&v173);
										if v176 {
											v182 = cne_r(v174, splat(0u32 as u32));
											v183 = and_r(v173, v182);
											v184 = any(&v183);
											if v184 {
												'b38: {
													v187 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v189 = sub_r(add_r(v187, v174), splat(1u32 as u32));
													v190 = (((v101 as u64)) as *const u32).read_unaligned();
													v191 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v61, v189, splat(v190 as u32));
													v192 = ceq_r(v191, splat((0i64 as i32) as u32));
													v193 = v192;
													v194 = and_r(v183, v193);
													v195 = any(&v194);
													if v195 {
														v198 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v201 = iaf6ba7895734d37e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v194, splat64(a0 as u64), v61, sub_r(add_r(v198, v174), splat(1u32 as u32)));
														v203 = bsl_r(v194, ceq_r(v201, R([vdupq_n_u32(0); 2])), v192);
														v206 = v203;
														break 'b38;
													} else {
														v206 = v192;
														break 'b38;
													}
												}
												v207 = v206;
												v208 = and_r(v183, v207);
												v210 = bsl_r(v208, add_r(v175, splat(1u32 as u32)), v175);
												if v184 {
													v212 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
													v219 = lda_u32(add64(v212, add64(v154, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v183);
													v220 = bsl_r(v183, v219, v174);
													(v173, v174, v175) = (v183, v220, v210);
													continue 'l23;
												} else {
													v178 = v210;
													break 'b31;
												}
											} else {
												v178 = v175;
												break 'b31;
											}
										} else {
											v178 = v175;
											break 'b31;
										}
									}
									v179 = orr_r(v138, v139);
									(v106, v107, v108, v109, v110, v111) = (v179, v178, v132, v131, v154, v164);
									break 'b15;
								}
							} else {
								(v106, v107, v108, v109, v110, v111) = (v138, v137, v132, v131, v40, v41);
								break 'b15;
							}
						} else {
							(v106, v107, v108, v109, v110, v111) = (v90, v39, v37, v38, v40, v41);
							break 'b15;
						}
					}
					v112 = bic_r(v91, v106);
					v113 = any(&v112);
					if v113 {
						'b24: {
							v223 = a0.wrapping_add(304u64);
							v224 = (((v223 as u64)) as *const u32).read_unaligned();
							v225 = (v224 != 0u32);
							if v225 {
								v228 = i611a7e471f276d01(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v112, splat64(a0 as u64), v36);
								v230 = bsl_r(v112, ceq_r(v228, R([vdupq_n_u32(0); 2])), splat(if v225 { u32::MAX } else { 0 }));
								v233 = v230;
								break 'b24;
							} else {
								v233 = splat(if v225 { u32::MAX } else { 0 });
								break 'b24;
							}
						}
						v234 = v233;
						v235 = and_r(v112, v234);
						v236 = orr_r(v106, v235);
						v237 = bic_r(v112, v236);
						v238 = any(&v237);
						if v238 {
							v240 = iee3393f8c39f80d1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v237, splat64(a0 as u64), v61);
							v241 = v240;
							v242 = and_r(v237, v241);
							v243 = a0.wrapping_add(332u64);
							v244 = (((base_on(&v242, (v243 as u64)) as u64)) as *const u32).read_unaligned();
							v245 = a0.wrapping_add(328u64);
							v246 = (((base_on(&v242, (v245 as u64)) as u64)) as *const u32).read_unaligned();
							v249 = bsl_r(v242, add_r(v107, splat(v244.wrapping_sub(v246) as u32)), v107);
							v250 = orr_r(v236, v242);
							v251 = bic_r(v237, v250);
							v252 = any(&v251);
							if v252 {
								v255 = (((v223 as u64)) as *const u32).read_unaligned();
								if ((v255 == 0u32)) {
									v260 = bsl_r(v251, add_r(v249, v82), v249);
									(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v260, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
									continue 'l1;
								} else {
									if v252 {
										(v265, v266, v267) = (v251, splat(0u32 as u32), v42);
										'l43: loop {
											'b48: {
												v268 = any(&v265);
												if v268 {
													'b49: {
														v277 = (((v223 as u64)) as *const u32).read_unaligned();
														v278 = clt_r(v266, splat(v277 as u32));
														v279 = v278;
														v280 = and_r(v265, v279);
														v281 = fla(cx.fp as u64 + 824, 80);
														v282 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
														v284 = and_r(v278, clt_r(v266, v282));
														v285 = v284;
														v286 = and_r(v265, v285);
														v287 = any(&v286);
														if v287 {
															v290 = fla(cx.fp as u64 + 792, 80);
															v291 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
															v294 = lda_u8(add64(v291, cat_w(v266, R([vdupq_n_u32(0); 2]))), v286);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v303 = bsl_r(v286, and_r((lo::<2, 4>(shrv64(splat64(v297 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v266), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v267);
															v305 = bsl_r(v286, ceq_r(v295, v303), v284);
															(v308, v309) = (v305, v303);
															break 'b49;
														} else {
															(v308, v309) = (v284, v267);
															break 'b49;
														}
													}
													v310 = v308;
													v311 = and_r(v265, v310);
													v312 = any(&v311);
													if v312 {
														v315 = bsl_r(v311, add_r(v266, splat(1u32 as u32)), v266);
														(v265, v266, v267) = (v311, v315, v309);
														continue 'l43;
													} else {
														v270 = v309;
														break 'b48;
													}
												} else {
													v270 = v267;
													break 'b48;
												}
											}
											'b55: {
												v271 = (((v223 as u64)) as *const u32).read_unaligned();
												v273 = ceq_r(v266, splat(v271 as u32));
												v274 = and_r(v251, v273);
												v275 = any(&v274);
												if v275 {
													v318 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v319 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
													(v327, v328, v329) = (v274, v318, v319);
													'l54: loop {
														'b62: {
															v330 = any(&v327);
															if v330 {
																v335 = clt_r(v328, v329);
																v336 = and_r(v327, v335);
																v337 = any(&v336);
																if v337 {
																	v341 = R(core::array::from_fn(|r| vshlq_u32(add_r(v328, v329).0[r], vdupq_n_s32(-1))));
																	v342 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v336, splat64(a0 as u64), v61, v341, v266);
																	v344 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v342.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v345 = and_r(v336, v344);
																	v346 = bic_r(v336, v344);
																	v348 = bsl_r(v345, add_r(v341, splat(1u32 as u32)), v328);
																	v349 = bsl_r(v346, v341, v329);
																	(v327, v328, v329) = (v336, v348, v349);
																	continue 'l54;
																} else {
																	break 'b62;
																}
															} else {
																break 'b62;
															}
														}
														v332 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v352, v353, v354) = (v274, v328, v332);
														'l64: loop {
															'b74: {
																v355 = any(&v352);
																if v355 {
																	v363 = clt_r(v353, v354);
																	v364 = and_r(v352, v363);
																	v365 = any(&v364);
																	if v365 {
																		v369 = R(core::array::from_fn(|r| vshlq_u32(add_r(v353, v354).0[r], vdupq_n_s32(-1))));
																		v370 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v364, splat64(a0 as u64), v61, v369, v266);
																		v372 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v370.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v373 = and_r(v364, v372);
																		v374 = bic_r(v364, v372);
																		v376 = bsl_r(v373, add_r(v369, splat(1u32 as u32)), v353);
																		v377 = bsl_r(v374, v369, v354);
																		(v352, v353, v354) = (v364, v376, v377);
																		continue 'l64;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v359 = bsl_r(v274, add_r(v249, sub_r(v353, v328)), v249);
															v360 = orr_r(v250, v274);
															(v322, v323) = (v360, v359);
															break 'b55;
														}
													}
												} else {
													(v322, v323) = (v250, v249);
													break 'b55;
												}
											}
											v324 = bic_r(v251, v322);
											v325 = any(&v324);
											if v325 {
												v380 = fla(cx.fp as u64 + 9216, 80);
												cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v324, 80);
												v382 = fla(cx.fp as u64 + 9280, 80);
												v383 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v384 = v383;
												v385 = and_r(v324, v384);
												v386 = bic_r(v324, v384);
												v387 = bsl_r(v385, splat(0u32 as u32), v43);
												v388 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
												v390 = lda_u32(add64(v388, splat64(36u64 as u64)), v386);
												v391 = bsl_r(v386, v390, v387);
												v392 = bsl_r(v324, v391, v44);
												(v395, v396, v397, v398, v399) = (v324, splat(0u32 as u32), splat(4294967295u32 as u32), v45, v46);
												'l63: loop {
													'b71: {
														v400 = any(&v395);
														if v400 {
															v406 = clt_r(v396, v392);
															v409 = and_r(v406, ceq_r(v397, splat(4294967295u32 as u32)));
															v410 = and_r(v395, v409);
															v411 = any(&v410);
															if v411 {
																v414 = (words2(v396)[first(&v410)] as u32);
																v415 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v410, v61, v414);
																v417 = lda_u32(add64(v415, splat64(4u64 as u64)), v410);
																v418 = ceq_r(v417, splat(2u32 as u32));
																v419 = v418;
																v420 = and_r(v410, v419);
																v422 = lda_u32(add64(v415, splat64(0u64 as u64)), v420);
																v423 = (((base_on(&v420, (v223 as u64)) as u64)) as *const u32).read_unaligned();
																v425 = and_r(v418, cge_r(v422, splat(v423 as u32)));
																(v428, v429, v430, v431, v432) = (v410, splat(0u32 as u32), v425, v398, v399);
																'l75: loop {
																	'b84: {
																		v433 = any(&v428);
																		if v433 {
																			v444 = (((v223 as u64)) as *const u32).read_unaligned();
																			v447 = and_r(clt_r(v429, splat(v444 as u32)), v430);
																			v448 = and_r(v428, v447);
																			v449 = any(&v448);
																			if v449 {
																				v452 = add64(v415, splat64(8u64 as u64));
																				v456 = lda_u16(add64(v452, cat_w(mul_r(splat(2u32 as u32), v429), R([vdupq_n_u32(0); 2]))), v448);
																				v458 = bsl_r(v448, v456, v431);
																				v460 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v466 = bsl_r(v448, and_r((lo::<2, 4>(shrv64(splat64(v460 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v429), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v432);
																				v468 = bsl_r(v448, ceq_r(v458, v466), v430);
																				if v449 {
																					v472 = bsl_r(v448, add_r(v429, splat(1u32 as u32)), v429);
																					(v428, v429, v430, v431, v432) = (v448, v472, v468, v458, v466);
																					continue 'l75;
																				} else {
																					(v435, v436, v437) = (v468, v458, v466);
																					break 'b84;
																				}
																			} else {
																				(v435, v436, v437) = (v430, v431, v432);
																				break 'b84;
																			}
																		} else {
																			(v435, v436, v437) = (v430, v431, v432);
																			break 'b84;
																		}
																	}
																	'b95: {
																		v439 = ceq_r(v435, R([vdupq_n_u32(0); 2]));
																		v440 = and_r(v410, v439);
																		v441 = bic_r(v410, v440);
																		v442 = any(&v441);
																		if v442 {
																			i2d18b11ba4c1c3d0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v441, splat64(a0 as u64), v415);
																			v476 = (((v243 as u64)) as *const u32).read_unaligned();
																			v477 = (((v245 as u64)) as *const u32).read_unaligned();
																			v479 = bsl_r(v441, splat(v476.wrapping_sub(v477) as u32), v397);
																			v482 = v479;
																			break 'b95;
																		} else {
																			v482 = v397;
																			break 'b95;
																		}
																	}
																	if v411 {
																		v485 = bsl_r(v410, add_r(v396, splat(1u32 as u32)), v396);
																		(v395, v396, v397, v398, v399) = (v410, v485, v482, v436, v437);
																		continue 'l63;
																	} else {
																		(v402, v403, v404) = (v482, v436, v437);
																		break 'b71;
																	}
																}
															} else {
																(v402, v403, v404) = (v397, v398, v399);
																break 'b71;
															}
														} else {
															(v402, v403, v404) = (v397, v398, v399);
															break 'b71;
														}
													}
													if v325 {
														'b87: {
															v488 = ceq_r(v402, splat(4294967295u32 as u32));
															v489 = v488;
															v490 = and_r(v324, v489);
															v491 = (((base_on(&v490, (v223 as u64)) as u64)) as *const u32).read_unaligned();
															v493 = and_r(v488, splat(if ((v491 == 1u32)) { u32::MAX } else { 0 }));
															v494 = v493;
															v495 = and_r(v324, v494);
															v496 = fla(cx.fp as u64 + 800, 80);
															v497 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
															v499 = and_r(v493, ne64(v497, splat64(0u64 as u64)));
															v500 = v499;
															v501 = and_r(v324, v500);
															v502 = fla(cx.fp as u64 + 808, 80);
															v503 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
															v506 = and_r(v499, cne_r(v503, splat(2u32 as u32)));
															v507 = and_r(v324, v506);
															v508 = any(&v507);
															if v508 {
																v511 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v513 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v517 = bsl_r(v507, splat(((((v513.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v47);
																v518 = ie683718d4ef0de9e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v507, v511, v517);
																v520 = v518;
																v522 = ne64(v520, splat64(0u64 as u64));
																v523 = and_r(v507, v522);
																v524 = any(&v523);
																if v524 {
																	'b96: {
																		v541 = fla(cx.fp as u64 + 7168, 8);
																		v542 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v523, splat64(a0 as u64), 0u32);
																		v543 = fla(cx.fp as u64 + 7424, 8);
																		v544 = (l64(v520)[first(&v523)] as u64);
																		v546 = eq64(v520, splat64(v544 as u64));
																		v547 = bic_r(v523, v546);
																		v548 = any(&v547);
																		if v548 {
																			i47258c492e92bd70(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v523, v520, v542);
																			v552 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v523, 8);
																			break 'b96;
																		} else {
																			ic8983afed1aaf506(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v523, v544, v542);
																			v556 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v523, 8);
																			break 'b96;
																		}
																	}
																	cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v523, 8);
																	v560 = fla(cx.fp as u64 + 7172, 8);
																	v561 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																	v562 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																	v564 = bsl_r(v523, sub_r(v561, v562), v402);
																	(v527, v528) = (v564, v517);
																	break 'b87;
																} else {
																	(v527, v528) = (v402, v517);
																	break 'b87;
																}
															} else {
																(v527, v528) = (v402, v47);
																break 'b87;
															}
														}
														cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v324, 80);
														v530 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v531 = v530;
														v532 = and_r(v324, v531);
														v533 = bic_r(v324, v531);
														v534 = bsl_r(v532, splat(0u32 as u32), v48);
														v535 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
														v537 = lda_u32(add64(v535, splat64(36u64 as u64)), v533);
														v538 = bsl_r(v533, v537, v534);
														v539 = bsl_r(v324, v538, v49);
														(v566, v567, v568, v569, v570) = (v324, splat(0u32 as u32), v527, v50, v51);
														'l94: loop {
															'b103: {
																v571 = any(&v566);
																if v571 {
																	v585 = clt_r(v567, v539);
																	v588 = and_r(v585, ceq_r(v568, splat(4294967295u32 as u32)));
																	v589 = and_r(v566, v588);
																	v590 = any(&v589);
																	if v590 {
																		v593 = (words2(v567)[first(&v589)] as u32);
																		v594 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v589, v61, v593);
																		v596 = lda_u32(add64(v594, splat64(4u64 as u64)), v589);
																		v597 = ceq_r(v596, splat(0u32 as u32));
																		v598 = v597;
																		v599 = and_r(v589, v598);
																		v601 = lda_u32(add64(v594, splat64(0u64 as u64)), v599);
																		v602 = (((base_on(&v599, (v223 as u64)) as u64)) as *const u32).read_unaligned();
																		v604 = and_r(v597, ceq_r(v601, splat(v602 as u32)));
																		(v607, v608, v609, v610, v611) = (v589, splat(0u32 as u32), v604, v569, v570);
																		'l104: loop {
																			'b109: {
																				v612 = any(&v607);
																				if v612 {
																					v623 = (((v223 as u64)) as *const u32).read_unaligned();
																					v626 = and_r(clt_r(v608, splat(v623 as u32)), v609);
																					v627 = and_r(v607, v626);
																					v628 = any(&v627);
																					if v628 {
																						v631 = add64(v594, splat64(8u64 as u64));
																						v635 = lda_u16(add64(v631, cat_w(mul_r(splat(2u32 as u32), v608), R([vdupq_n_u32(0); 2]))), v627);
																						v637 = bsl_r(v627, v635, v610);
																						v639 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v645 = bsl_r(v627, and_r((lo::<2, 4>(shrv64(splat64(v639 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v608), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v611);
																						v647 = bsl_r(v627, ceq_r(v637, v645), v609);
																						if v628 {
																							v651 = bsl_r(v627, add_r(v608, splat(1u32 as u32)), v608);
																							(v607, v608, v609, v610, v611) = (v627, v651, v647, v637, v645);
																							continue 'l104;
																						} else {
																							(v614, v615, v616) = (v647, v637, v645);
																							break 'b109;
																						}
																					} else {
																						(v614, v615, v616) = (v609, v610, v611);
																						break 'b109;
																					}
																				} else {
																					(v614, v615, v616) = (v609, v610, v611);
																					break 'b109;
																				}
																			}
																			'b116: {
																				v618 = ceq_r(v614, R([vdupq_n_u32(0); 2]));
																				v619 = and_r(v589, v618);
																				v620 = bic_r(v589, v619);
																				v621 = any(&v620);
																				if v621 {
																					'b119: {
																						if v621 {
																							v672 = (((v223 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v672)) {
																								(v658, v659) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l122: loop {
																									v660 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																									v661 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v620, splat64(a0 as u64), v659);
																									v663 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v620, v660, 0u32, v658, v661);
																									if v621 {
																										v678 = v659.wrapping_add(1u32);
																										if v621 {
																											v681 = (((v223 as u64)) as *const u32).read_unaligned();
																											if ((v678 < v681)) {
																												(v658, v659) = (v663, v678);
																												continue 'l122;
																											} else {
																												v665 = v663;
																												break 'b119;
																											}
																										} else {
																											v665 = v663;
																											break 'b119;
																										}
																									} else {
																										v665 = v663;
																										break 'b119;
																									}
																								}
																							} else {
																								v665 = splat64(2611923443488327891u64 as u64);
																								break 'b119;
																							}
																						} else {
																							v665 = splat64(2611923443488327891u64 as u64);
																							break 'b119;
																						}
																					}
																					v666 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																					v667 = (words2(v567)[first(&v620)] as u32);
																					v668 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v620, v666, 0u32, v667, v665);
																					v670 = bsl_r(v620, (lo::<2, 4>(v668)), v568);
																					v656 = v670;
																					break 'b116;
																				} else {
																					v656 = v568;
																					break 'b116;
																				}
																			}
																			if v590 {
																				v688 = bsl_r(v589, add_r(v567, splat(1u32 as u32)), v567);
																				(v566, v567, v568, v569, v570) = (v589, v688, v656, v615, v616);
																				continue 'l94;
																			} else {
																				(v573, v574, v575) = (v656, v615, v616);
																				break 'b103;
																			}
																		}
																	} else {
																		(v573, v574, v575) = (v568, v569, v570);
																		break 'b103;
																	}
																} else {
																	(v573, v574, v575) = (v568, v569, v570);
																	break 'b103;
																}
															}
															v577 = ceq_r(v573, splat(4294967295u32 as u32));
															v578 = and_r(v324, v577);
															v579 = bic_r(v324, v577);
															v581 = bsl_r(v579, v573, bsl_r(v578, v82, v52));
															v583 = bsl_r(v324, add_r(v323, v581), v323);
															(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v583, v110, v111, v270, v391, v392, v403, v404, v528, v538, v539, v574, v575, v581);
															continue 'l1;
														}
													} else {
														(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v323, v110, v111, v270, v391, v392, v403, v404, v47, v48, v49, v50, v51, v52);
														continue 'l1;
													}
												}
											} else {
												(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v323, v110, v111, v270, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
												continue 'l1;
											}
										}
									} else {
										(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v249, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
										continue 'l1;
									}
								}
							} else {
								(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v249, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
								continue 'l1;
							}
						} else {
							(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v107, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
							continue 'l1;
						}
					} else {
						(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v107, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
						continue 'l1;
					}
				} else {
					(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
					continue 'l1;
				}
			} else {
				return v39;
			}
		} else {
			return v39;
		}
	}
}

/// `wv_put`, called.
pub(super) unsafe fn icb3dd2494a239100(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v63: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v63 = 0u32;
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, splat(v63 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words2(v34); stj_u32(v2, splat((((((v44 as i32)).wrapping_mul(a4)) as u32)) as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		{ let i = words2(v77); stj_u32(v2, splat(a6 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `sk_vput`, called.
pub(super) unsafe fn icb40a9030cd3c6f8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v13); stj_u8(v2, and_r(lo::<2, 4>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `text_len`, called.
pub(super) unsafe fn icb58f30e32b12706(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v8: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v28: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v8 = fla(cx.fp as u64 + 768, 4);
	{ let i = words2(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v4 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla(cx.fp as u64 + 1024, 4);
			v17 = ifdf8edc913ba02d7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, splat64(a0 as u64), v8, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `semi_flipped`, called.
pub(super) unsafe fn icb59f7e371d9e101(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<2>, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: i64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: i64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v11 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v16 = v11;
			break 'b3;
		} else {
			v16 = v12;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v20 = v12;
			break 'b6;
		} else {
			v20 = v11;
			break 'b6;
		}
	}
	'b9: {
		v21 = i56c6c5838fdb2dd0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v22 = ceq_r(v21, R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i56c6c5838fdb2dd0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v24, a0, v20, a4);
			v28 = bsl_r(v24, v27, v22);
			v31 = v28;
			break 'b9;
		} else {
			v31 = v22;
			break 'b9;
		}
	}
	'b14: {
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b15: {
				v37 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, v16, a4, a2);
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v37)[last(&v34)] as i64));
				v39 = (((a5 as u64)) as *const i64).read_unaligned();
				v40 = i8d47e5289ea0613b(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v34, a0, v20, a2, v39);
				v42 = ceq_r(cne_r(v40, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 2]));
				v43 = v42;
				v44 = and_r(v34, v43);
				v45 = any(&v44);
				if v45 {
					v50 = (((a5 as u64)) as *const i64).read_unaligned();
					v51 = i8d47e5289ea0613b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v44, a0, v16, a2, v50);
					v53 = bsl_r(v44, ceq_r(v51, a4), v42);
					v56 = v53;
					break 'b15;
				} else {
					v56 = v42;
					break 'b15;
				}
			}
			v57 = bsl_r(v34, v56, splat(if false { u32::MAX } else { 0 }));
			v48 = v57;
			break 'b14;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v48;
}

/// `wave_filter_scan_items`'s chunk of every lane.
pub(super) unsafe fn icb60ff04e21192f2(cx: Cx) {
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
	ib6d0c4f1a42cf57a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn icb647396daed0255(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i9ea3b8bc3a96a8d1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `merge_seal_inner`, called.
pub(super) unsafe fn icb65f274d12fec0a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: u64;
	let mut v175: u64;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	v9 = k;
	v47 = (l64(a3)[first(&v9)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v9, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 55808);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v9, v61);
		v63 = bic_r(v9, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words2(v59)[first(&v63)] as u32);
				v69 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 216);
					v128 = fla(cx.fp as u64 + 26880, 216);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v124, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v124, 216);
					v135 = fla(cx.fp as u64 + 33792, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20180, 216);
					v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v141 = fla(cx.fp as u64 + 35840, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v162 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(8u64 as u64)), v124);
					v167 = ceq_r(cne_r(v164, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
					v168 = and_r(v124, v167);
					v169 = any(&v168);
					if v169 {
						v171 = (l64(v159)[first(&v168)] as u64);
						i9b4356589150f304(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v168, v127, v171);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v175 = (l64(v159)[first(&v124)] as u64);
					ib812f7f2299335e5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v124, v127, v135, v175, 0u64);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v178 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v124);
					v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
					v184 = and_r(v124, v183);
					v185 = any(&v184);
					if v185 {
						v187 = add64(v92, splat64(372u64 as u64));
						v189 = lda_u64(add64(v159, splat64(320u64 as u64)), v184);
						sta_u32(v187, v184, (lo::<2, 4>(v189)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
				v195 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v124);
				v199 = cne_r(v197, splat(0u32 as u32));
				v200 = and_r(v124, v199);
				v201 = any(&v200);
				if v201 {
					v203 = add64(v92, splat64(360u64 as u64));
					v204 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
					sta_u32(v203, v200, orr_r(splat(2147483648u32 as u32), v206));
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
		i746a0561934967cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `item_digest`, called.
pub(super) unsafe fn icb72ea07adad3ea6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v27: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v29: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v30: R<4>;
	let mut v45: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v2);
			(v24, v25, v26) = (v2, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v33 = clt_r(v25, v18);
						v34 = and_r(v24, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ice3e2252cffdc5ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, a1, v25);
							v40 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, 0u64, 0u32, v26, v38);
							v41 = bsl_w(v34, v40, v26);
							if v35 {
								v45 = bsl_r(v34, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v34, v45, v41);
								continue 'l3;
							} else {
								v29 = v41;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v30 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v29, 24301u64);
				v22 = v30;
				break 'b4;
			}
		} else {
			v20 = i2f710ce2c4ce55d0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `ukl_atomic_add_at`, called.
#[inline]
pub(super) unsafe fn icb7e95ba78b789f0(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v6 = { let a = l64(add64(splat64(a0 as u64), a1)); let xs = words2(splat(a2 as u32)); let ys = [0; 8]; let b = bits(&v0); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	return v6;
}

/// `delta_instance`, called.
pub(super) unsafe fn icbc085ff8cb333e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `order_rank`'s chunk of every lane.
pub(super) unsafe fn icbdd885127035f55(cx: Cx) {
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
	i2e12d44d3565b683(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

