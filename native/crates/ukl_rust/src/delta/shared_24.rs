//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_settle_inner`, called.
pub(super) unsafe fn i34bd8ae415d5bde1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v97: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v110: R<2>;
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
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: u64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: u64;
	let mut v215: R<4>;
	let mut v218: u64;
	let mut v220: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v230: u32;
	let mut v231: u32;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v254: bool;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v297: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v274: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v287: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v374: R<2>;
	let mut v380: R<2>;
	let mut v386: R<2>;
	let mut v392: R<2>;
	let mut v394: R<4>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v400: R<2>;
	let mut v402: R<2>;
	v15 = k;
	v62 = (l64(a3)[first(&v15)] as u64);
	v64 = eq64(a3, splat64(v62 as u64));
	v65 = bic_r(v15, v64);
	v66 = any(&v65);
	if v66 {
		v68 = (cx.fp as u64 + 7936);
		v69 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v71 = (cx.fp as u64 + 45056);
		{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v69 as u64) as *mut u8, 176); }
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v68 as u64) as *mut u8, 176); }
		v74 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, a27);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v15, v76);
		v78 = bic_r(v15, v77);
		v79 = any(&v78);
		if v79 {
			'b7: {
				v83 = (words2(v74)[first(&v78)] as u32);
				v84 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v78, a5, a3, v83);
				v86 = lda_u32(add64(a3, splat64(12u64 as u64)), v78);
				v91 = bsl_w(v78, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v74, v86), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v78);
				v97 = bsl_w(v78, add64(splat64(a2 as u64), cat_w(mul_r(v74, v93), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v103 = mul64(cat_w(mul_r(v74, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v105 = bsl_w(v78, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v78, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v84), splat(8u32 as u32)), a28);
				v111 = lda_u32(a3, v78);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v78);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v78, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v78, v136);
			v138 = orr_r(v77, v137);
			v139 = bic_r(v78, v138);
			v140 = any(&v139);
			if v140 {
				v143 = lda_u32(add64(v91, splat64(0u64 as u64)), v139);
				v144 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v143);
				v146 = lda_u32(add64(v91, splat64(8u64 as u64)), v139);
				v147 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v146);
				v149 = lda_u32(add64(v91, splat64(12u64 as u64)), v139);
				v150 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v149);
				v152 = lda_u32(add64(v91, splat64(52u64 as u64)), v139);
				v153 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v152);
				v155 = lda_u32(add64(v91, splat64(4u64 as u64)), v139);
				v156 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v155);
				v158 = lda_u32(add64(v91, splat64(16u64 as u64)), v139);
				v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v139, v68, v158);
				v160 = add64(v156, splat64(324u64 as u64));
				v161 = lda_u32(v160, v139);
				v168 = lda_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v161, v110), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
				v170 = cne_r(v168, splat(1610612737u32 as u32));
				v171 = and_r(v139, v170);
				v172 = orr_r(v138, v171);
				v173 = bic_r(v139, v172);
				v174 = any(&v173);
				if v174 {
					'b14: {
						v177 = lda_u32(v97, v173);
						v179 = lda_u32(add64(v97, splat64(12u64 as u64)), v173);
						v180 = lda_u32(v160, v173);
						v187 = lda_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v110), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v173);
						v188 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v144, v187, v177);
						v189 = (words2(v177)[first(&v173)] as u32);
						v190 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v144, v153, v156, v110, v189);
						v191 = (words2(v179)[first(&v173)] as u32);
						v192 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v144, v153, v156, v110, v189, v191);
						v193 = fla(cx.fp as u64 + 22784, 48);
						v194 = add64(v91, splat64(56u64 as u64));
						v195 = lda_u32(v194, v173);
						v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v68, v195);
						v198 = lda_u32(add64(v91, splat64(60u64 as u64)), v173);
						v199 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v68, v198);
						v200 = fla(cx.fp as u64 + 24320, 48);
						v201 = (l64(v196)[first(&v173)] as u64);
						v203 = eq64(v196, splat64(v201 as u64));
						v204 = bic_r(v173, v203);
						v205 = (l64(v199)[first(&v173)] as u64);
						v207 = eq64(v199, splat64(v205 as u64));
						v208 = bic_r(v173, v207);
						v209 = orr_r(v204, v208);
						v210 = any(&v209);
						if v210 {
							v213 = (l64(v91)[first(&v173)] as u64);
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v213, v196, v199, 5u32, v191, 2u32);
							v215 = fla(cx.fp as u64 + 31232, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 31232), iota(0), 48), &v173, 48);
							break 'b14;
						} else {
							v218 = (l64(v91)[first(&v173)] as u64);
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v173, v218, v201, v205, 5u32, v191, 2u32);
							v220 = (cx.fp as u64 + 31232);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v220 as u64); 8], &v173, 48);
							break 'b14;
						}
					}
					'b19: {
						cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v173, 48);
						v225 = cne_r(v190, splat(4294967295u32 as u32));
						v226 = and_r(v173, v225);
						v227 = bic_r(v173, v225);
						v228 = any(&v226);
						if v228 {
							'b20: {
								v230 = (words2(v177)[first(&v226)] as u32);
								v231 = (words2(v179)[first(&v226)] as u32);
								v232 = i6c7e9085b7b87d9b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v226, splat64(v68 as u64), v144, v147, v150, v153, v193, v156, v159, v110, v188, v192, v230, v231);
								v236 = lda_u32(add64(v144, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v226);
								v237 = i10801e998354055b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v226, splat64(v68 as u64), v153, v159, v232, v236, v190);
								v238 = mul_r(splat(4u32 as u32), v232);
								v244 = lda_u32(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v226);
								v247 = add64(v237, sx64(v244));
								v249 = lt64s(v247, splat64((0i64 as i64) as u64));
								v250 = and_r(v226, v249);
								v251 = any(&v250);
								if v251 {
									v256 = lda_u32(v194, v250);
									v257 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v250, v68, v256);
									{ let a = l64(add64(v257, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v250); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
									v260 = add64(v107, splat64(360u64 as u64));
									sta_u32(v260, v250, splat(((2147483648u32 | 3u32)) as u32));
									v263 = orr_r(v172, v250);
									v266 = v263;
									break 'b20;
								} else {
									v266 = v172;
									break 'b20;
								}
							}
							v267 = bic_r(v226, v266);
							v268 = any(&v267);
							if v268 {
								v274 = add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v238, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
								sta_u32(v274, v267, (lo::<2, 4>(v237)));
								v277 = eq64(v237, splat64((0i64 as i64) as u64));
								v278 = eq64(v247, splat64((0i64 as i64) as u64));
								v279 = and_r(v277, splat(1));
								v282 = ceq_r(v279, and_r(v278, splat(1)));
								v283 = and_r(v267, v282);
								v284 = any(&v283);
								if v284 {
									v287 = lda_u32(v160, v283);
									sta_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v287, v110), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v283, splat(1879048190u32 as u32));
									break 'b19;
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
					v254 = any(&v227);
					if v254 {
						'b29: {
							v297 = lda_u32(v160, v227);
							v304 = lda_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v297, v110), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v227);
							v306 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v304.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v307 = v306;
							v308 = and_r(v227, v307);
							v309 = any(&v308);
							if v309 {
								v312 = (words2(v177)[first(&v308)] as u32);
								v313 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v308, v144, v153, v156, v110, v312);
								v315 = bsl_r(v308, cne_r(v313, splat(4294967295u32 as u32)), v306);
								v318 = v315;
								break 'b29;
							} else {
								v318 = v306;
								break 'b29;
							}
						}
						v319 = v318;
						v320 = and_r(v227, v319);
						v321 = any(&v320);
						if v321 {
							'b36: {
								v323 = (words2(v177)[first(&v320)] as u32);
								v324 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v320, v144, v153, v156, v110, v323);
								v325 = and_r(v192, splat(2147483647u32 as u32));
								v326 = (words2(v179)[first(&v320)] as u32);
								v327 = i6c7e9085b7b87d9b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v320, splat64(v68 as u64), v144, v147, v150, v153, v193, v156, v159, v110, v188, v325, v323, v326);
								v328 = cne_r(v327, splat(4294967295u32 as u32));
								v330 = add_r(mul_r(v179, splat(8u32 as u32)), v325);
								v332 = lda_u32(add64(v153, splat64(324u64 as u64)), v320);
								v338 = lda_u32(add64(v153, cat_w(add_r(add_r(v332, mul_r(splat(128u32 as u32), v330)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v320);
								v339 = cne_r(v338, splat(0u32 as u32));
								v340 = v339;
								v341 = and_r(v320, v340);
								v342 = fla(cx.fp as u64 + 22816, 48);
								v343 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
								v346 = and_r(v339, cne_r(v343, splat(0u32 as u32)));
								v347 = and_r(v320, v346);
								v348 = any(&v347);
								if v348 {
									'b37: {
										v351 = (words2(v177)[first(&v347)] as u32);
										v352 = (words2(v179)[first(&v347)] as u32);
										v353 = i6c7e9085b7b87d9b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v347, splat64(v68 as u64), v144, v147, v150, v153, v193, v156, v159, v110, v188, v192, v351, v352);
										v357 = lda_u32(add64(v144, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v347);
										v358 = i269670c4d7aab6be(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v347, splat64(v68 as u64), v153, v159, v353, v357, v324);
										v365 = lda_u32(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v353), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v347);
										v367 = cat_w(sub_r(splat(4294967295u32 as u32), v365), R([vdupq_n_u32(0); 2]));
										v368 = ceq_r(v358, splat(4294967295u32 as u32));
										v369 = v368;
										v370 = bic_r(v347, v369);
										v371 = any(&v370);
										if v371 {
											v380 = mul_r(splat(8u32 as u32), v324);
											v386 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v370);
											v392 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v370);
											v394 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v370, v68, v386, v358, sub_r(v392, splat(1u32 as u32)));
											v396 = bsl_r(v370, lt64s(v394, v367), v368);
											v399 = v396;
											break 'b37;
										} else {
											v399 = v368;
											break 'b37;
										}
									}
									v400 = bsl_r(v347, v399, splat(if false { u32::MAX } else { 0 }));
									v374 = v400;
									break 'b36;
								} else {
									v374 = splat(if false { u32::MAX } else { 0 });
									break 'b36;
								}
							}
							v376 = orr_r(v328, v374);
							v377 = and_r(v320, v376);
							v378 = any(&v377);
							if v378 {
								v402 = lda_u32(v160, v377);
								sta_u32(add64(v156, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v402, v110), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v377, splat(1879048191u32 as u32));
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5c5f079ae85a134e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, a0, a1, a2, v62, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe fn i34db420003ca9aa4(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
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

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i34f11e61ee891e47(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iafe6f2594a03c04f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = iee5cbac98c578766(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `src_item`, called.
pub(super) unsafe fn i3514431a7d192d82(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v13: i64;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v117: R<4>;
	let mut v121: R<4>;
	let mut v126: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v13 = 0i64;
		v14 = fla(cx.fp as u64 + 7680, 80);
		v16 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v17 = fla(cx.fp as u64 + 10240, 80);
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v16);
			v25 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v18, v16);
			v29 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v34, v35, v36, v37, v38, v39, v40) = (v2, a1, splat(0u32 as u32), splat(v10 as u32), splat64(v13 as u64), splat(v10 as u32), v8);
	'l4: loop {
		'b9: {
			v41 = fla(cx.fp as u64 + 7728, 80);
			v42 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v43 = fla(cx.fp as u64 + 7724, 80);
			v44 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v45 = sub_r(v42, v44);
			v46 = i664a999e4de13eee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v14);
			v47 = add_r(v45, v46);
			v48 = clt_r(v35, v47);
			v49 = v48;
			v50 = bic_r(v34, v49);
			v51 = add_r(v36, splat(1u32 as u32));
			v53 = lda_u32(add64(a0, splat64(204u64 as u64)), v50);
			v56 = orr_r(v48, ceq_r(v51, v53));
			v57 = and_r(v34, v56);
			v58 = any(&v57);
			if v58 {
				'b10: {
					sta_u8(a3, v57, and_r(cge_r(v35, v45), splat(1)));
					v62 = cne_r(lda_u8(a3, v57), R([vdupq_n_u32(0); 2]));
					v63 = v62;
					v64 = and_r(v57, v63);
					v65 = bic_r(v57, v63);
					v66 = any(&v64);
					if v66 {
						v76 = fla(cx.fp as u64 + 7696, 80);
						v77 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v78 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v80 = lda_u32(add64(v78, splat64(8u64 as u64)), v64);
						v81 = bsl_r(v64, v80, v37);
						v84 = i45efb9cffd04edce(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v64, v77, 0u32, sub_r(add_r(v81, v35), v45), splat(1u32 as u32), 0u64);
						v86 = bsl_w(v64, v84, v38);
						v88 = bsl_r(v64, (lo::<2, 4>(v86)), v39);
						(v91, v92, v93) = (v88, v81, v86);
						break 'b10;
					} else {
						(v91, v92, v93) = (v39, v37, v38);
						break 'b10;
					}
				}
				v94 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
				v96 = bsl_r(v65, add_r(v94, v35), v91);
				sta_u32(a2, v57, v96);
				v98 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v57, 80);
				v100 = orr_r(v40, v57);
				(v69, v70, v71, v72) = (v100, v92, v93, v96);
				break 'b9;
			} else {
				(v69, v70, v71, v72) = (v40, v37, v38, v39);
				break 'b9;
			}
		}
		'b15: {
			v73 = bic_r(v34, v69);
			v74 = any(&v73);
			if v74 {
				'b16: {
					v103 = bsl_r(v73, sub_r(v35, v47), v35);
					v104 = fla(cx.fp as u64 + 7732, 80);
					v105 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
					v106 = fla(cx.fp as u64 + 13568, 80);
					v107 = (l64(a0)[first(&v73)] as u64);
					v109 = eq64(a0, splat64(v107 as u64));
					v110 = bic_r(v73, v109);
					v111 = any(&v110);
					if v111 {
						iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v73, a0, v105);
						v117 = fla(cx.fp as u64 + 27648, 80);
						cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v73, 80);
						break 'b16;
					} else {
						ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v73, v107, v105);
						v121 = fla(cx.fp as u64 + 27648, 80);
						cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v73, 80);
						break 'b16;
					}
				}
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v73, 80);
				v114 = v103;
				break 'b15;
			} else {
				v114 = v35;
				break 'b15;
			}
		}
		if v74 {
			v126 = bsl_r(v73, v51, v36);
			if v74 {
				(v34, v35, v36, v37, v38, v39, v40) = (v73, v114, v126, v70, v71, v72, v69);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe fn i351bd0813316f9da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i351dca0ead6e6460(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `wv_same`, called.
pub(super) unsafe fn i3522bd7bebc797e2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v55: R<2>;
	let mut v69: u32;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v18 = 0u32;
		v22 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a10), splat(0u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v30 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v29, a11);
		v31 = i6e46420c7f0fca2e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v32 = ceq_r(v31, a9);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(v30, splat(8u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = add_r(a8, splat(8u32 as u32));
			v44 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v41), 1);
			v46 = bsl_r(v34, ceq_r(v40, v44), v32);
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v46);
			break 'b3;
		} else {
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v32);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v53 = any(&v49);
			if v53 {
				v57 = add_r(a8, splat(8u32 as u32));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v57), 1);
				v61 = bsl_r(v49, v60, v51);
				v64 = and_r(clt_r(v50, v61), v52);
				v65 = and_r(v49, v64);
				v66 = any(&v65);
				if v66 {
					v69 = (words2(v50)[first(&v65)] as u32);
					v70 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v69);
					v71 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a10, v30, v69);
					v73 = bsl_r(v65, eq64(v70, v71), v52);
					if v66 {
						v77 = bsl_r(v65, add_r(v50, splat(1u32 as u32)), v50);
						(v49, v50, v51, v52) = (v65, v77, v61, v73);
						continue 'l3;
					} else {
						v55 = v73;
						break 'b8;
					}
				} else {
					v55 = v52;
					break 'b8;
				}
			} else {
				v55 = v52;
				break 'b8;
			}
		}
		return v55;
	}
}

