//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ic_get`, called.
pub(super) unsafe fn i2977b21cf6cbd168(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v17: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v123: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<4>;
	let mut v379: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v427: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<4>;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v471: R<4>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = i87466513517b937f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v55, a0);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<2, 4>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<2, 4>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 2]))), v55);
						v85 = lda_u64(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
						v87 = shrv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 2]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R(core::array::from_fn(|r| vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1))));
											v175 = i7b4c6bdecf523e3b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v174);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = i87466513517b937f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v125, a0);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 2]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<2, 4>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<2, 4>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 2]))), v125);
								v152 = lda_u64(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v154 = shrv64(v148, and_r(lo::<2, 4>(cat_w(v144, R([vdupq_n_u32(0); 2]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 2]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = i87466513517b937f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v193, a0);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 2]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 2]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<2, 4>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<2, 4>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 2]))), v193);
										v226 = lda_u64(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
										v228 = shrv64(v222, and_r(lo::<2, 4>(cat_w(v218, R([vdupq_n_u32(0); 2]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<2, 4>(v243)), R([vdupq_n_u32(0); 2])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v251 = shl64(mul64(v247, sar64(v243, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v255 = add64(v42, add64(v251, shr64(v246, (16u64 as u32) % 64)));
								v257 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v258 = add64(v255, v257);
								v261 = bsl_w(v187, add64(v258, v238), v116);
								v262 = orr_r(v115, v187);
								(v197, v198) = (v262, v261);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v265 = ceq_r(v36, splat(4u32 as u32));
								v266 = and_r(v199, v265);
								v267 = any(&v266);
								if v267 {
									v270 = i7949e59203c9f5d6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 2]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 2]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 2]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<2, 4>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<2, 4>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 2]))), v266);
									v307 = lda_u64(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v309 = shrv64(v303, and_r(lo::<2, 4>(cat_w(v299, R([vdupq_n_u32(0); 2]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 2]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 2]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<2, 4>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 2]))), v266);
									v340 = lda_u64(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v342 = shrv64(v336, and_r(lo::<2, 4>(cat_w(v332, R([vdupq_n_u32(0); 2]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 2]))), splat(63)))), v328);
									v350 = lo::<2, 4>(and_r(v348, splat64(127u64 as u64)));
									v351 = i87466513517b937f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 2]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<2, 4>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<2, 4>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 2]))), v266);
									v379 = lda_u64(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v381 = shrv64(v375, and_r(lo::<2, 4>(cat_w(v371, R([vdupq_n_u32(0); 2]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 2]))), splat(63)))), v367);
									v389 = add64(v42, v315);
									v392 = bsl_w(v266, add64(v389, v387), v198);
									v393 = orr_r(v197, v266);
									(v396, v397) = (v393, v392);
									break 'b32;
								} else {
									(v396, v397) = (v197, v198);
									break 'b32;
								}
							}
							v398 = bic_r(v199, v396);
							v399 = any(&v398);
							if v399 {
								v401 = i87466513517b937f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 2]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<2, 4>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<2, 4>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 2]))), v398);
								v427 = lda_u64(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v429 = shrv64(v423, and_r(lo::<2, 4>(cat_w(v419, R([vdupq_n_u32(0); 2]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
								v436 = i7949e59203c9f5d6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<2, 4>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<2, 4>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 2]))), v398);
								v460 = lda_u64(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v462 = shrv64(v456, and_r(lo::<2, 4>(cat_w(v452, R([vdupq_n_u32(0); 2]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 2]))), splat(63)))), v448)), v397);
								v51 = v471;
								break 'b5;
							} else {
								v51 = v397;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `chg_build`, called.
pub(super) unsafe fn i2988aab4408482f4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v39: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: u32;
	let mut v60: bool;
	let mut v66: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v132: u32;
	let mut v137: u32;
	let mut v141: u32;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u32;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: bool;
	let mut v127: bool;
	let mut v180: u32;
	let mut v186: u32;
	let mut v187: bool;
	let mut v190: bool;
	let mut v305: u32;
	let mut v161: u32;
	let mut v166: u32;
	let mut v163: u32;
	let mut v164: bool;
	let mut v167: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: bool;
	let mut v223: u32;
	let mut v231: u32;
	let mut v234: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v251: u32;
	let mut v253: u32;
	let mut v254: u32;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: u32;
	let mut v266: u32;
	let mut v267: u32;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v282: u32;
	let mut v283: u32;
	let mut v289: u32;
	let mut v292: u32;
	let mut v293: u32;
	let mut v294: u32;
	let mut v296: u32;
	let mut v297: u32;
	let mut v208: u32;
	let mut v214: u32;
	let mut v215: bool;
	let mut v218: bool;
	'b4: {
		v0 = k;
		v20 = (cx.fp as u64).wrapping_add(1024);
		(((v20 as u64)) as *mut u64).write_unaligned(a0);
		v22 = (cx.fp as u64).wrapping_add(1032);
		(((v22 as u64)) as *mut u32).write_unaligned(a3);
		v24 = (cx.fp as u64).wrapping_add(1036);
		(((v24 as u64)) as *mut u32).write_unaligned(a1);
		v26 = (cx.fp as u64).wrapping_add(1044);
		(((v26 as u64)) as *mut u32).write_unaligned(a2);
		v28 = (cx.fp as u64).wrapping_add(1040);
		(((v28 as u64)) as *mut u32).write_unaligned(16u32);
		v30 = 2u32.wrapping_mul(a1);
		if ((16u32 < v30)) {
			v33 = 16u32;
			'l3: loop {
				v34 = v33.wrapping_mul(2u32);
				(((v28 as u64)) as *mut u32).write_unaligned(v34);
				v36 = any(&v0);
				if v36 {
					if ((v34 < v30)) {
						v33 = v34;
						continue 'l3;
					} else {
						v38 = v34;
						break 'b4;
					}
				} else {
					v38 = v34;
					break 'b4;
				}
			}
		} else {
			v38 = 16u32;
			break 'b4;
		}
	}
	'b12: {
		v39 = 2u32.wrapping_mul(v38);
		if ((0u32 < v39)) {
			v49 = 0u32;
			'l11: loop {
				v50 = (cx.fp as u64).wrapping_add(4096);
				core::ptr::copy((v20 as u64) as *const u8, (v50 as u64) as *mut u8, 24);
				v52 = (cx.fp as u64).wrapping_add(4104);
				v53 = (((v52 as u64)) as *const u32).read_unaligned();
				(((a0.wrapping_add(((v53.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v49))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v60 = any(&v0);
				if v60 {
					v66 = v49.wrapping_add(1u32);
					if v60 {
						if ((v66 < v39)) {
							v49 = v66;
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
			v74 = 0u32;
			'l19: loop {
				'b25: {
					v75 = (cx.fp as u64).wrapping_add(4096);
					core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
					v77 = (cx.fp as u64).wrapping_add(4112);
					v78 = (((v77 as u64)) as *const u32).read_unaligned();
					v79 = 2u32.wrapping_mul(v78);
					v80 = (cx.fp as u64).wrapping_add(4108);
					v81 = (((v80 as u64)) as *const u32).read_unaligned();
					v83 = v79.wrapping_add(v81.wrapping_mul(1u32));
					v84 = (cx.fp as u64).wrapping_add(4104);
					v85 = (((v84 as u64)) as *const u32).read_unaligned();
					(((a0.wrapping_add(((v85.wrapping_add(4u32.wrapping_mul(v83.wrapping_add(v74))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
					v93 = (((v77 as u64)) as *const u32).read_unaligned();
					v94 = 2u32.wrapping_mul(v93);
					v95 = (((v80 as u64)) as *const u32).read_unaligned();
					v97 = v94.wrapping_add(v95.wrapping_mul(0u32));
					v98 = (((v84 as u64)) as *const u32).read_unaligned();
					(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97.wrapping_add(v74))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v106 = 2784u32.wrapping_add(16u32.wrapping_mul(v74));
					v110 = (((a0.wrapping_add(((v106.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v110 == 0u32)) {
						break 'b25;
					} else {
						'b30: {
							v132 = (((a0.wrapping_add(((v106 as u64))) as u64)) as *const u32).read_unaligned();
							v137 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v132)) as u64))) as u64)) as *const u32).read_unaligned();
							v141 = (((a0.wrapping_add(((v137.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							v144 = ((v141 ^ v141.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
							v146 = (v144 ^ v144.wrapping_shr(15u32 as u32));
							v147 = v38.wrapping_sub(1u32);
							v148 = (v146 & v147);
							v149 = 2u32.wrapping_mul(v148);
							v150 = v149.wrapping_add(1u32);
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v152 = (((v84 as u64)) as *const u32).read_unaligned();
							v158 = (((a0.wrapping_add(((v152.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v150))) as u64))) as u64)) as *const u32).read_unaligned();
							v159 = (v158 != 0u32);
							if v159 {
								core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
								v180 = (((v84 as u64)) as *const u32).read_unaligned();
								v186 = (((a0.wrapping_add(((v180.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v149))) as u64))) as u64)) as *const u32).read_unaligned();
								v187 = (v186 != v141);
								v190 = v187;
								break 'b30;
							} else {
								v190 = v159;
								break 'b30;
							}
						}
						'b38: {
							if v190 {
								v161 = v148;
								'l37: loop {
									v163 = (v161.wrapping_add(1u32) & v147);
									v164 = any(&v0);
									if v164 {
										'b45: {
											v194 = 2u32.wrapping_mul(v163);
											v195 = v194.wrapping_add(1u32);
											core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
											v197 = (((v84 as u64)) as *const u32).read_unaligned();
											v203 = (((a0.wrapping_add(((v197.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v195))) as u64))) as u64)) as *const u32).read_unaligned();
											v204 = (v203 != 0u32);
											if v204 {
												core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
												v208 = (((v84 as u64)) as *const u32).read_unaligned();
												v214 = (((a0.wrapping_add(((v208.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v194))) as u64))) as u64)) as *const u32).read_unaligned();
												v215 = (v214 != v141);
												v218 = v215;
												break 'b45;
											} else {
												v218 = v204;
												break 'b45;
											}
										}
										if v218 {
											v161 = v163;
											continue 'l37;
										} else {
											v166 = v163;
											break 'b38;
										}
									} else {
										v166 = v163;
										break 'b38;
									}
								}
							} else {
								v166 = v148;
								break 'b38;
							}
						}
						v167 = 2u32.wrapping_mul(v166);
						v168 = v167.wrapping_add(1u32);
						core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
						v170 = (((v84 as u64)) as *const u32).read_unaligned();
						v172 = 4u32.wrapping_mul(0u32.wrapping_add(v168));
						v176 = (((a0.wrapping_add(((v170.wrapping_add(v172) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v176 == 0u32)) {
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v223 = (((v84 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v223.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v167))) as u64))) as u64)) as *mut u32).write_unaligned(v141);
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v231 = (((v84 as u64)) as *const u32).read_unaligned();
							v234 = a0.wrapping_add(((v231.wrapping_add(v172) as u64)));
							(((v234 as u64)) as *mut u32).write_unaligned(v74.wrapping_add(1u32));
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v238 = (((v77 as u64)) as *const u32).read_unaligned();
							v239 = 2u32.wrapping_mul(v238);
							v240 = (((v80 as u64)) as *const u32).read_unaligned();
							v242 = v239.wrapping_add(v240.wrapping_mul(0u32));
							v243 = (((v84 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v243.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(v74))) as u64))) as u64)) as *mut u32).write_unaligned(v74);
							break 'b25;
						} else {
							v251 = v176.wrapping_sub(1u32);
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v253 = (((v77 as u64)) as *const u32).read_unaligned();
							v254 = 2u32.wrapping_mul(v253);
							v255 = (((v80 as u64)) as *const u32).read_unaligned();
							v257 = v254.wrapping_add(v255.wrapping_mul(0u32));
							v258 = (((v84 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v258.wrapping_add(4u32.wrapping_mul(v257.wrapping_add(v74))) as u64))) as u64)) as *mut u32).write_unaligned(v251);
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v266 = (((v77 as u64)) as *const u32).read_unaligned();
							v267 = 2u32.wrapping_mul(v266);
							v268 = (((v80 as u64)) as *const u32).read_unaligned();
							v270 = v267.wrapping_add(v268.wrapping_mul(1u32));
							v271 = (((v84 as u64)) as *const u32).read_unaligned();
							v276 = a0.wrapping_add(((v271.wrapping_add(4u32.wrapping_mul(v270.wrapping_add(v74))) as u64)));
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v278 = (((v77 as u64)) as *const u32).read_unaligned();
							v279 = 2u32.wrapping_mul(v278);
							v280 = (((v80 as u64)) as *const u32).read_unaligned();
							v282 = v279.wrapping_add(v280.wrapping_mul(1u32));
							v283 = (((v84 as u64)) as *const u32).read_unaligned();
							v289 = (((a0.wrapping_add(((v283.wrapping_add(4u32.wrapping_mul(v282.wrapping_add(v251))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v276 as u64)) as *mut u32).write_unaligned(v289);
							core::ptr::copy((v20 as u64) as *const u8, (v75 as u64) as *mut u8, 24);
							v292 = (((v77 as u64)) as *const u32).read_unaligned();
							v293 = 2u32.wrapping_mul(v292);
							v294 = (((v80 as u64)) as *const u32).read_unaligned();
							v296 = v293.wrapping_add(v294.wrapping_mul(1u32));
							v297 = (((v84 as u64)) as *const u32).read_unaligned();
							(((a0.wrapping_add(((v297.wrapping_add(4u32.wrapping_mul(v296.wrapping_add(v251))) as u64))) as u64)) as *mut u32).write_unaligned(v74);
							break 'b25;
						}
					}
				}
				v127 = any(&v0);
				if v127 {
					v305 = v74.wrapping_add(1u32);
					if v127 {
						if ((v305 < a1)) {
							v74 = v305;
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
	v113 = (cx.fp as u64).wrapping_add(3072);
	(((v113.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v113.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v113.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v113.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v38);
	(((v113.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(a2);
	return ;
}

/// `layer_kills_n`, called.
pub(super) unsafe fn i29b7045ec04d71fe(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe fn i29c96a276c9e2aa7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v382: R<2>;
	let mut v387: R<2>;
	let mut v388: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v396: bool;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v496: R<4>;
	let mut v497: u64;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v504: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v419: R<2>;
	let mut v526: R<4>;
	let mut v530: R<4>;
	let mut v505: R<4>;
	let mut v507: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v431: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v553: R<4>;
	let mut v554: R<4>;
	let mut v555: u64;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v243: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v563: R<4>;
	let mut v567: R<4>;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v452: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v640: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v578: bool;
	let mut v643: R<4>;
	let mut v644: u64;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v641: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v652: R<4>;
	let mut v656: R<4>;
	let mut v668: bool;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v689: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v326: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v698: R<2>;
	let mut v700: R<2>;
	let mut v703: R<2>;
	let mut v751: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v626: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
	let mut v758: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v713: R<2>;
	let mut v766: R<4>;
	let mut v767: u64;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v775: R<4>;
	let mut v779: R<4>;
	let mut v787: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v802: bool;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v925: R<2>;
	let mut v926: u32;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v734: R<2>;
	let mut v814: R<4>;
	let mut v815: R<4>;
	let mut v816: u64;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v930: bool;
	let mut v824: R<4>;
	let mut v828: R<4>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v838: u32;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: bool;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v842: bool;
	let mut v951: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: bool;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v964: R<2>;
	let mut v863: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	let mut v879: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v979: R<2>;
	let mut v981: R<2>;
	let mut v984: R<2>;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v889: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: bool;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v1005: u32;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v913: R<2>;
	let mut v914: bool;
	let mut v920: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v51 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v95 = ieea01a38e864c8df(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = iaa0b81d7e871c17c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = i75f1df5e509692c3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v14 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v120);
							v145 = ceq_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v136, v145);
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b33: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = v145;
										v162 = bic_r(v156, v161);
										v163 = any(&v162);
										if v163 {
											'b47: {
												v180 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, a0, v144);
													v189 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, v181, v144);
													v193 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v198 = bsl_r(v162, v197, splat(0u32 as u32));
											v166 = v198;
											break 'b33;
										} else {
											v166 = splat(0u32 as u32);
											break 'b33;
										}
									} else {
										v166 = splat(v14 as u32);
										break 'b33;
									}
								}
								'b48: {
									v167 = bsl_r(v157, splat(0u32 as u32), v166);
									v168 = lda_u64(v43, v151);
									v169 = iaa0b81d7e871c17c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((cx.fp as u64).wrapping_add(12544), 368);
									v219 = fla((cx.fp as u64).wrapping_add(24320), 368);
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										ie264f702ab720168(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, a1, v51, v95);
										v227 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										ia2e8077822b941fb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v220, a1, v51, v95);
										v231 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v151, 368);
								i3a4789bef739ba0a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, v218, v51, v169);
								v236 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v218);
								(v238, v239, v240, v241, v242) = (v151, v236, v150, splat(0u32 as u32), v149);
								'l66: loop {
									'b83: {
										v243 = any(&v238);
										if v243 {
											v252 = cne_r(v239, splat(4294967295u32 as u32));
											v253 = and_r(v238, v252);
											v254 = any(&v253);
											if v254 {
												'b99: {
													v257 = and_r(v253, v155);
													v258 = any(&v257);
													if v258 {
														'b108: {
															v261 = cge_r(v239, v167);
															v262 = v261;
															v263 = bic_r(v257, v262);
															v264 = any(&v263);
															if v264 {
																v274 = i8972067e2eab4a5c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v263, a0, v144, v239);
																v276 = bsl_r(v263, ceq_r(v274, R([vdupq_n_u32(0); 2])), v261);
																v279 = v276;
																break 'b108;
															} else {
																v279 = v261;
																break 'b108;
															}
														}
														v280 = bsl_r(v257, v279, v136);
														v267 = v280;
														break 'b99;
													} else {
														v267 = v136;
														break 'b99;
													}
												}
												'b119: {
													v268 = v267;
													v269 = and_r(v253, v268);
													v270 = bic_r(v253, v269);
													v271 = bic_r(v270, v240);
													v272 = any(&v271);
													if v272 {
														v282 = i93fa4e4eb895d431(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v271, a0, a1, v51, v95, v239);
														v284 = ceq_r(v282, R([vdupq_n_u32(0); 2]));
														v285 = and_r(v271, v284);
														v286 = orr_r(v269, v285);
														v287 = bic_r(v271, v286);
														v288 = bic_r(v287, v240);
														v289 = any(&v288);
														if v289 {
															'b134: {
																v298 = cne_r(v169, splat(4294967295u32 as u32));
																v299 = v298;
																v300 = and_r(v288, v299);
																v301 = any(&v300);
																if v301 {
																	v304 = lda_u64(v43, v300);
																	v305 = i96788477f36e23ad(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v300, a0, v304, v97, v51, v169, v95, v239, v217);
																	v307 = bsl_r(v300, ceq_r(v305, R([vdupq_n_u32(0); 2])), v298);
																	v310 = v307;
																	break 'b134;
																} else {
																	v310 = v298;
																	break 'b134;
																}
															}
															v311 = v310;
															v312 = and_r(v288, v311);
															v313 = orr_r(v286, v312);
															v314 = bic_r(v288, v313);
															v315 = bic_r(v314, v240);
															v316 = any(&v315);
															if v316 {
																v318 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v315, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
																v319 = bsl_r(v315, v318, v241);
																if a2 {
																	v322 = bsl_r(v315, v318, v242);
																	v323 = orr_r(v240, v315);
																	(v292, v293, v294) = (v323, v319, v322);
																	break 'b119;
																} else {
																	(v292, v293, v294) = (v240, v319, v242);
																	break 'b119;
																}
															} else {
																(v292, v293, v294) = (v240, v241, v242);
																break 'b119;
															}
														} else {
															(v292, v293, v294) = (v240, v241, v242);
															break 'b119;
														}
													} else {
														(v292, v293, v294) = (v240, v241, v242);
														break 'b119;
													}
												}
												v295 = bic_r(v253, v292);
												v296 = any(&v295);
												if v296 {
													v326 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v295, v218);
													(v238, v239, v240, v241, v242) = (v295, v326, v292, v293, v294);
													continue 'l66;
												} else {
													(v245, v246, v247) = (v292, v293, v294);
													break 'b83;
												}
											} else {
												(v245, v246, v247) = (v240, v241, v242);
												break 'b83;
											}
										} else {
											(v245, v246, v247) = (v240, v241, v242);
											break 'b83;
										}
									}
									v248 = bic_r(v151, v245);
									v249 = any(&v248);
									if v249 {
										'b111: {
											v330 = cne_r(v169, splat(4294967295u32 as u32));
											v331 = and_r(v248, v330);
											v332 = bic_r(v248, v330);
											v333 = any(&v331);
											if v333 {
												v336 = i75f1df5e509692c3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v331, a0, a1, v169, a2, a3, a4, v246);
												v339 = v336;
												break 'b111;
											} else {
												v339 = splat(v14 as u32);
												break 'b111;
											}
										}
										v341 = bsl_r(v248, bsl_r(v332, v246, v339), v247);
										v342 = orr_r(v245, v248);
										(v105, v106, v107) = (v342, v341, v246);
										break 'b10;
									} else {
										(v105, v106, v107) = (v245, v247, v246);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v344 = lda_u64(v43, v108);
						v345 = add64(a0, splat64(208u64 as u64));
						v346 = id30f4e7ee48f685f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v344, v345, v51);
						v348 = cne_r(v346, splat(4294967295u32 as u32));
						v349 = and_r(v108, v348);
						v350 = any(&v349);
						if v350 {
							v353 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v349, 56);
							v355 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v356 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v361 = lda_u32(add64(v356, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v346)), R([vdupq_n_u32(0); 2]))), v349);
							v362 = i2fb49dceb4c0710a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v349, v345, v346);
							v364 = cge_r(v361, v362);
							v365 = and_r(v349, v364);
							v366 = bsl_r(v365, splat(0u32 as u32), v106);
							v367 = orr_r(v105, v365);
							v368 = bic_r(v349, v367);
							v369 = any(&v368);
							if v369 {
								v378 = fla((cx.fp as u64).wrapping_add(43008), 56);
								cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), l64(v345), &v368, 56);
								v380 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v381 = fla((cx.fp as u64).wrapping_add(43040), 56);
								v382 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v387 = lda_u32(add64(v380, mul64(cat_w(add_r(v382, v346), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v368);
								v388 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v368, a0, v387);
								(v391, v392, v393, v394, v395) = (v368, v361, v367, v107, v366);
								'l28: loop {
									'b44: {
										v396 = any(&v391);
										if v396 {
											v406 = clt_r(v392, v362);
											v407 = and_r(v391, v406);
											v408 = any(&v407);
											if v408 {
												'b56: {
													v411 = iff02f81494de869a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v407, a0);
													v413 = ne64(v411, splat64(0u64 as u64));
													v414 = and_r(v407, v413);
													v415 = any(&v414);
													if v415 {
														{ let a = l64(add64(v411, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v414); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v422 = i66cdae86fe23d30f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v407, a0, a1, v388, v392);
													v424 = ceq_r(v422, R([vdupq_n_u32(0); 2]));
													v425 = and_r(v407, v424);
													v426 = bic_r(v407, v425);
													v427 = bic_r(v426, v393);
													v428 = any(&v427);
													if v428 {
														v431 = lda_u64(add64(v388, splat64(600u64 as u64)), v427);
														v437 = lda_u32(add64(v388, add64(v431, cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 2])))), v427);
														v438 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v427, a0, a1, v392, v437, a3, a4, v394);
														v439 = bsl_r(v427, v438, v394);
														if a2 {
															v448 = bsl_r(v427, v438, v395);
															v449 = orr_r(v393, v427);
															(v442, v443, v444) = (v449, v439, v448);
															break 'b69;
														} else {
															(v442, v443, v444) = (v393, v439, v395);
															break 'b69;
														}
													} else {
														(v442, v443, v444) = (v393, v394, v395);
														break 'b69;
													}
												}
												v445 = bic_r(v407, v442);
												v446 = any(&v445);
												if v446 {
													v452 = add_r(v392, splat(1u32 as u32));
													(v391, v392, v393, v394, v395) = (v445, v452, v442, v443, v444);
													continue 'l28;
												} else {
													(v398, v399, v400) = (v442, v443, v444);
													break 'b44;
												}
											} else {
												(v398, v399, v400) = (v393, v394, v395);
												break 'b44;
											}
										} else {
											(v398, v399, v400) = (v393, v394, v395);
											break 'b44;
										}
									}
									v401 = bic_r(v368, v398);
									v402 = bsl_r(v401, v399, v400);
									v403 = orr_r(v398, v401);
									(v372, v373, v374) = (v403, v402, v399);
									break 'b25;
								}
							} else {
								(v372, v373, v374) = (v367, v366, v107);
								break 'b25;
							}
						} else {
							(v372, v373, v374) = (v105, v106, v107);
							break 'b25;
						}
					}
					v375 = bic_r(v108, v372);
					v376 = any(&v375);
					if v376 {
						v455 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v375, 56);
						v457 = fla((cx.fp as u64).wrapping_add(37416), 56);
						v458 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v459 = cle_r(v458, splat(1u32 as u32));
						v460 = v459;
						v461 = bic_r(v375, v460);
						v462 = fla((cx.fp as u64).wrapping_add(37420), 56);
						v463 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v467 = ceq_r(orr_r(v459, ceq_r(v463, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v468 = and_r(v375, v467);
						v469 = bsl_r(v468, splat(0u32 as u32), v373);
						v470 = orr_r(v372, v468);
						v471 = bic_r(v375, v470);
						v472 = any(&v471);
						if v472 {
							'b53: {
								v475 = lda_u64(v43, v471);
								v476 = mul_r(splat(8u32 as u32), v51);
								v482 = lda_u32(add64(v475, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v471);
								v483 = lda_u64(v43, v471);
								v489 = lda_u32(add64(v483, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v471);
								v490 = ceq_r(v482, splat(4294967295u32 as u32));
								v491 = v490;
								v492 = bic_r(v471, v491);
								v493 = any(&v492);
								if v493 {
									'b57: {
										v496 = fla((cx.fp as u64).wrapping_add(43264), 80);
										v497 = (l64(a0)[first(&v492) & 7] as u64);
										v499 = eq64(a0, splat64(v497 as u64));
										v500 = bic_r(v492, v499);
										v501 = any(&v500);
										if v501 {
											i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, a0, v482);
											v526 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										} else {
											i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, v497, v482);
											v530 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										}
									}
									v534 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v535 = bsl_r(v492, v534, splat(0u32 as u32));
									v504 = v535;
									break 'b53;
								} else {
									v504 = splat(0u32 as u32);
									break 'b53;
								}
							}
							'b65: {
								v505 = lda_u64(v45, v471);
								v507 = lda_u32(add64(v505, v64), v471);
								v511 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v507.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v512 = bic_r(v471, v511);
								v514 = bsl_r(v512, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v515 = ic868dd2594054a2f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, a0);
								v516 = v514;
								v517 = if19b70b2cdd1e3f8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, v345, v516, v515);
								v518 = sub_r(R([vdupq_n_u32(0); 2]), v516);
								v519 = if19b70b2cdd1e3f8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, v345, v518, v515);
								v521 = ceq_r(v489, splat(4294967295u32 as u32));
								v522 = and_r(v471, v521);
								v523 = any(&v522);
								if v523 {
									v539 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 2])));
									v540 = and_r(v522, v539);
									v541 = bsl_r(v540, splat(0u32 as u32), v469);
									v542 = orr_r(v470, v540);
									v543 = bic_r(v522, v542);
									v544 = any(&v543);
									if v544 {
										'b78: {
											v553 = fla((cx.fp as u64).wrapping_add(12800), 368);
											v554 = fla((cx.fp as u64).wrapping_add(24576), 368);
											v555 = (l64(a0)[first(&v543) & 7] as u64);
											v557 = eq64(a0, splat64(v555 as u64));
											v558 = bic_r(v543, v557);
											v559 = any(&v558);
											if v559 {
												i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, a0, v482);
												v563 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											} else {
												ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, v555, v482);
												v567 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v543, 368);
										v571 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, v553);
										(v573, v574, v575, v576, v577) = (v543, v571, v542, v374, v541);
										'l84: loop {
											'b104: {
												v578 = any(&v573);
												if v578 {
													v588 = cne_r(v574, splat(4294967295u32 as u32));
													v589 = and_r(v573, v588);
													v590 = any(&v589);
													if v590 {
														'b120: {
															v593 = i93fa4e4eb895d431(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v589, a0, a1, v51, v482, v574);
															v594 = ceq_r(v593, R([vdupq_n_u32(0); 2]));
															v595 = v594;
															v596 = bic_r(v589, v595);
															v597 = any(&v596);
															if v597 {
																v600 = i129575664b84bf8e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v596, a0, a1, v51, v574, (-1i64 as i32));
																v602 = bsl_r(v596, ceq_r(v600, R([vdupq_n_u32(0); 2])), v594);
																v605 = v602;
																break 'b120;
															} else {
																v605 = v594;
																break 'b120;
															}
														}
														'b137: {
															v606 = v605;
															v607 = and_r(v589, v606);
															v608 = bic_r(v589, v607);
															v609 = bic_r(v608, v575);
															v610 = any(&v609);
															if v610 {
																v612 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v609, a0, a1, v574, v518, a3, a4, v576);
																v613 = bsl_r(v609, v612, v576);
																if a2 {
																	v622 = bsl_r(v609, v612, v577);
																	v623 = orr_r(v575, v609);
																	(v616, v617, v618) = (v623, v613, v622);
																	break 'b137;
																} else {
																	(v616, v617, v618) = (v575, v613, v577);
																	break 'b137;
																}
															} else {
																(v616, v617, v618) = (v575, v576, v577);
																break 'b137;
															}
														}
														v619 = bic_r(v589, v616);
														v620 = any(&v619);
														if v620 {
															v626 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v619, v553);
															(v573, v574, v575, v576, v577) = (v619, v626, v616, v617, v618);
															continue 'l84;
														} else {
															(v580, v581, v582) = (v616, v617, v618);
															break 'b104;
														}
													} else {
														(v580, v581, v582) = (v575, v576, v577);
														break 'b104;
													}
												} else {
													(v580, v581, v582) = (v575, v576, v577);
													break 'b104;
												}
											}
											v583 = bic_r(v543, v580);
											v584 = bsl_r(v583, v581, v582);
											v585 = orr_r(v580, v583);
											(v547, v548, v549) = (v585, v581, v584);
											break 'b65;
										}
									} else {
										(v547, v548, v549) = (v542, v374, v541);
										break 'b65;
									}
								} else {
									(v547, v548, v549) = (v470, v374, v469);
									break 'b65;
								}
							}
							v550 = bic_r(v471, v547);
							v551 = any(&v550);
							if v551 {
								'b87: {
									v629 = iff02f81494de869a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v550, a0);
									v630 = v517;
									v631 = and_r(v550, v630);
									v632 = bic_r(v550, v630);
									v633 = any(&v631);
									if v633 {
										v636 = bic_r(v631, v521);
										v637 = any(&v636);
										if v637 {
											'b105: {
												v643 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v644 = (l64(a0)[first(&v636) & 7] as u64);
												v646 = eq64(a0, splat64(v644 as u64));
												v647 = bic_r(v636, v646);
												v648 = any(&v647);
												if v648 {
													i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v636, a0, v489);
													v652 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												} else {
													i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v636, v644, v489);
													v656 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												}
											}
											v660 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v661 = bsl_r(v636, v660, splat(0u32 as u32));
											v640 = v661;
											break 'b87;
										} else {
											v640 = splat(0u32 as u32);
											break 'b87;
										}
									} else {
										v640 = splat(v14 as u32);
										break 'b87;
									}
								}
								v641 = bsl_r(v632, v504, v640);
								(v663, v664, v665, v666, v667) = (v550, v504, v547, v548, v549);
								'l96: loop {
									'b116: {
										v668 = any(&v663);
										if v668 {
											v677 = clt_r(v664, v641);
											v678 = and_r(v663, v677);
											v679 = any(&v678);
											if v679 {
												'b131: {
													v683 = ne64(v629, splat64(0u64 as u64));
													v684 = and_r(v678, v683);
													v685 = any(&v684);
													if v685 {
														{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v684); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b131;
													} else {
														break 'b131;
													}
												}
												'b145: {
													v692 = i8972067e2eab4a5c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v678, a0, v489, v664);
													v693 = ceq_r(v692, R([vdupq_n_u32(0); 2]));
													v694 = v693;
													v695 = bic_r(v678, v694);
													v696 = any(&v695);
													if v696 {
														v698 = i93fa4e4eb895d431(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v695, a0, a1, v51, v489, v664);
														v700 = bsl_r(v695, ceq_r(v698, R([vdupq_n_u32(0); 2])), v693);
														v703 = v700;
														break 'b145;
													} else {
														v703 = v693;
														break 'b145;
													}
												}
												'b155: {
													v704 = v703;
													v705 = bic_r(v678, v704);
													v706 = any(&v705);
													if v706 {
														v708 = i129575664b84bf8e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v705, a0, a1, v51, v664, (1i64 as i32));
														v710 = bsl_r(v705, ceq_r(v708, R([vdupq_n_u32(0); 2])), v703);
														v713 = v710;
														break 'b155;
													} else {
														v713 = v703;
														break 'b155;
													}
												}
												'b167: {
													v714 = v713;
													v715 = and_r(v678, v714);
													v716 = bic_r(v678, v715);
													v717 = bic_r(v716, v665);
													v718 = any(&v717);
													if v718 {
														v720 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v717, a0, a1, v664, v516, a3, a4, v666);
														v721 = bsl_r(v717, v720, v666);
														if a2 {
															v730 = bsl_r(v717, v720, v667);
															v731 = orr_r(v665, v717);
															(v724, v725, v726) = (v731, v721, v730);
															break 'b167;
														} else {
															(v724, v725, v726) = (v665, v721, v667);
															break 'b167;
														}
													} else {
														(v724, v725, v726) = (v665, v666, v667);
														break 'b167;
													}
												}
												v727 = bic_r(v678, v724);
												v728 = any(&v727);
												if v728 {
													v734 = add_r(v664, splat(1u32 as u32));
													(v663, v664, v665, v666, v667) = (v727, v734, v724, v725, v726);
													continue 'l96;
												} else {
													(v670, v671, v672) = (v724, v725, v726);
													break 'b116;
												}
											} else {
												(v670, v671, v672) = (v665, v666, v667);
												break 'b116;
											}
										} else {
											(v670, v671, v672) = (v665, v666, v667);
											break 'b116;
										}
									}
									v673 = bic_r(v550, v670);
									v674 = any(&v673);
									if v674 {
										v739 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 2])));
										v740 = and_r(v673, v739);
										v741 = bsl_r(v740, v671, v672);
										v742 = orr_r(v670, v740);
										v743 = bic_r(v673, v742);
										v744 = any(&v743);
										if v744 {
											(v749, v750) = (v743, v489);
											'l140: loop {
												'b154: {
													v751 = any(&v749);
													if v751 {
														v758 = cne_r(v750, splat(4294967295u32 as u32));
														v761 = and_r(v758, cne_r(v750, v482));
														v762 = and_r(v749, v761);
														v763 = any(&v762);
														if v763 {
															'b162: {
																v766 = fla((cx.fp as u64).wrapping_add(13312), 80);
																v767 = (l64(a0)[first(&v762) & 7] as u64);
																v769 = eq64(a0, splat64(v767 as u64));
																v770 = bic_r(v762, v769);
																v771 = any(&v770);
																if v771 {
																	i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v762, a0, v750);
																	v775 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																} else {
																	i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v762, v767, v750);
																	v779 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																}
															}
															v783 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v784 = bsl_r(v762, v783, v750);
															v785 = bic_r(v762, v742);
															(v749, v750) = (v785, v784);
															continue 'l140;
														} else {
															break 'b154;
														}
													} else {
														break 'b154;
													}
												}
												'b164: {
													v754 = ceq_r(v750, v482);
													v755 = and_r(v743, v754);
													v756 = any(&v755);
													if v756 {
														v787 = bsl_r(v755, v489, v750);
														(v796, v797, v798, v799, v800, v801) = (v755, v787, splat(v14 as u32), v742, v671, v741);
														'l163: loop {
															'b176: {
																v802 = any(&v796);
																if v802 {
																	v809 = cne_r(v797, v482);
																	v810 = and_r(v796, v809);
																	v811 = any(&v810);
																	if v811 {
																		'b182: {
																			v814 = fla((cx.fp as u64).wrapping_add(13312), 80);
																			v815 = fla((cx.fp as u64).wrapping_add(15872), 80);
																			v816 = (l64(a0)[first(&v810) & 7] as u64);
																			v818 = eq64(a0, splat64(v816 as u64));
																			v819 = bic_r(v810, v818);
																			v820 = any(&v819);
																			if v820 {
																				i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, a0, v797);
																				v824 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			} else {
																				i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, v816, v797);
																				v828 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v810, 80);
																		v833 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v834 = bsl_r(v810, v833, v798);
																		v835 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, v814);
																		(v837, v838, v839, v840, v841) = (v810, 0u32, v799, v800, v801);
																		'l186: loop {
																			'b194: {
																				v842 = any(&v837);
																				if v842 {
																					v851 = clt_r(splat(v838 as u32), v835);
																					v852 = and_r(v837, v851);
																					v853 = any(&v852);
																					if v853 {
																						'b200: {
																							v857 = ne64(v629, splat64(0u64 as u64));
																							v858 = and_r(v852, v857);
																							v859 = any(&v858);
																							if v859 {
																								{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v858); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b200;
																							} else {
																								break 'b200;
																							}
																						}
																						'b206: {
																							v866 = i31c56c154a4602b6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v852, a0, v814, splat(v838 as u32));
																							v867 = ceq_r(v866, splat(4294967295u32 as u32));
																							v869 = orr_r(v867, cge_r(v866, v504));
																							v870 = v869;
																							v871 = bic_r(v852, v870);
																							v872 = any(&v871);
																							if v872 {
																								v874 = i8972067e2eab4a5c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v871, a0, v834, v866);
																								v876 = bsl_r(v871, ceq_r(v874, R([vdupq_n_u32(0); 2])), v869);
																								v879 = v876;
																								break 'b206;
																							} else {
																								v879 = v869;
																								break 'b206;
																							}
																						}
																						'b212: {
																							v880 = v879;
																							v881 = bic_r(v852, v880);
																							v882 = any(&v881);
																							if v882 {
																								v884 = i93fa4e4eb895d431(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v881, a0, a1, v51, v482, v866);
																								v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 2])), v879);
																								v889 = v886;
																								break 'b212;
																							} else {
																								v889 = v879;
																								break 'b212;
																							}
																						}
																						'b220: {
																							v890 = v889;
																							v891 = bic_r(v852, v890);
																							v892 = any(&v891);
																							if v892 {
																								v894 = i129575664b84bf8e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v891, a0, a1, v51, v866, (-1i64 as i32));
																								v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 2])), v889);
																								v899 = v896;
																								break 'b220;
																							} else {
																								v899 = v889;
																								break 'b220;
																							}
																						}
																						'b227: {
																							v900 = v899;
																							v901 = and_r(v852, v900);
																							v902 = bic_r(v852, v901);
																							v903 = bic_r(v902, v839);
																							v904 = any(&v903);
																							if v904 {
																								v906 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v903, a0, a1, v866, v518, a3, a4, v840);
																								v907 = bsl_r(v903, v906, v840);
																								if a2 {
																									v916 = bsl_r(v903, v906, v841);
																									v917 = orr_r(v839, v903);
																									(v910, v911, v912) = (v917, v907, v916);
																									break 'b227;
																								} else {
																									(v910, v911, v912) = (v839, v907, v841);
																									break 'b227;
																								}
																							} else {
																								(v910, v911, v912) = (v839, v840, v841);
																								break 'b227;
																							}
																						}
																						v913 = bic_r(v852, v910);
																						v914 = any(&v913);
																						if v914 {
																							v920 = v838.wrapping_add(1u32);
																							(v837, v838, v839, v840, v841) = (v913, v920, v910, v911, v912);
																							continue 'l186;
																						} else {
																							(v844, v845, v846) = (v910, v911, v912);
																							break 'b194;
																						}
																					} else {
																						(v844, v845, v846) = (v839, v840, v841);
																						break 'b194;
																					}
																				} else {
																					(v844, v845, v846) = (v839, v840, v841);
																					break 'b194;
																				}
																			}
																			v847 = bic_r(v810, v844);
																			v848 = bsl_r(v847, v834, v797);
																			(v796, v797, v798, v799, v800, v801) = (v847, v848, v834, v844, v845, v846);
																			continue 'l163;
																		}
																	} else {
																		break 'b176;
																	}
																} else {
																	break 'b176;
																}
															}
															v804 = bic_r(v755, v799);
															v805 = bsl_r(v804, v800, v801);
															v806 = orr_r(v799, v804);
															(v790, v791, v792) = (v806, v800, v805);
															break 'b164;
														}
													} else {
														(v790, v791, v792) = (v742, v671, v741);
														break 'b164;
													}
												}
												v793 = bic_r(v743, v790);
												v794 = any(&v793);
												if v794 {
													(v925, v926, v927, v928, v929) = (v793, 0u32, v790, v791, v792);
													'l177: loop {
														'b185: {
															v930 = any(&v925);
															if v930 {
																v939 = clt_r(splat(v926 as u32), v504);
																v940 = and_r(v925, v939);
																v941 = any(&v940);
																if v941 {
																	'b191: {
																		v945 = ne64(v629, splat64(0u64 as u64));
																		v946 = and_r(v940, v945);
																		v947 = any(&v946);
																		if v947 {
																			{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v946); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b191;
																		} else {
																			break 'b191;
																		}
																	}
																	'b199: {
																		v954 = i8972067e2eab4a5c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v940, a0, v482, splat(v926 as u32));
																		v955 = ceq_r(v954, R([vdupq_n_u32(0); 2]));
																		v956 = v955;
																		v957 = bic_r(v940, v956);
																		v958 = any(&v957);
																		if v958 {
																			v960 = i8972067e2eab4a5c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v957, a0, v489, splat(v926 as u32));
																			v961 = bsl_r(v957, v960, v955);
																			v964 = v961;
																			break 'b199;
																		} else {
																			v964 = v955;
																			break 'b199;
																		}
																	}
																	'b205: {
																		v965 = v964;
																		v966 = bic_r(v940, v965);
																		v967 = any(&v966);
																		if v967 {
																			v969 = i93fa4e4eb895d431(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v966, a0, a1, v51, v482, splat(v926 as u32));
																			v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 2])), v964);
																			v974 = v971;
																			break 'b205;
																		} else {
																			v974 = v964;
																			break 'b205;
																		}
																	}
																	'b211: {
																		v975 = v974;
																		v976 = bic_r(v940, v975);
																		v977 = any(&v976);
																		if v977 {
																			v979 = i129575664b84bf8e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v976, a0, a1, v51, splat(v926 as u32), (-1i64 as i32));
																			v981 = bsl_r(v976, ceq_r(v979, R([vdupq_n_u32(0); 2])), v974);
																			v984 = v981;
																			break 'b211;
																		} else {
																			v984 = v974;
																			break 'b211;
																		}
																	}
																	'b219: {
																		v985 = v984;
																		v986 = and_r(v940, v985);
																		v987 = bic_r(v940, v986);
																		v988 = bic_r(v987, v927);
																		v989 = any(&v988);
																		if v989 {
																			v991 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v988, a0, a1, splat(v926 as u32), v518, a3, a4, v928);
																			v992 = bsl_r(v988, v991, v928);
																			if a2 {
																				v1001 = bsl_r(v988, v991, v929);
																				v1002 = orr_r(v927, v988);
																				(v995, v996, v997) = (v1002, v992, v1001);
																				break 'b219;
																			} else {
																				(v995, v996, v997) = (v927, v992, v929);
																				break 'b219;
																			}
																		} else {
																			(v995, v996, v997) = (v927, v928, v929);
																			break 'b219;
																		}
																	}
																	v998 = bic_r(v940, v995);
																	v999 = any(&v998);
																	if v999 {
																		v1005 = v926.wrapping_add(1u32);
																		(v925, v926, v927, v928, v929) = (v998, v1005, v995, v996, v997);
																		continue 'l177;
																	} else {
																		(v932, v933, v934) = (v995, v996, v997);
																		break 'b185;
																	}
																} else {
																	(v932, v933, v934) = (v927, v928, v929);
																	break 'b185;
																}
															} else {
																(v932, v933, v934) = (v927, v928, v929);
																break 'b185;
															}
														}
														v935 = bic_r(v793, v932);
														v936 = bsl_r(v935, v933, v934);
														v60 = v936;
														break 'b5;
													}
												} else {
													v60 = v792;
													break 'b5;
												}
											}
										} else {
											v60 = v741;
											break 'b5;
										}
									} else {
										v60 = v672;
										break 'b5;
									}
								}
							} else {
								v60 = v549;
								break 'b5;
							}
						} else {
							v60 = v469;
							break 'b5;
						}
					} else {
						v60 = v373;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = id71ad280a952e7ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `wave_retract_header_items`'s chunk of every lane.
pub(super) unsafe fn i29e4946277df00cc(cx: Cx) {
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
	i639a2566d5b289ce(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_write_items`'s chunk of every lane.
pub(super) unsafe fn i29e4dba857f88f40(cx: Cx) {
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
	i5fa518e9ee0a88b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_segments_items_inner`, called.
pub(super) unsafe fn i2a1057d1b763073f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<4>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v176: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v149 = (l64(v146)[first(&v115) & 7] as u64);
								i75ef08ba90d77e6a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v142, v145, false);
								v151 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v151 as u64); 8], &v115, 216);
								v154 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v155 = bsl_r(v115, v154, v85);
								v156 = fla((cx.fp as u64).wrapping_add(41728), 64);
								v157 = v142.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v158);
								v160 = (words2(v155)[first(&v115) & 7] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 8], &v115, 64);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v166 = (((v157 as u64)) as *const u32).read_unaligned();
								v167 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v166);
								(v170, v171) = (v160, v155);
								break 'b25;
							} else {
								(v170, v171) = (v45, v85);
								break 'b25;
							}
						}
						v173 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v170 as u32)))[first(&v62) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v173);
						if v63 {
							v176 = v84.wrapping_add(1u32);
							if v63 {
								if ((v176 < v48)) {
									(v84, v85) = (v176, v171);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of_inner`, called.
pub(super) unsafe fn i2ae1f9f32711927d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<2>;
	let mut v132: R<4>;
	let mut v134: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<2>;
	let mut v179: u64;
	let mut v181: R<2>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words2(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((cx.fp as u64).wrapping_add(22016), 36);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					{ let i = words2(iota(0)); stj_u32(v8, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22016).wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								i531c06c3f54acb48(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v161, v120, (lo::<2, 4>(v169)), v132);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v181 = ld_u32(((cx.fp as u64).wrapping_add(22016).wrapping_add((v179 as u64))) as *const u8, iota(0), 36);
							v182 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
									continue 'l30;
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
		}
	}
}

/// `consolidate_place_items`'s chunk of every lane.
pub(super) unsafe fn i2ae37d3cb8ed3be1(cx: Cx) {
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
	ib6ab5982cb6314d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