/// `plan_order_order_items_n`, called.
pub(super) unsafe fn i3532a264655c646c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v26: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u32;
	'b3: {
		v5 = k;
		v11 = (((a2.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v5, a0, v15);
			v18 = (((v16.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v26 = v18;
			break 'b3;
		} else {
			v21 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v5, a0, v21);
			v24 = (((v22.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `src_place_pass`, called.
pub(super) unsafe fn i3575b0f02b699e73(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = ia1422ddedf66080a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 2])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i35a321a570a69c4c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `delta_key_col`, called.
pub(super) unsafe fn i358e1b068912476f(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v13, v14);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v14, v13);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `src_place_pass`, called.
pub(super) unsafe fn i35a321a570a69c4c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = splat(a4 as u32);
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = splat(a4 as u32);
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i61b2d38121bef477(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `phase_parts`, called.
pub(super) unsafe fn i35a9e1272bfa8632(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v83: u32;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v88: u64;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: u32;
	v1 = k;
	v12 = (l64(a0)[first(&v1)] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = (l64(a1)[first(&v1)] as u64);
	v18 = eq64(a1, splat64(v16 as u64));
	v19 = bic_r(v1, v18);
	v20 = orr_r(v15, v19);
	v21 = (l64(a2)[first(&v1)] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v1, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a3)[first(&v1)] as u64);
	v28 = eq64(a3, splat64(v26 as u64));
	v29 = bic_r(v1, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		'b5: {
			v33 = fla(cx.fp as u64 + 12800, 24);
			v34 = fla(cx.fp as u64 + 13568, 24);
			v35 = any(&v19);
			if v35 {
				i894d67b08ff66216(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
				v40 = fla(cx.fp as u64 + 19968, 24);
				cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
				break 'b5;
			} else {
				i180c2997cfe418bb(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v16, a4);
				v44 = fla(cx.fp as u64 + 19968, 24);
				cpy(at((cx.fp as u64 + 13568), iota(0), 24), at((cx.fp as u64 + 19968), iota(0), 24), &v1, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 12800), iota(0), 24), at((cx.fp as u64 + 13568), iota(0), 24), &v1, 24);
		v48 = fla(cx.fp as u64 + 14336, 48);
		zro(at((cx.fp as u64 + 14336), iota(0), 48), &v1, 48);
		v50 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
		v51 = i9513d1d0490f5060(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v50);
		{ let i = words2(iota(0)); stj_u64(v1, v51, |j| (((cx.fp as u64 + 14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v53 = fla(cx.fp as u64 + 14344, 48);
		v54 = fla(cx.fp as u64 + 12804, 24);
		v55 = ld_u32(((cx.fp as u64 + 12804)) as *const u8, iota(0), 24);
		v56 = i53109246348f6758(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v55);
		v57 = ld_u32(((cx.fp as u64 + 12800)) as *const u8, iota(0), 24);
		v58 = i53109246348f6758(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v57);
		{ let i = words2(iota(0)); stj_u64(v1, sub64(v56, v58), |j| (((cx.fp as u64 + 14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v62 = fla(cx.fp as u64 + 14352, 48);
		v63 = fla(cx.fp as u64 + 12812, 24);
		v64 = ld_u32(((cx.fp as u64 + 12812)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v64, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v67 = fla(cx.fp as u64 + 14360, 48);
		v68 = fla(cx.fp as u64 + 12816, 24);
		v69 = ld_u32(((cx.fp as u64 + 12816)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v69, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 14368, 48);
		v73 = fla(cx.fp as u64 + 12808, 24);
		v74 = ld_u32(((cx.fp as u64 + 12808)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v74, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 14376, 48);
		v78 = fla(cx.fp as u64 + 12820, 24);
		v79 = ld_u32(((cx.fp as u64 + 12820)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u64(v1, cat_w(v79, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64 + 14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v83 = 0u32;
		'l6: loop {
			v85 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
			v86 = lo::<2, 4>(v85);
			v88 = ((v83 as u64)).wrapping_mul(8u64);
			v90 = ld_u64(((cx.fp as u64 + 14336).wrapping_add((v88 as u64))) as *const u8, iota(0), 48);
			v91 = add_r(v86, splat(40u32 as u32));
			v93 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v91, a4, v83, v90);
			v94 = any(&v1);
			if v94 {
				v96 = v83.wrapping_add(1u32);
				if v94 {
					if ((v96 < 6u32)) {
						v83 = v96;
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
	} else {
		ifd31c464b9848e51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, v26, a4);
		return ;
	}
}

/// `merge_places_items`'s chunk of every lane.
pub(super) unsafe fn i35d5d58aa22a8c32(cx: Cx) {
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
	ia32edf9f7c239914(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_clear_items_inner`, called.
pub(super) unsafe fn i35df0b57658dac70(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v172 = i45628324a5af6835(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
		ia651440f3e4a0cd3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `po_colset`, called.
pub(super) unsafe fn i360d1ed8f94bee9d(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u64) -> R<4> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: u32;
	let mut v37: u64;
	let mut v40: R<4>;
	let mut v41: u32;
	let mut v46: R<4>;
	let mut v49: R<2>;
	v1 = k;
	(((a2 as u64)) as *mut u32).write_unaligned(0u32);
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(v12, a0);
				v21 = and_r(v18, clt_r(v12, splat(16u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v12.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = cat_w(v12, R([vdupq_n_u32(0); 2]));
							v35 = (((a2 as u64)) as *const u32).read_unaligned();
							v37 = (4u32.wrapping_mul(v35) as u64);
							v40 = bsl_w(v30, orr_r(v13, shl64(v34, (v37 as u32) % 64)), v13);
							v41 = (((a2 as u64)) as *const u32).read_unaligned();
							(((a2 as u64)) as *mut u32).write_unaligned(v41.wrapping_add(1u32));
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v49 = bsl_r(v22, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v22, v49, v46);
						continue 'l1;
					} else {
						v16 = v46;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `merge_digests_items`'s chunk of every lane.
pub(super) unsafe fn i3613b0e6f55e1243(cx: Cx) {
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
	i63c6b7cc36622051(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_admitted`, called.
pub(super) unsafe fn i361a6bbf9309eb03(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v54: R<2>;
	let mut v61: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v105: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = i1c39a3355055effe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i5e8c2a4e1949c34f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla(cx.fp as u64 + 10240, 368);
			v46 = fla(cx.fp as u64 + 22016, 368);
			id4c4d36638eb6c39(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64 + 66560);
			cpy(at((cx.fp as u64 + 22016), iota(0), 368), [(v48 as u64); 8], &v35, 368);
			cpy(at((cx.fp as u64 + 10240), iota(0), 368), at((cx.fp as u64 + 22016), iota(0), 368), &v35, 368);
			v51 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59, v60) = (v35, v51, v34, splat(v18 as u32), splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v61 = any(&v56);
					if v61 {
						v69 = cne_r(v57, splat(4294967295u32 as u32));
						v70 = and_r(v56, v69);
						v71 = any(&v70);
						if v71 {
							'b17: {
								v74 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v70, a0, v20, v57, 2u32);
								v76 = ne64(v74, v38);
								v77 = and_r(v70, v76);
								v78 = bic_r(v70, v77);
								v79 = bic_r(v78, v58);
								v80 = any(&v79);
								if v80 {
									'b18: {
										v83 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, v20, v57, 3u32);
										v84 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, v20, v57, 4u32);
										v85 = eq64(v83, splat64(v41 as u64));
										v86 = eq64(v83, splat64(v44 as u64));
										v87 = v86;
										v88 = and_r(v79, v87);
										v89 = bic_r(v79, v87);
										v90 = any(&v88);
										if v90 {
											v99 = i0c060a7a8e5f9692(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v88, a0, a1, v84, a3);
											v101 = bsl_r(v88, and_r(v99, splat(1)), v59);
											v104 = v101;
											break 'b18;
										} else {
											v104 = v59;
											break 'b18;
										}
									}
									'b23: {
										v105 = any(&v89);
										if v105 {
											v107 = i07558483394ea4e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v89, a0, a1, a2, a3, true, v85, v84);
											v109 = bsl_r(v89, and_r(v107, splat(1)), v104);
											v112 = v109;
											break 'b23;
										} else {
											v112 = v104;
											break 'b23;
										}
									}
									v113 = cne_r(v112, R([vdupq_n_u32(0); 2]));
									v114 = i07558483394ea4e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, a1, a2, a3, false, v85, v84);
									v116 = orr_r(v114, and_r(v86, v113));
									v119 = and_r(ceq_r(v113, R([vdupq_n_u32(0); 2])), v116);
									v120 = and_r(v79, v119);
									v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v60);
									v122 = orr_r(v58, v120);
									(v93, v94, v95) = (v122, v112, v121);
									break 'b17;
								} else {
									(v93, v94, v95) = (v58, v59, v60);
									break 'b17;
								}
							}
							v96 = bic_r(v70, v93);
							v97 = any(&v96);
							if v97 {
								v124 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v96, v45);
								v125 = bsl_r(v96, v124, v57);
								(v56, v57, v58, v59, v60) = (v96, v125, v93, v94, v95);
								continue 'l6;
							} else {
								(v63, v64) = (v93, v95);
								break 'b12;
							}
						} else {
							(v63, v64) = (v58, v60);
							break 'b12;
						}
					} else {
						(v63, v64) = (v58, v60);
						break 'b12;
					}
				}
				v65 = bic_r(v35, v63);
				v66 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v64);
				v54 = v66;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `merge_pscan_items_n`, called.
pub(super) unsafe fn i36435a0a9eff9419(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
	v36 = (((v16 as u64)) as *const u32).read_unaligned();
	v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v36);
	v38 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v40 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
	v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v2);
	v44 = cne_r(v42, splat(0u32 as u32));
	v45 = bic_r(v2, v44);
	return bsl_r(v45, splat(1u32 as u32), splat(0u32 as u32));
}

/// `wv_run_bucket`, called.
pub(super) unsafe fn i364eb575c1b91acb(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v42: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v53: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v118: bool;
	let mut v105: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v120: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	'b3: {
		v2 = k;
		v8 = 0u32;
		v25 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v25.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v31 == 0u32)) {
			v42 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v35 = i265f997f70e6a56f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v29, a1);
			v37 = 328u32.wrapping_add(4u32.wrapping_mul(v31));
			v40 = (((v27.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
			(v44, v45, v46, v47, v48, v49, v50) = (v2, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v8 as u32), splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
			'l4: loop {
				'b9: {
					v51 = any(&v44);
					if v51 {
						v60 = clt_r(v45, splat(v40 as u32));
						v63 = and_r(v60, ceq_r(v46, splat(4294967295u32 as u32)));
						v64 = and_r(v44, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = bsl_r(v64, splat(v37 as u32), v47);
								v69 = add_r(v68, splat(4u32 as u32));
								v70 = mul_r(splat(5u32 as u32), v45);
								v73 = add_r(v69, mul_r(splat(4u32 as u32), add_r(v70, splat(0u32 as u32))));
								v76 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v64, v73), 1);
								v77 = bsl_r(v64, v76, v48);
								v78 = ceq_r(v77, a2);
								v79 = v78;
								v80 = and_r(v64, v79);
								v81 = any(&v80);
								if v81 {
									v84 = bsl_r(v80, splat(v37 as u32), v49);
									v85 = add_r(v84, splat(4u32 as u32));
									v88 = add_r(v85, mul_r(splat(4u32 as u32), add_r(v70, splat(1u32 as u32))));
									v91 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v80, v88), 1);
									v92 = bsl_r(v80, v91, v50);
									v94 = bsl_r(v80, ceq_r(v92, v35), v78);
									(v97, v98, v99) = (v94, v84, v92);
									break 'b14;
								} else {
									(v97, v98, v99) = (v78, v49, v50);
									break 'b14;
								}
							}
							v100 = v97;
							v101 = and_r(v64, v100);
							v102 = bsl_r(v101, v45, v46);
							if v65 {
								v105 = bsl_r(v64, add_r(v45, splat(1u32 as u32)), v45);
								(v44, v45, v46, v47, v48, v49, v50) = (v64, v105, v102, v68, v77, v98, v99);
								continue 'l4;
							} else {
								v53 = v102;
								break 'b9;
							}
						} else {
							v53 = v46;
							break 'b9;
						}
					} else {
						v53 = v46;
						break 'b9;
					}
				}
				v55 = ceq_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v2, v55);
				v57 = bic_r(v2, v56);
				v58 = any(&v57);
				if v58 {
					v110 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v35.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v113, v114, v115, v116, v117) = (v57, splat(0u32 as u32), splat(v8 as u32), v110, splat(v8 as u32));
					'l15: loop {
						'b22: {
							v118 = any(&v113);
							if v118 {
								v150 = add_r(a1, splat(8u32 as u32));
								v153 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v113, v150), 1);
								v154 = bsl_r(v113, v153, v115);
								v156 = clt_r(v114, v154);
								v157 = and_r(v113, v156);
								v158 = any(&v157);
								if v158 {
									'b25: {
										v164 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v35.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v114.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v165 = and_r(v157, v164);
										v166 = any(&v165);
										if v166 {
											v173 = bsl_r(v165, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v114)))), v117);
											v174 = i781d347bb7a82a36(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v165, a0, v173);
											v175 = v174;
											v179 = bsl_r(v165, mul_r(eor_r(v116, (lo::<2, 4>(v175))), splat(2246822519u32 as u32)), v116);
											v184 = bsl_r(v165, mul_r(eor_r(v179, (lo::<2, 4>(shr64(v175, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v116);
											(v187, v188) = (v184, v173);
											break 'b25;
										} else {
											(v187, v188) = (v116, v117);
											break 'b25;
										}
									}
									v189 = bic_r(v157, v56);
									v190 = any(&v189);
									if v190 {
										v193 = bsl_r(v189, add_r(v114, splat(1u32 as u32)), v114);
										(v113, v114, v115, v116, v117) = (v189, v193, v154, v187, v188);
										continue 'l15;
									} else {
										v120 = v187;
										break 'b22;
									}
								} else {
									v120 = v116;
									break 'b22;
								}
							} else {
								v120 = v116;
								break 'b22;
							}
						}
						v122 = eor_r(v120, R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v123 = v37.wrapping_add(4u32);
						v124 = mul_r(splat(5u32 as u32), v53);
						v127 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(4u32 as u32))));
						v130 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v57, v127), 1);
						(((a3 as u64)) as *mut u32).write_unaligned((words2(v130)[last(&v57)] as u32));
						v134 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(3u32 as u32))));
						v137 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v57, v134), 1);
						v140 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(2u32 as u32))));
						v143 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v57, v140), 1);
						v148 = bsl_r(v57, add_r(v137, mul_r(splat(4u32 as u32), and_r(v122, sub_r(v143, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v42 = v148;
						break 'b3;
					}
				} else {
					v42 = splat(4294967295u32 as u32);
					break 'b3;
				}
			}
		}
	}
	return v42;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i3658f0f99fd9b3e0(cx: Cx) {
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
	i92d3816b59462608(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i366eb3fbade68523(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v67: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: bool;
	let mut v126: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v143: bool;
	let mut v146: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v147: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v179: R<2>;
	let mut v161: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v23 = (l64(a0)[first(&v4)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cat_w(a3, R([vdupq_n_u32(0); 2]));
				v31 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
				v33 = add64(shrv64(v29, and_r(lo::<2, 4>(v31), splat(63))), splat64(1u64 as u64));
				v34 = { let w0 = l64(v33); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v36 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v34)));
				v42 = sub64(v29, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v36, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v31), splat(63))));
				v43 = add_r(a2, v36);
				v44 = (18446744073709551614u64 as u32);
				v45 = add_r(v43, splat(v44 as u32));
				v46 = and_r(v45, splat(63u32 as u32));
				v49 = lo::<2, 4>(shrv64(v42, and_r(lo::<2, 4>(cat_w(v46, R([vdupq_n_u32(0); 2]))), splat(63))));
				v51 = add_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v49);
				v53 = clt_r(v46, splat(32u32 as u32));
				v54 = bic_r(v4, v53);
				v57 = bsl_r(v54, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v45, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v59 = add_r(v57, splat(((18446744073709551615u64 as u32)) as u32));
				v61 = and_r((lo::<2, 4>(v42)), v59);
				v67 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v72 = cne_r(and_r(ne64(and_r(v67, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v73 = and_r(v4, v72);
				v74 = bic_r(v4, v72);
				v75 = any(&v73);
				if v75 {
					v84 = ie36c7355d874ba1f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, add_r(a1, and_r((lo::<2, 4>(v67)), splat(v44 as u32))), v61);
					v85 = bsl_w(v73, v84, splat64(0u64 as u64));
					v88 = v85;
					break 'b6;
				} else {
					v88 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v89 = any(&v74);
			if v89 {
				'b13: {
					v93 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v74);
					v94 = i6d111386b919ba5f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v74, a0, a1, a2, a3);
					v95 = bsl_r(v74, v94, splat(0u32 as u32));
					v99 = cne_r(and_r(ceq_r(v93, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v100 = and_r(v74, v99);
					v101 = bic_r(v74, v99);
					v102 = any(&v100);
					if v102 {
						'b16: {
							v107 = lda_u32(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 2]))), v100);
							v108 = bsl_r(v100, v107, splat(0u32 as u32));
							v110 = bsl_w(v100, cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
							v114 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
							v115 = bsl_r(v100, v114, splat(0u32 as u32));
							v119 = cne_r(and_r(ceq_r(v115, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v120 = and_r(v100, v119);
							v121 = bic_r(v100, v119);
							v122 = bsl_w(v120, v110, splat64(0u64 as u64));
							v123 = any(&v121);
							if v123 {
								'b19: {
									v137 = cne_r(and_r(ceq_r(v115, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v138 = and_r(v121, v137);
									v139 = bic_r(v121, v137);
									v142 = bsl_w(v138, sx64(v108), splat64(0u64 as u64));
									v143 = any(&v139);
									if v143 {
										'b21: {
											v153 = bsl_r(v139, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v115.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v156 = lda_u32(add64(a0, cat_w(v153, R([vdupq_n_u32(0); 2]))), v139);
											v157 = bsl_r(v139, v156, splat(0u32 as u32));
											if v143 {
												(v163, v164, v165, v166, v167, v168, v169, v170) = (v139, splat(0u32 as u32), v157, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v174 = cne_r(and_r(clt_r(v164, v165), splat(1)), splat((0i64 as i32) as u32));
														v175 = and_r(v163, v174);
														v176 = bic_r(v163, v174);
														v177 = any(&v175);
														if v177 {
															v185 = add_r(v164, R(core::array::from_fn(|r| vshlq_u32(sub_r(v165, v164).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = bsl_r(v175, R(core::array::from_fn(|r| vshlq_u32(v185.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v166);
															v192 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, v187), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
															v194 = and_r(cle_r(v192, a3), splat(1));
															v195 = add_r(v185, splat(1u32 as u32));
															v197 = cne_r(v194, splat((0i64 as i32) as u32));
															v198 = and_r(v175, v197);
															v199 = bic_r(v175, v197);
															v201 = bsl_r(v199, v164, bsl_r(v198, v195, v167));
															v203 = bsl_r(v199, v185, bsl_r(v198, v165, v168));
															v204 = bsl_r(v175, v201, v164);
															v205 = bsl_r(v175, v203, v165);
															(v208, v209, v210, v211, v212) = (v204, v205, v187, v201, v203);
															break 'b26;
														} else {
															(v208, v209, v210, v211, v212) = (v164, v165, v166, v167, v168);
															break 'b26;
														}
													}
													v213 = bsl_r(v176, v208, v169);
													v214 = orr_r(v170, v176);
													v215 = bic_r(v163, v214);
													v216 = any(&v215);
													if v216 {
														(v163, v164, v165, v166, v167, v168, v169, v170) = (v215, v208, v209, v210, v211, v212, v213, v214);
														continue 'l20;
													} else {
														v179 = v213;
														break 'b21;
													}
												}
											} else {
												v179 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v143 {
											v225 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v139);
											v229 = bsl_w(v139, orr_r(shl64(cat_w(v225, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v110), v142);
											v160 = v229;
											break 'b19;
										} else {
											v160 = v142;
											break 'b19;
										}
									} else {
										v160 = v142;
										break 'b19;
									}
								}
								v161 = bsl_w(v121, v160, v122);
								v146 = v161;
								break 'b16;
							} else {
								v146 = v122;
								break 'b16;
							}
						}
						v147 = bsl_w(v100, v146, splat64(0u64 as u64));
						v126 = v147;
						break 'b13;
					} else {
						v126 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v129 = lda_u64(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 2]))), v101);
				v131 = bsl_w(v74, bsl_w(v101, v129, v126), v88);
				v79 = v131;
				break 'b5;
			} else {
				v79 = v88;
				break 'b5;
			}
		} else {
			v77 = i9ea3b8bc3a96a8d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v23, a1, a2, a3);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `probe_next`, called.
pub(super) unsafe fn i36b7d9b8d73a329a(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v71: u64;
	let mut v77: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v156: u64;
	let mut v157: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v185: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v191: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v210: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v222: u32;
	let mut v368: u32;
	let mut v125: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v250: u32;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v227: R<2>;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: u64;
	let mut v260: u32;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v248: R<2>;
	let mut v137: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v352: u32;
	let mut v353: u32;
	let mut v271: u32;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: u64;
	let mut v304: R<2>;
	let mut v310: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v313: R<2>;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v326: u64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v337: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: u64;
	let mut v349: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v29 = 0u32;
	(v31, v32, v33, v34, v35, v36) = (v2, v4, splat(v29 as u32), splat(v29 as u32), splat(v29 as u32), splat(v29 as u32));
	'l1: loop {
		(v38, v39, v40) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v41 = any(&v38);
				if v41 {
					'b8: {
						v47 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v48 = (v47 == 3u32);
						if v48 {
							v52 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v54 = bsl_r(v38, splat(if ((v52 != 0u32)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
							v57 = v54;
							break 'b8;
						} else {
							v57 = splat(if v48 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v58 = v57;
					v59 = and_r(v38, v58);
					v60 = any(&v59);
					if v60 {
						'b23: {
							v62 = a0.wrapping_add(328u64);
							v63 = (((v62 as u64)) as *const u32).read_unaligned();
							v64 = v63.wrapping_sub(1u32);
							v65 = a0.wrapping_add(184u64);
							v67 = (((v65.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v68 = v67.wrapping_add(v64);
							v69 = (((v65 as u64)) as *const u64).read_unaligned();
							v71 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v77 = (((v69.wrapping_add(((v71.wrapping_add(((4u32.wrapping_mul(v64) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v62 as u64)) as *mut u32).write_unaligned(v77);
							v80 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v81 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v59, splat64(a0 as u64), splat64(v65 as u64), splat(v68 as u32), splat(v80 as u32));
							v82 = cne_r(v81, splat((0i64 as i32) as u32));
							v83 = v82;
							v84 = bic_r(v59, v83);
							v85 = any(&v84);
							if v85 {
								v88 = iaf6ba7895734d37e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v84, splat64(a0 as u64), splat64(v65 as u64), splat(v68 as u32));
								v89 = bsl_r(v84, v88, v82);
								v92 = v89;
								break 'b23;
							} else {
								v92 = v82;
								break 'b23;
							}
						}
						'b35: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = bic_r(v59, v94);
							v96 = bic_r(v95, v39);
							v97 = any(&v96);
							if v97 {
								'b43: {
									v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v103 = i151c2b763a8f7e48(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v96, splat64(a0 as u64), splat(v100 as u32), splat(v102 as u32), splat64(v65 as u64), splat(v68 as u32));
									v104 = v103;
									v105 = and_r(v96, v104);
									v106 = any(&v105);
									if v106 {
										'b49: {
											v114 = (((v65.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v114 != 0u64)) {
												{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v114.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b49;
											} else {
												break 'b49;
											}
										}
										v128 = bsl_r(v105, splat(v68 as u32), v40);
										v129 = orr_r(v39, v105);
										(v118, v119) = (v129, v128);
										break 'b43;
									} else {
										(v118, v119) = (v39, v40);
										break 'b43;
									}
								}
								v120 = bic_r(v96, v94);
								v121 = bic_r(v120, v118);
								v122 = any(&v121);
								if v122 {
									v132 = (((v65.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v132 != 0u64)) {
										{ let b = bits(&v121); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v132.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v109, v110) = (v118, v119);
										break 'b35;
									} else {
										(v109, v110) = (v118, v119);
										break 'b35;
									}
								} else {
									(v109, v110) = (v118, v119);
									break 'b35;
								}
							} else {
								(v109, v110) = (v39, v40);
								break 'b35;
							}
						}
						v111 = bic_r(v59, v109);
						(v38, v39, v40) = (v111, v109, v110);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v43 = bic_r(v31, v39);
				v44 = any(&v43);
				if v44 {
					'b20: {
						if v44 {
							v168 = a0.wrapping_add(328u64);
							v169 = (((v168 as u64)) as *const u32).read_unaligned();
							v170 = a0.wrapping_add(332u64);
							v171 = (((v170 as u64)) as *const u32).read_unaligned();
							if ((v169 < v171)) {
								(v150, v151, v152, v153, v154, v155) = (v43, v34, v35, v36, v39, v40);
								'l24: loop {
									'b36: {
										v156 = a0.wrapping_add(320u64);
										v157 = (((base_on(&v150, (v156 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v157 == 1u32)) {
											v178 = (((base_on(&v150, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v180 = (((base_on(&v150, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v181 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
											v182 = i040184fdfe0521db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v150, splat64(v178 as u64), 0u32, splat(v180 as u32), splat(v181 as u32));
											v183 = bsl_r(v150, v182, v151);
											(v188, v189, v190) = (v183, v152, v153);
											break 'b36;
										} else {
											'b46: {
												v185 = (((base_on(&v150, (v156 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v185 == 4u32)) {
													v210 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
													v212 = (((base_on(&v150, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
													v214 = (((base_on(&v150, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v219 = (((base_on(&v150, (v212.wrapping_add(((v214.wrapping_add(4u32.wrapping_mul(v210)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v220 = bsl_r(v150, splat(v219 as u32), v152);
													(v225, v226) = (v220, v153);
													break 'b46;
												} else {
													'b55: {
														v222 = (((base_on(&v150, (v156 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v222 == 5u32)) {
															v229 = a0.wrapping_add(184u64);
															v231 = (((base_on(&v150, (v229.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
															v233 = (((base_on(&v150, (v229.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
															v235 = (((base_on(&v150, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
															v237 = v233.wrapping_add(((v235 as u64)));
															v238 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
															v239 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v150, splat64(v237 as u64), splat(v238 as u32));
															v242 = bsl_r(v150, add_r(splat(v231 as u32), (lo::<2, 4>(v239))), v153);
															v247 = v242;
															break 'b55;
														} else {
															v244 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
															v245 = bsl_r(v150, splat(v244 as u32), v153);
															v247 = v245;
															break 'b55;
														}
													}
													v248 = bsl_r(v150, v247, v152);
													(v225, v226) = (v248, v247);
													break 'b46;
												}
											}
											v227 = bsl_r(v150, v225, v151);
											(v188, v189, v190) = (v227, v225, v226);
											break 'b36;
										}
									}
									'b54: {
										v191 = (((base_on(&v150, (v168 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v150) { (((v168 as u64)) as *mut u32).write_unaligned(v191.wrapping_add(1u32)); }
										v194 = a0.wrapping_add(184u64);
										v196 = (((base_on(&v150, (v194.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v197 = clt_r(v188, splat(v196 as u32));
										v198 = v197;
										v199 = bic_r(v150, v198);
										v201 = (((base_on(&v199, (v194.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v204 = orr_r(v197, cge_r(v188, splat(v201 as u32)));
										v205 = and_r(v150, v204);
										v206 = bic_r(v150, v205);
										v207 = bic_r(v206, v154);
										v208 = any(&v207);
										if v208 {
											'b58: {
												v250 = (((v156 as u64)) as *const u32).read_unaligned();
												v251 = (v250 == 0u32);
												if v251 {
													v260 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v261 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v207, splat64(a0 as u64), splat64(v194 as u64), v188, splat(v260 as u32));
													v263 = bsl_r(v207, cne_r(v261, splat((0i64 as i32) as u32)), splat(if v251 { u32::MAX } else { 0 }));
													v266 = v263;
													break 'b58;
												} else {
													v266 = splat(if v251 { u32::MAX } else { 0 });
													break 'b58;
												}
											}
											'b65: {
												v267 = v266;
												v268 = and_r(v207, v267);
												v269 = any(&v268);
												if v269 {
													v271 = (((v170 as u64)) as *const u32).read_unaligned();
													(((v168 as u64)) as *mut u32).write_unaligned(v271);
													v273 = orr_r(v205, v268);
													v276 = v273;
													break 'b65;
												} else {
													v276 = v205;
													break 'b65;
												}
											}
											v277 = bic_r(v207, v276);
											v278 = bic_r(v277, v154);
											v279 = any(&v278);
											if v279 {
												'b70: {
													v282 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v283 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v278, splat64(a0 as u64), splat64(v194 as u64), v188, splat(v282 as u32));
													v284 = cne_r(v283, splat((0i64 as i32) as u32));
													v285 = v284;
													v286 = bic_r(v278, v285);
													v287 = any(&v286);
													if v287 {
														v290 = iaf6ba7895734d37e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v286, splat64(a0 as u64), splat64(v194 as u64), v188);
														v291 = bsl_r(v286, v290, v284);
														v294 = v291;
														break 'b70;
													} else {
														v294 = v284;
														break 'b70;
													}
												}
												'b75: {
													v295 = v294;
													v296 = and_r(v278, v295);
													v297 = any(&v296);
													if v297 {
														'b76: {
															v300 = (((v194.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v300 != 0u64)) {
																{ let b = bits(&v296); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v300.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v313 = orr_r(v276, v296);
														v304 = v313;
														break 'b75;
													} else {
														v304 = v276;
														break 'b75;
													}
												}
												v305 = bic_r(v278, v304);
												v306 = bic_r(v305, v154);
												v307 = any(&v306);
												if v307 {
													'b83: {
														v316 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v318 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v319 = i151c2b763a8f7e48(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v306, splat64(a0 as u64), splat(v316 as u32), splat(v318 as u32), splat64(v194 as u64), v188);
														v320 = v319;
														v321 = and_r(v306, v320);
														v322 = any(&v321);
														if v322 {
															'b84: {
																v326 = (((v194.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v326 != 0u64)) {
																	{ let b = bits(&v321); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v326.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b84;
																} else {
																	break 'b84;
																}
															}
															v340 = bsl_r(v321, v188, v155);
															v341 = orr_r(v154, v321);
															(v330, v331) = (v341, v340);
															break 'b83;
														} else {
															(v330, v331) = (v154, v155);
															break 'b83;
														}
													}
													v332 = bic_r(v306, v304);
													v333 = bic_r(v332, v330);
													v334 = any(&v333);
													if v334 {
														v344 = (((v194.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v344 != 0u64)) {
															{ let b = bits(&v333); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v344.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v254, v255) = (v330, v331);
															break 'b54;
														} else {
															(v254, v255) = (v330, v331);
															break 'b54;
														}
													} else {
														(v254, v255) = (v330, v331);
														break 'b54;
													}
												} else {
													(v254, v255) = (v154, v155);
													break 'b54;
												}
											} else {
												(v254, v255) = (v154, v155);
												break 'b54;
											}
										} else {
											(v254, v255) = (v154, v155);
											break 'b54;
										}
									}
									v256 = bic_r(v150, v254);
									v257 = any(&v256);
									if v257 {
										v352 = (((v168 as u64)) as *const u32).read_unaligned();
										v353 = (((v170 as u64)) as *const u32).read_unaligned();
										if ((v352 < v353)) {
											(v150, v151, v152, v153, v154, v155) = (v256, v188, v189, v190, v254, v255);
											continue 'l24;
										} else {
											(v160, v161, v162, v163, v164) = (v254, v255, v188, v189, v190);
											break 'b20;
										}
									} else {
										(v160, v161, v162, v163, v164) = (v254, v255, v188, v189, v190);
										break 'b20;
									}
								}
							} else {
								(v160, v161, v162, v163, v164) = (v39, v40, v34, v35, v36);
								break 'b20;
							}
						} else {
							(v160, v161, v162, v163, v164) = (v39, v40, v34, v35, v36);
							break 'b20;
						}
					}
					v165 = bic_r(v43, v160);
					v166 = any(&v165);
					if v166 {
						v359 = a0.wrapping_add(316u64);
						v360 = (((v359 as u64)) as *const u32).read_unaligned();
						if ((v360 == 4294967295u32)) {
							v364 = bsl_r(v165, splat(4294967295u32 as u32), v161);
							v365 = orr_r(v160, v165);
							(v142, v143, v144, v145, v146) = (v365, v364, v162, v163, v164);
							break 'b15;
						} else {
							if v166 {
								v368 = (((v359 as u64)) as *const u32).read_unaligned();
								ice15560f2cd8c395(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v165, splat64(a0 as u64), splat(v368 as u32));
								(v142, v143, v144, v145, v146) = (v160, v161, v162, v163, v164);
								break 'b15;
							} else {
								(v142, v143, v144, v145, v146) = (v160, v161, v162, v163, v164);
								break 'b15;
							}
						}
					} else {
						(v142, v143, v144, v145, v146) = (v160, v161, v162, v163, v164);
						break 'b15;
					}
				} else {
					(v142, v143, v144, v145, v146) = (v39, v40, v34, v35, v36);
					break 'b15;
				}
			}
			v147 = bic_r(v31, v142);
			v148 = any(&v147);
			if v148 {
				(v31, v32, v33, v34, v35, v36) = (v147, v142, v143, v144, v145, v146);
				continue 'l1;
			} else {
				return v143;
			}
		}
	}
}

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe fn i36bac059c149832c(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: R<4>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u32;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a3)[first(&v4)] as u64);
		v22 = eq64(a3, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v29 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v28 as u32));
				v30 = (((a2 as u64)) as *const u32).read_unaligned();
				v32 = lda_u32(add64(v29, splat64(352u64 as u64)), v4);
				v33 = cne_r(v32, splat(0u32 as u32));
				v34 = v33;
				v35 = and_r(v4, v34);
				v37 = lda_u32(add64(v29, splat64(356u64 as u64)), v35);
				v39 = and_r(v33, ceq_r(v37, splat(0u32 as u32)));
				v40 = (v30 == 3u32);
				if v40 {
					v49 = splat(if v40 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v47 = (v30 == 4u32);
					if v47 {
						v57 = lda_u32(add64(v29, splat64(364u64 as u64)), v4);
						v58 = cne_r(v57, splat(0u32 as u32));
						v49 = v58;
						break 'b6;
					} else {
						v49 = splat(if v47 { u32::MAX } else { 0 });
						break 'b6;
					}
				}
			}
			'b11: {
				v51 = and_r(v39, v49);
				v52 = and_r(v4, v51);
				v53 = bic_r(v4, v51);
				v54 = any(&v52);
				if v54 {
					v62 = lda_u32(add64(v29, splat64(320u64 as u64)), v52);
					v65 = v62;
					break 'b11;
				} else {
					v65 = splat(v12 as u32);
					break 'b11;
				}
			}
			v66 = bsl_r(v53, splat(0u32 as u32), v65);
			v44 = v66;
			break 'b5;
		} else {
			v42 = ia9917a057190341f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2, v20, a4, a5);
			v44 = splat(v42 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `ow_hash`, called.
pub(super) unsafe fn i36cb8821266c18eb(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	v0 = k;
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(v11, v12, v13) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a3);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v20, v12), 4);
					v28 = i3dc4bf249ec847a8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, a0, a1, v27);
					v30 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, v9, 0u32, v13, v28);
					v31 = bsl_w(v20, v30, v13);
					if v21 {
						v35 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v35, v31);
						continue 'l1;
					} else {
						v16 = v31;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

