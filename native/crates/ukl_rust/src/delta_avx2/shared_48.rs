//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f8d201bb0106a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v123: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: u64;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v471: R<2>;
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
						v59 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v55, a0);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<1, 2>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<1, 2>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 1]))), v55);
						v85 = lda_u64(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
						v87 = shrv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 1]))), splat(63)))), v73)), v42);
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
											v175 = i5ed6a955e0aedbcd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v174);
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
								v126 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v125, a0);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 1]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<1, 2>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<1, 2>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 1]))), v125);
								v152 = lda_u64(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
								v154 = shrv64(v148, and_r(lo::<1, 2>(cat_w(v144, R([vdupq_n_u32(0); 1]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 1]))), splat(63)))), v140)), v101);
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
										v202 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v193, a0);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 1]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 1]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<1, 2>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<1, 2>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 1]))), v193);
										v226 = lda_u64(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
										v228 = shrv64(v222, and_r(lo::<1, 2>(cat_w(v218, R([vdupq_n_u32(0); 1]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 1]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<1, 2>(v243)), R([vdupq_n_u32(0); 1])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 1]));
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
									v270 = i644b584957be9d9f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 1]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 1]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 1]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<1, 2>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<1, 2>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 1]))), v266);
									v307 = lda_u64(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v309 = shrv64(v303, and_r(lo::<1, 2>(cat_w(v299, R([vdupq_n_u32(0); 1]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 1]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 1]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<1, 2>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<1, 2>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 1]))), v266);
									v340 = lda_u64(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v342 = shrv64(v336, and_r(lo::<1, 2>(cat_w(v332, R([vdupq_n_u32(0); 1]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 1]))), splat(63)))), v328);
									v350 = lo::<1, 2>(and_r(v348, splat64(127u64 as u64)));
									v351 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 1]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<1, 2>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<1, 2>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 1]))), v266);
									v379 = lda_u64(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v381 = shrv64(v375, and_r(lo::<1, 2>(cat_w(v371, R([vdupq_n_u32(0); 1]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 1]))), splat(63)))), v367);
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
								v401 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 1]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<1, 2>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<1, 2>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 1]))), v398);
								v427 = lda_u64(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v398);
								v429 = shrv64(v423, and_r(lo::<1, 2>(cat_w(v419, R([vdupq_n_u32(0); 1]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 1]))), splat(63)))), v415);
								v436 = i644b584957be9d9f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<1, 2>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<1, 2>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 1]))), v398);
								v460 = lda_u64(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v398);
								v462 = shrv64(v456, and_r(lo::<1, 2>(cat_w(v452, R([vdupq_n_u32(0); 1]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 1]))), splat(63)))), v448)), v397);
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
			v49 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica69ee66a7f473ce(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6ab6cbc006c63f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = i6cb992dc8dc64771(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab93dfddc83b221(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<1>;
	let mut v134: u64;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: u32;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v157: u32;
	let mut v165: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = (l64(v66)[first(&v60) & 7] as u64);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v68);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v60, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v60, ceq_r(v116, R([vdupq_n_u32(0); 1])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v60, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v129 = bic_r(v60, v106);
							if v108 {
								v134 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = a2.wrapping_add(((v77.wrapping_mul(v50) as u64)));
								v138 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v51 as u64); 8], &v107, 176);
								v140 = fla((cx.fp as u64).wrapping_add(27904), 144);
								v141 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v142 = (l64(v138)[first(&v107) & 7] as u64);
								ie8fb326bc1fccbfb(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v107, v142, v134, v137);
								v144 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v144 as u64); 8], &v107, 144);
								cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(32512), &v107, 144);
								v148 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v107, v142, v148);
								v150 = fla((cx.fp as u64).wrapping_add(28040), 144);
								v151 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(28040)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v152 = ((((cx.fp as u64).wrapping_add(28040).wrapping_add(first(&v107) as u64 * 144)) as *const u8).read_unaligned() != 0);
								if v152 {
									v155 = 0u32;
									break 'b27;
								} else {
									v161 = fla((cx.fp as u64).wrapping_add(28012), 144);
									v162 = ld_u32(((cx.fp as u64).wrapping_add(28012)) as *const u8, iota(0), 144);
									v163 = (((cx.fp as u64).wrapping_add(28012).wrapping_add(first(&v107) as u64 * 144)) as *const u32).read_unaligned();
									v155 = v163;
									break 'b27;
								}
							} else {
								v155 = v43;
								break 'b27;
							}
						}
						v157 = (words1(bsl_r(v129, splat(0u32 as u32), splat(v155 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v84, a3, v157);
						if v61 {
							v165 = v77.wrapping_add(1u32);
							if v61 {
								if ((v165 < v46)) {
									v77 = v165;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icae86f02c3794287(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v13: R<1>;
	let mut v25: R<1>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v86: bool;
	let mut v89: u64;
	let mut v90: u64;
	let mut v98: u64;
	let mut v101: u64;
	let mut v138: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: bool;
	let mut v157: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v111: u64;
	let mut v120: u64;
	let mut v121: i64;
	let mut v134: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v162: u8;
	let mut v163: u32;
	let mut v165: u64;
	let mut v169: bool;
	let mut v172: bool;
	let mut v144: u32;
	let mut v148: u32;
	let mut v145: u32;
	let mut v146: bool;
	let mut v149: u32;
	let mut v176: u32;
	let mut v177: bool;
	let mut v207: u32;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: bool;
	let mut v185: bool;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v217: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v191: u8;
	let mut v192: u32;
	let mut v194: u64;
	let mut v200: bool;
	let mut v203: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v244: bool;
	let mut v226: u64;
	let mut v227: u32;
	let mut v280: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v440: u32;
	let mut v441: u32;
	let mut v231: u64;
	let mut v233: u64;
	let mut v237: u64;
	let mut v451: u32;
	let mut v246: u64;
	let mut v247: i64;
	let mut v248: u64;
	let mut v250: u64;
	let mut v254: u64;
	let mut v256: i64;
	let mut v257: u64;
	let mut v263: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v444: u32;
	let mut v445: u32;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v285: u64;
	let mut v287: u32;
	let mut v289: u32;
	let mut v290: bool;
	let mut v447: u32;
	let mut v448: i32;
	let mut v420: u32;
	let mut v294: bool;
	let mut v296: bool;
	let mut v462: u32;
	let mut v465: u32;
	let mut v466: u32;
	let mut v423: bool;
	let mut v303: u32;
	let mut v304: bool;
	let mut v307: bool;
	let mut v310: u32;
	let mut v311: bool;
	let mut v314: bool;
	let mut v426: u32;
	let mut v428: bool;
	let mut v431: bool;
	let mut v308: i32;
	let mut v298: i32;
	let mut v315: i32;
	let mut v299: bool;
	let mut v300: u32;
	let mut v301: bool;
	let mut v341: bool;
	let mut v317: u32;
	let mut v335: bool;
	let mut v318: u64;
	let mut v322: u16;
	let mut v323: u32;
	let mut v325: u64;
	let mut v331: bool;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v345: u32;
	let mut v362: R<1>;
	let mut v360: bool;
	let mut v348: u32;
	let mut v349: bool;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v352: bool;
	let mut v355: bool;
	let mut v412: u32;
	let mut v370: R<1>;
	let mut v397: u32;
	let mut v382: u64;
	let mut v375: u64;
	let mut v376: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v391: u32;
	let mut v395: R<1>;
	let mut v377: u64;
	let mut v378: i64;
	let mut v380: u64;
	let mut v403: u32;
	let mut v406: u32;
	v13 = k;
	v25 = R([vdupq_n_u32(0); 1]);
	v42 = (cx.fp as u64).wrapping_add(512);
	v43 = (cx.fp as u64).wrapping_add(3072);
	ia3593d3b56f6f529(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v45 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 80);
	core::ptr::copy((v43 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
	v48 = a0.wrapping_add(184u64);
	core::ptr::copy((v42 as u64) as *const u8, (v48 as u64) as *mut u8, 80);
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	v52 = a0.wrapping_add(312u64);
	v53 = (cx.fp as u64).wrapping_add(564);
	v54 = (((v53 as u64)) as *const u32).read_unaligned();
	(((v52 as u64)) as *mut u32).write_unaligned(v54);
	v56 = a0.wrapping_add(324u64);
	v57 = (cx.fp as u64).wrapping_add(556);
	v58 = (((v57 as u64)) as *const u32).read_unaligned();
	(((v56 as u64)) as *mut u32).write_unaligned(v58);
	v60 = a0.wrapping_add(328u64);
	v61 = (cx.fp as u64).wrapping_add(560);
	v62 = (((v61 as u64)) as *const u32).read_unaligned();
	(((v60 as u64)) as *mut u32).write_unaligned(v62);
	v64 = a0.wrapping_add(316u64);
	(((v64 as u64)) as *mut u32).write_unaligned(2u32);
	v66 = (((v61 as u64)) as *const u32).read_unaligned();
	v67 = (((v57 as u64)) as *const u32).read_unaligned();
	if ((v66 == v67)) {
		return ;
	} else {
		v71 = a0.wrapping_add(300u64);
		v72 = (((v71 as u64)) as *const u32).read_unaligned();
		if ((v72 == 0u32)) {
			return ;
		} else {
			v76 = (cx.fp as u64).wrapping_add(576);
			v77 = ((((v76 as u64)) as *const u8).read_unaligned() != 0);
			if v77 {
				'b11: {
					v79 = a0.wrapping_add(280u64);
					v80 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((((((v80.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v89 = (((v42 as u64)) as *const u64).read_unaligned();
						v90 = (((v79 as u64)) as *const u64).read_unaligned();
						v98 = (((v89.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v90.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v101 = v98;
						break 'b11;
					} else {
						v101 = 0u64;
						break 'b11;
					}
				}
				if ((v101 == 0u64)) {
					return ;
				} else {
					v105 = (((v42 as u64)) as *const u64).read_unaligned();
					v107 = (((v105.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v64 as u64)) as *mut u32).write_unaligned(3u32);
					v109 = a0.wrapping_add(344u64);
					v111 = (((v101 as u64)) as u64);
					(((v109 as u64)) as *mut u64).write_unaligned(v111.wrapping_add(4u64.wrapping_mul((((v107 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v120 = (((v42 as u64)) as *const u64).read_unaligned();
					v121 = i1067d79296d519e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, 0u32);
					v134 = (((v120.wrapping_add(((v101.wrapping_add(((4u32.wrapping_mul(((((((((((((v121 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v107))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v56 as u64)) as *mut u32).write_unaligned(v134);
					(((v60 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			} else {
				v86 = i2081a86390c557b5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				if ((!v86)) {
					v138 = (((v56 as u64)) as *const u32).read_unaligned();
					(((v60 as u64)) as *mut u32).write_unaligned(v138);
					return ;
				} else {
					'b16: {
						v141 = (((v71 as u64)) as *const u32).read_unaligned();
						v142 = (0u32 < v141);
						if v142 {
							v152 = (cx.fp as u64).wrapping_add(568);
							v153 = (((v152 as u64)) as *const u32).read_unaligned();
							v154 = (0u32 < v153);
							v157 = v154;
							break 'b16;
						} else {
							v157 = v142;
							break 'b16;
						}
					}
					'b19: {
						if v157 {
							v159 = (cx.fp as u64).wrapping_add(536);
							v160 = (((v159 as u64)) as *const u64).read_unaligned();
							v162 = (((v160.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v163 = (v162 as u32);
							v165 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v169 = (v163 == ((((v165.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v172 = v169;
							break 'b19;
						} else {
							v172 = v157;
							break 'b19;
						}
					}
					'b23: {
						if v172 {
							v144 = 0u32;
							'l22: loop {
								v145 = v144.wrapping_add(1u32);
								v146 = any(&v13);
								if v146 {
									'b32: {
										v176 = (((v71 as u64)) as *const u32).read_unaligned();
										v177 = (v145 < v176);
										if v177 {
											v180 = (cx.fp as u64).wrapping_add(568);
											v181 = (((v180 as u64)) as *const u32).read_unaligned();
											v182 = (v145 < v181);
											v185 = v182;
											break 'b32;
										} else {
											v185 = v177;
											break 'b32;
										}
									}
									'b44: {
										if v185 {
											v187 = (cx.fp as u64).wrapping_add(536);
											v188 = (((v187 as u64)) as *const u64).read_unaligned();
											v191 = (((v188.wrapping_add(((v145 as u64))) as u64)) as *const u8).read_unaligned();
											v192 = (v191 as u32);
											v194 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v200 = (v192 == ((((v194.wrapping_shr(((4u32.wrapping_mul(v145) as u64)) as u32) as u32)) & 15u32)));
											v203 = v200;
											break 'b44;
										} else {
											v203 = v185;
											break 'b44;
										}
									}
									if v203 {
										v144 = v145;
										continue 'l22;
									} else {
										v148 = v145;
										break 'b23;
									}
								} else {
									v148 = v145;
									break 'b23;
								}
							}
						} else {
							v148 = 0u32;
							break 'b23;
						}
					}
					'b31: {
						v149 = (((v71 as u64)) as *const u32).read_unaligned();
						if ((v148 < v149)) {
							(v207, v208) = (0u32, v25);
							'l30: loop {
								'b65: {
									'b41: {
										if ((v207 == 1u32)) {
											v217 = (((v71 as u64)) as *const u32).read_unaligned();
											if ((v217 == 1u32)) {
												v221 = (cx.fp as u64).wrapping_add(544);
												v222 = (((v221 as u64)) as *const u64).read_unaligned();
												if ((v222 != 0u64)) {
													v226 = (cx.fp as u64).wrapping_add(552);
													v227 = (((v226 as u64)) as *const u32).read_unaligned();
													if ((v227 != 2u32)) {
														v231 = (((v221 as u64)) as *const u64).read_unaligned();
														v233 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v237 = ic5f9183dacf738e1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v231, ((((v233.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v237 != 0u64)) {
															v246 = (cx.fp as u64).wrapping_add(6400);
															v247 = i1067d79296d519e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, 0u32);
															v248 = (cx.fp as u64).wrapping_add(6656);
															iba63e8c9c87b4a6e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v237, v247);
															v250 = (cx.fp as u64).wrapping_add(10240);
															core::ptr::copy((v250 as u64) as *const u8, (v248 as u64) as *mut u8, 8);
															core::ptr::copy((v248 as u64) as *const u8, (v246 as u64) as *mut u8, 8);
															(((v64 as u64)) as *mut u32).write_unaligned(5u32);
															v254 = a0.wrapping_add(336u64);
															v256 = (v237.wrapping_add(136u64) as i64);
															v257 = (((v221 as u64)) as *const u64).read_unaligned();
															(((v254 as u64)) as *mut u32).write_unaligned(((v256.wrapping_sub(((v257 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v263 = (((v246 as u64)) as *const u32).read_unaligned();
															(((v56 as u64)) as *mut u32).write_unaligned(v263);
															v265 = (cx.fp as u64).wrapping_add(6404);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															(((v60 as u64)) as *mut u32).write_unaligned(v266);
															v268 = orr_r(v208, v13);
															v271 = v268;
															break 'b65;
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												} else {
													break 'b41;
												}
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									}
									'b55: {
										v241 = (cx.fp as u64).wrapping_add(8704);
										core::ptr::copy((v42 as u64) as *const u8, (v241 as u64) as *mut u8, 80);
										v243 = (cx.fp as u64).wrapping_add(8768);
										v244 = ((((v243 as u64)) as *const u8).read_unaligned() != 0);
										if v244 {
											v280 = 0u32;
											break 'b55;
										} else {
											v276 = (((v241 as u64)) as *const u64).read_unaligned();
											v278 = (((v276.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v280 = v278;
											break 'b55;
										}
									}
									if ((0u32 < v280)) {
										(v283, v284) = (0u32, v208);
										'l66: loop {
											'b88: {
												v285 = ic1941d70578c9e0d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v42, v283);
												v287 = (((v285.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v289 = (((v285.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v290 = (v207 == 0u32);
												if v290 {
													'b83: {
														v294 = (v289 == 2u32);
														if v294 {
															v303 = (((v71 as u64)) as *const u32).read_unaligned();
															v304 = (v287 >= v303);
															v307 = v304;
															break 'b83;
														} else {
															v307 = v294;
															break 'b83;
														}
													}
													v308 = (v307 as i32);
													v298 = v308;
													break 'b88;
												} else {
													'b84: {
														v296 = (v289 == 0u32);
														if v296 {
															v310 = (((v71 as u64)) as *const u32).read_unaligned();
															v311 = (v287 == v310);
															v314 = v311;
															break 'b84;
														} else {
															v314 = v296;
															break 'b84;
														}
													}
													v315 = (v314 as i32);
													v298 = v315;
													break 'b88;
												}
											}
											'b95: {
												v299 = (v298 != 0);
												v300 = (((v71 as u64)) as *const u32).read_unaligned();
												v301 = (0u32 < v300);
												if v301 {
													v341 = v299;
													break 'b95;
												} else {
													v341 = v301;
													break 'b95;
												}
											}
											'b99: {
												if v341 {
													v317 = 0u32;
													'l98: loop {
														v318 = v285.wrapping_add(8u64);
														v322 = (((v318.wrapping_add(((2u32.wrapping_mul(v317) as u64))) as u64)) as *const u16).read_unaligned();
														v323 = (v322 as u32);
														v325 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v331 = (v323 == ((((v325.wrapping_shr(((4u32.wrapping_mul(v317) as u64)) as u32) as u32)) & 15u32)));
														v332 = bic_r(v13, v284);
														v333 = any(&v332);
														if v333 {
															v345 = v317.wrapping_add(1u32);
															if v333 {
																'b115: {
																	v348 = (((v71 as u64)) as *const u32).read_unaligned();
																	v349 = (v345 < v348);
																	if v349 {
																		v352 = if any(&v332) { v331 } else { v349 };
																		v355 = v352;
																		break 'b115;
																	} else {
																		v355 = v349;
																		break 'b115;
																	}
																}
																if v355 {
																	v317 = v345;
																	continue 'l98;
																} else {
																	v335 = v331;
																	break 'b99;
																}
															} else {
																v335 = v331;
																break 'b99;
															}
														} else {
															v335 = v331;
															break 'b99;
														}
													}
												} else {
													v335 = v299;
													break 'b99;
												}
											}
											'b106: {
												v336 = bic_r(v13, v284);
												if ((!v335)) {
													v362 = v284;
													break 'b106;
												} else {
													v360 = any(&v336);
													if v360 {
														if v290 {
															(((v64 as u64)) as *mut u32).write_unaligned(4u32);
															i682491a7e51dd937(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, a0, v285);
															v370 = orr_r(v284, v336);
															v362 = v370;
															break 'b106;
														} else {
															if v360 {
																'b128: {
																	if v360 {
																		v397 = (((v71 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v397)) {
																			(v375, v376) = (2611923443488327891u64, 0u32);
																			'l129: loop {
																				v377 = (((v42 as u64)) as *const u64).read_unaligned();
																				v378 = i1067d79296d519e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, a0, v376);
																				v380 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, v377, 0u32, v375, ((v378 as u64)));
																				if v360 {
																					v403 = v376.wrapping_add(1u32);
																					if v360 {
																						v406 = (((v71 as u64)) as *const u32).read_unaligned();
																						if ((v403 < v406)) {
																							(v375, v376) = (v380, v403);
																							continue 'l129;
																						} else {
																							v382 = v380;
																							break 'b128;
																						}
																					} else {
																						v382 = v380;
																						break 'b128;
																					}
																				} else {
																					v382 = v380;
																					break 'b128;
																				}
																			}
																		} else {
																			v382 = 2611923443488327891u64;
																			break 'b128;
																		}
																	} else {
																		v382 = 2611923443488327891u64;
																		break 'b128;
																	}
																}
																v383 = (((v42 as u64)) as *const u64).read_unaligned();
																v384 = i9965902650e343fa(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, v383, 0u32, v283, v382);
																(((v64 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v283);
																(((v56 as u64)) as *mut u32).write_unaligned(((v384.wrapping_shr(32u64 as u32) as u32)));
																v391 = (((v56 as u64)) as *const u32).read_unaligned();
																(((v60 as u64)) as *mut u32).write_unaligned(v391.wrapping_add(((v384 as u32))));
																v395 = orr_r(v284, v336);
																v362 = v395;
																break 'b106;
															} else {
																v362 = v284;
																break 'b106;
															}
														}
													} else {
														v362 = v284;
														break 'b106;
													}
												}
											}
											v363 = bic_r(v13, v362);
											v364 = any(&v363);
											if v364 {
												v412 = v283.wrapping_add(1u32);
												if v364 {
													if ((v412 < v280)) {
														(v283, v284) = (v412, v362);
														continue 'l66;
													} else {
														v271 = v362;
														break 'b65;
													}
												} else {
													v271 = v362;
													break 'b65;
												}
											} else {
												v271 = v362;
												break 'b65;
											}
										}
									} else {
										v271 = v208;
										break 'b65;
									}
								}
								v272 = bic_r(v13, v271);
								v273 = any(&v272);
								if v273 {
									v420 = v207.wrapping_add(1u32);
									if v273 {
										'b87: {
											v423 = (v420 < 2u32);
											if v423 {
												v426 = (((v71 as u64)) as *const u32).read_unaligned();
												v428 = if any(&v272) { ((v148 < v426)) } else { v423 };
												v431 = v428;
												break 'b87;
											} else {
												v431 = v423;
												break 'b87;
											}
										}
										if v431 {
											(v207, v208) = (v420, v271);
											continue 'l30;
										} else {
											v211 = v271;
											break 'b31;
										}
									} else {
										v211 = v271;
										break 'b31;
									}
								} else {
									v211 = v271;
									break 'b31;
								}
							}
						} else {
							v211 = v25;
							break 'b31;
						}
					}
					v212 = bic_r(v13, v211);
					v213 = any(&v212);
					if v213 {
						if ((v148 == 0u32)) {
							return ;
						} else {
							if v213 {
								'b64: {
									v440 = (((v57 as u64)) as *const u32).read_unaligned();
									v441 = (((v61 as u64)) as *const u32).read_unaligned();
									if v213 {
										if ((v440 < v441)) {
											(v444, v445) = (v440, v441);
											'l67: loop {
												'b80: {
													v447 = v444.wrapping_add(v445).checked_div(2u32).unwrap_or(0);
													v448 = i5ea8f2e2ec74b36e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v212, a0, v42, v447, v148);
													if ((v448 < (0i64 as i32))) {
														v462 = v447.wrapping_add(1u32);
														(v465, v466) = (v462, v445);
														break 'b80;
													} else {
														(v465, v466) = (v444, v447);
														break 'b80;
													}
												}
												if v213 {
													if ((v465 < v466)) {
														(v444, v445) = (v465, v466);
														continue 'l67;
													} else {
														v451 = v465;
														break 'b64;
													}
												} else {
													v451 = v465;
													break 'b64;
												}
											}
										} else {
											v451 = v440;
											break 'b64;
										}
									} else {
										v451 = v440;
										break 'b64;
									}
								}
								(((v64 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v148);
								(((v56 as u64)) as *mut u32).write_unaligned(v451);
								return ;
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb4824dbb1bfd719(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v107: u32;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i8c5821a51e3d5802(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words1(v17); let l = words1(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
		{ let i = words1(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words1(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
		{ let i = words1(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i8c5821a51e3d5802(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words1(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i8c5821a51e3d5802(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words1(v58); let l = words1(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words1(v56); let l = words1(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				{ let i = words1(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(8 * r))));
				{ let i = words1(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb5d758249245ab3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	v1 = k;
	v10 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i794c21d9f20833b7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, splat(v18 as u32), 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `sk_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb1798344b2266e(cx: Cx, k: R<1>, a0: u64) {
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

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbe441ded269d601(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v25: u8;
	let mut v26: u64;
	let mut v31: R<2>;
	let mut v34: u32;
	v1 = k;
	(v9, v10, v11) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(splat(v10 as u32), a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v25 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
					v26 = (v25 as u64);
					v31 = bsl_w(v18, orr_r(v11, splat64(v26.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32) as u64)), v11);
					if v19 {
						v34 = v10.wrapping_add(1u32);
						(v9, v10, v11) = (v18, v34, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc68e63d67ff794d(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v31: R<1>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, 0u32, v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(splat(v25 as u32), a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, splat64((((v25 as u64)).wrapping_mul(8u64)) as u64)), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<1, 2>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<1, 2>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v55 = v25.wrapping_add(1u32);
								(v24, v25, v26) = (v35, v55, v52);
								continue 'l3;
							} else {
								v29 = v52;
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
				v31 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = ie36ba6421170e234(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc940b0d2b1be600(cx: Cx) {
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
	if84cd44986dd3465(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccaa42c337303e52(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<1, 2>(v44);
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccef6c98f1b2fa47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v159: bool;
	let mut v156: u32;
	let mut v157: bool;
	let mut v152: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v174: bool;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v265: bool;
	let mut v365: u64;
	let mut v366: u64;
	let mut v182: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v194: u32;
	let mut v195: bool;
	let mut v196: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v267: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v282: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v211: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v292: u32;
	let mut v299: u32;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v312: R<1>;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v309: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: u32;
	let mut v316: bool;
	let mut v310: bool;
	let mut v226: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v357: u32;
	let mut v228: bool;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v247: u32;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v354: u32;
	v10 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v10, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v10, v108);
		v110 = bic_r(v10, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				'b17: {
					v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v126, v63, v131);
					v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v126, v63, v134);
					v137 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v139 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v139 == 4u32)) {
						'b18: {
							v146 = (((v135.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 == 0u32);
							if v147 {
								v159 = v147;
								break 'b18;
							} else {
								v156 = (((v135.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v157 = (v156 != 0u32);
								v159 = v157;
								break 'b18;
							}
						}
						v160 = splat(if v159 { u32::MAX } else { 0 });
						v161 = and_r(v126, v160);
						v162 = orr_r(v125, v161);
						v163 = bic_r(v126, v162);
						v164 = any(&v163);
						if v164 {
							v167 = (((v135.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v169 = (((v135.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v172, v173) = (v163, 0u32);
							'l25: loop {
								v174 = any(&v172);
								if v174 {
									v177 = splat(if ((v173 < v141)) { u32::MAX } else { 0 });
									v178 = and_r(v172, v177);
									v179 = any(&v178);
									if v179 {
										'b42: {
											v182 = 8u32.wrapping_mul(v173);
											v187 = v135.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v182.wrapping_add(5u32))) as u64)));
											v188 = (((v187 as u64)) as *const u32).read_unaligned();
											v194 = (((v135.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v182.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v195 = (v194 != 0u32);
											v196 = (v167 == 1u32);
											if v196 {
												v200 = bsl_r(v178, splat(if ((v188 == 1u32)) { u32::MAX } else { 0 }), splat(if v196 { u32::MAX } else { 0 }));
												v203 = v200;
												break 'b42;
											} else {
												v203 = splat(if v196 { u32::MAX } else { 0 });
												break 'b42;
											}
										}
										'b51: {
											v204 = v203;
											v205 = and_r(v178, v204);
											v211 = (((base_on(&v205, (v135.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v182.wrapping_add(4u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v214 = and_r(v203, splat(if ((v211 == v169)) { u32::MAX } else { 0 }));
											v215 = and_r(v178, v214);
											v216 = bic_r(v178, v214);
											v217 = any(&v215);
											if v217 {
												v219 = splat(if v195 { u32::MAX } else { 0 });
												v220 = bic_r(v215, v219);
												v222 = (words1(bsl_r(v220, splat(5u32 as u32), splat(2u32 as u32)))[first(&v215) & 7] as u32);
												(((v187 as u64)) as *mut u32).write_unaligned(v222);
												break 'b51;
											} else {
												break 'b51;
											}
										}
										'b64: {
											v226 = any(&v216);
											if v226 {
												'b69: {
													v228 = (v167 == 2u32);
													if v228 {
														v235 = bsl_r(v216, splat(if ((v188 == 3u32)) { u32::MAX } else { 0 }), splat(if v228 { u32::MAX } else { 0 }));
														v238 = v235;
														break 'b69;
													} else {
														v238 = splat(if v228 { u32::MAX } else { 0 });
														break 'b69;
													}
												}
												v240 = and_r(v238, splat(if v195 { u32::MAX } else { 0 }));
												v241 = and_r(v216, v240);
												v242 = any(&v241);
												if v242 {
													(((v187 as u64)) as *mut u32).write_unaligned(6u32);
													break 'b64;
												} else {
													break 'b64;
												}
											} else {
												break 'b64;
											}
										}
										v231 = bic_r(v178, v162);
										v232 = any(&v231);
										if v232 {
											v247 = v173.wrapping_add(1u32);
											(v172, v173) = (v231, v247);
											continue 'l25;
										} else {
											(v150, v151) = (v163, v162);
											break 'b17;
										}
									} else {
										(v150, v151) = (v163, v162);
										break 'b17;
									}
								} else {
									(v150, v151) = (v163, v162);
									break 'b17;
								}
							}
						} else {
							(v150, v151) = (v163, v162);
							break 'b17;
						}
					} else {
						(v150, v151) = (v126, v125);
						break 'b17;
					}
				}
				v152 = any(&v150);
				if v152 {
					'b27: {
						if v152 {
							(v252, v253, v254) = (v150, 0u32, splat64(0u64 as u64));
							'l26: loop {
								(v262, v263, v264) = (v252, 0u32, splat(0u32 as u32));
								'l30: loop {
									'b41: {
										v265 = any(&v262);
										if v265 {
											v277 = splat(if ((v263 < v141)) { u32::MAX } else { 0 });
											v278 = and_r(v262, v277);
											v279 = any(&v278);
											if v279 {
												v282 = i1bdddb32a3fcd9f2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v278, v132, v135, v263, v137, v139);
												v284 = splat(if ((v282 == v253)) { u32::MAX } else { 0 });
												v285 = and_r(v278, v284);
												v287 = bsl_r(v285, add_r(v264, splat(1u32 as u32)), v264);
												v288 = bic_r(v278, v151);
												v289 = any(&v288);
												if v289 {
													v292 = v263.wrapping_add(1u32);
													(v262, v263, v264) = (v288, v292, v287);
													continue 'l30;
												} else {
													v267 = v287;
													break 'b41;
												}
											} else {
												v267 = v264;
												break 'b41;
											}
										} else {
											v267 = v264;
											break 'b41;
										}
									}
									'b50: {
										v268 = bic_r(v252, v151);
										v270 = ceq_r(v267, splat(0u32 as u32));
										v271 = and_r(v268, v270);
										v272 = bic_r(v268, v271);
										v273 = bic_r(v272, v151);
										v274 = any(&v273);
										if v274 {
											v299 = (((v77.wrapping_add((((2u32.wrapping_add(v253) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v300 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v273, v63, v299);
											v301 = (words1(v267)[first(&v273) & 7] as u32);
											v302 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v273, v300, v301);
											v304 = ceq_r(v302, splat(4294967295u32 as u32));
											v305 = bic_r(v273, v304);
											v306 = bsl_r(v305, v302, splat(268435455u32 as u32));
											(v312, v313, v314, v315) = (v273, 0u32, v306, v254);
											'l49: loop {
												v316 = any(&v312);
												if v316 {
													v319 = splat(if ((v313 < v141)) { u32::MAX } else { 0 });
													v320 = and_r(v312, v319);
													v321 = any(&v320);
													if v321 {
														'b72: {
															v324 = i1bdddb32a3fcd9f2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v320, v132, v135, v313, v137, v139);
															v326 = splat(if ((v324 != v253)) { u32::MAX } else { 0 });
															v327 = and_r(v320, v326);
															v328 = bic_r(v320, v327);
															v329 = bic_r(v328, v151);
															v330 = any(&v329);
															if v330 {
																(((v135.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v313).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v314)[last(&v329)] as u32));
																v341 = cne_r(v314, splat(268435455u32 as u32));
																v342 = and_r(v329, v341);
																v344 = bsl_r(v342, add_r(v314, splat(1u32 as u32)), v314);
																v346 = bsl_w(v342, add64(v315, splat64(1u64 as u64)), v315);
																(v349, v350) = (v344, v346);
																break 'b72;
															} else {
																(v349, v350) = (v314, v315);
																break 'b72;
															}
														}
														v351 = bic_r(v320, v151);
														v352 = any(&v351);
														if v352 {
															v354 = v313.wrapping_add(1u32);
															(v312, v313, v314, v315) = (v351, v354, v349, v350);
															continue 'l49;
														} else {
															v309 = v350;
															break 'b50;
														}
													} else {
														v309 = v315;
														break 'b50;
													}
												} else {
													v309 = v315;
													break 'b50;
												}
											}
										} else {
											v309 = v254;
											break 'b50;
										}
									}
									v310 = any(&v268);
									if v310 {
										v357 = v253.wrapping_add(1u32);
										if v310 {
											if ((v357 < 8u32)) {
												(v252, v253, v254) = (v268, v357, v309);
												continue 'l26;
											} else {
												v256 = v309;
												break 'b27;
											}
										} else {
											v256 = v309;
											break 'b27;
										}
									} else {
										v256 = v309;
										break 'b27;
									}
								}
							}
						} else {
							v256 = splat64(0u64 as u64);
							break 'b27;
						}
					}
					v257 = bic_r(v150, v151);
					v258 = any(&v257);
					if v258 {
						v365 = v135.wrapping_add(344u64);
						v366 = (((v365 as u64)) as *const u64).read_unaligned();
						(((v365 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v366 as u64), v256))[last(&v257)] as u64));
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

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd383b76a7da07c2(cx: Cx) {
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
	i19ccb37b177b4252(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd57392b283eeafe(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdc9c04f2dfe10e8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v74: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v196: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v199: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	v4 = k;
	v33 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
	v34 = fla((cx.fp as u64).wrapping_add(12800), 88);
	{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(12808), 88);
	v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words1(iota(0)); stj_u64(v4, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(12816), 88);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
	{ let i = words1(iota(0)); stj_u64(v4, v40, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v42 = add64(v34, splat64(40u64 as u64));
	v43 = (cx.fp as u64).wrapping_add(20992);
	(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
	v46 = (cx.fp as u64).wrapping_add(21000);
	(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v48 = (cx.fp as u64).wrapping_add(21504);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v50 = (cx.fp as u64).wrapping_add(15616);
	core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), [(v50 as u64); 8], &v4, 16);
	v53 = add64(v34, splat64(56u64 as u64));
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	(((v46 as u64)) as *mut i64).write_unaligned(v37);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v57 = (cx.fp as u64).wrapping_add(16128);
	core::ptr::copy((v48 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 8], &v4, 16);
	v60 = fla((cx.fp as u64).wrapping_add(12872), 88);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(12880), 88);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(12884), 88);
	v65 = add64(a1, splat64(20u64 as u64));
	v66 = lda_u32(v65, v4);
	{ let i = words1(iota(0)); stj_u32(v4, v66, |j| (((cx.fp as u64).wrapping_add(12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v69, v70, v71) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v72 = any(&v69);
			if v72 {
				v82 = v70.wrapping_mul(128u32);
				v83 = lda_u32(v65, v69);
				v85 = clt_r(splat(v82 as u32), v83);
				v86 = and_r(v69, v85);
				v87 = any(&v86);
				if v87 {
					v91 = lda_u32(add64(a1, splat64(24u64 as u64)), v86);
					v93 = lda_u32(add64(a1, splat64(28u64 as u64)), v86);
					v95 = add_r(v91, mul_r(splat(v70 as u32), v93));
					v96 = lda_u32(v65, v86);
					v97 = sub_r(v96, splat(v82 as u32));
					v99 = clt_r(splat(128u32 as u32), v97);
					v100 = bic_r(v86, v99);
					v101 = bsl_r(v100, v97, splat(128u32 as u32));
					v104 = lda_u64(add64(v33, cat_w(v95, R([vdupq_n_u32(0); 1]))), v86);
					v108 = lda_u64(add64(v33, cat_w(add_r(v95, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					v109 = fla((cx.fp as u64).wrapping_add(18176), 16);
					v113 = lda_u64(add64(v33, cat_w(add_r(v95, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v113, |j| (((cx.fp as u64).wrapping_add(18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v115 = fla((cx.fp as u64).wrapping_add(18184), 16);
					v119 = lda_u64(add64(v33, cat_w(add_r(v95, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v119, |j| (((cx.fp as u64).wrapping_add(18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v121 = fla((cx.fp as u64).wrapping_add(18688), 16);
					v125 = lda_u64(add64(v33, cat_w(add_r(v95, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v125, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18696), 16);
					v131 = lda_u64(add64(v33, cat_w(add_r(v95, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v131, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = lda_u32(add64(v33, cat_w(add_r(v95, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					v139 = add64(v33, cat_w(add_r(v95, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
					v140 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					sta_u64(v139, v86, v140);
					v144 = add64(v33, cat_w(add_r(v95, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
					v145 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					sta_u32(v144, v86, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					v149 = lt64s(v104, v147);
					v150 = bic_r(v86, v149);
					v151 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, bsl_w(v150, v151, v104), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v154 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					v156 = lt64s(v154, v108);
					v157 = bic_r(v86, v156);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, bsl_w(v157, v158, v108), |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v161 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					v163 = lt64s(v161, v104);
					v164 = bic_r(v86, v163);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, bsl_w(v164, v165, v104), |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = fla((cx.fp as u64).wrapping_add(19456), 16);
					i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v86, v42, v109);
					v170 = fla((cx.fp as u64).wrapping_add(22528), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(22528), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19456), iota(0), 16), &v86, 16);
					v173 = fla((cx.fp as u64).wrapping_add(19968), 16);
					i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v86, v53, v121);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(22528), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19968), iota(0), 16), &v86, 16);
					v177 = and_r(v136, splat(65535u32 as u32));
					v178 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v86, add_r(v178, v177), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v181 = cat_w(v101, R([vdupq_n_u32(0); 1]));
					v182 = v108;
					v184 = sub64(v182, v104);
					v185 = { let w0 = l64(v184); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v189 = mul64(v181, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v185))), R([vdupq_n_u32(0); 1])));
					v190 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, add64(v190, v189), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v196 = bsl_r(v86, orr_r(v71, cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v71);
					if v87 {
						v199 = v70.wrapping_add(1u32);
						(v69, v70, v71) = (v86, v199, v196);
						continue 'l1;
					} else {
						v74 = v196;
						break 'b6;
					}
				} else {
					v74 = v71;
					break 'b6;
				}
			} else {
				v74 = v71;
				break 'b6;
			}
		}
		'b11: {
			v75 = fla((cx.fp as u64).wrapping_add(12824), 88);
			v76 = lda_u32(v65, v4);
			v78 = ceq_r(v76, splat(0u32 as u32));
			v79 = bic_r(v4, v78);
			v80 = any(&v79);
			if v80 {
				v202 = ibbc488da1248e81d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v79, a0, a1, splat(0u32 as u32));
				v203 = bsl_w(v79, v202, splat64((0i64 as i64) as u64));
				v206 = v203;
				break 'b11;
			} else {
				v206 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words1(iota(0)); stj_u64(v4, v206, |j| (((cx.fp as u64).wrapping_add(12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v208 = fla((cx.fp as u64).wrapping_add(12832), 88);
			v209 = lda_u32(v65, v4);
			v211 = ceq_r(v209, splat(0u32 as u32));
			v212 = bic_r(v4, v211);
			v213 = any(&v212);
			if v213 {
				v215 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
				v216 = lda_u32(v65, v212);
				v218 = ibbc488da1248e81d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v212, a0, a1, sub_r(v216, splat(1u32 as u32)));
				v219 = lda_u32(v65, v212);
				v220 = iecaa55c08abd065e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v212, v215, v218, v219);
				v221 = bsl_w(v212, v220, splat64((0i64 as i64) as u64));
				v224 = v221;
				break 'b14;
			} else {
				v224 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v4, v224, |j| (((cx.fp as u64).wrapping_add(12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v227 = add64(v33, cat_w(a2, R([vdupq_n_u32(0); 1])));
		v228 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
		sta_u64(v227, v4, v228);
		v232 = add64(v33, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v233 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
		sta_u64(v232, v4, v233);
		v237 = add64(v33, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v238 = fla((cx.fp as u64).wrapping_add(12840), 88);
		v239 = ld_u64(((cx.fp as u64).wrapping_add(12840)) as *const u8, iota(0), 88);
		sta_u64(v237, v4, v239);
		v243 = add64(v33, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v244 = fla((cx.fp as u64).wrapping_add(12848), 88);
		v245 = ld_u64(((cx.fp as u64).wrapping_add(12848)) as *const u8, iota(0), 88);
		sta_u64(v243, v4, v245);
		v249 = add64(v33, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v250 = fla((cx.fp as u64).wrapping_add(12856), 88);
		v251 = ld_u64(((cx.fp as u64).wrapping_add(12856)) as *const u8, iota(0), 88);
		sta_u64(v249, v4, v251);
		v255 = add64(v33, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v256 = fla((cx.fp as u64).wrapping_add(12864), 88);
		v257 = ld_u64(((cx.fp as u64).wrapping_add(12864)) as *const u8, iota(0), 88);
		sta_u64(v255, v4, v257);
		v261 = add64(v33, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
		v262 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
		sta_u64(v261, v4, v262);
		v266 = add64(v33, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
		v267 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
		sta_u32(v266, v4, v267);
		v271 = add64(v33, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
		v272 = ld_u32(((cx.fp as u64).wrapping_add(12884)) as *const u8, iota(0), 88);
		sta_u32(v271, v4, v272);
		v276 = add64(v33, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
		v277 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
		sta_u64(v276, v4, v277);
		v281 = add64(v33, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
		v282 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
		sta_u64(v281, v4, v282);
		v286 = add64(v33, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
		v287 = ld_u64(((cx.fp as u64).wrapping_add(12832)) as *const u8, iota(0), 88);
		sta_u64(v286, v4, v287);
		v291 = add64(v33, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v292 = v74;
		v293 = bic_r(v4, v292);
		sta_u32(v291, v4, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `scan_gather`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice27ae3c433f6839(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ia48a00b1911eeab3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((cx.fp as u64).wrapping_add(3840), 8);
					icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v69, a6, a7, a8);
					v72 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let i = words1(v85); stj_u32(v81, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = iea0e521bc70ab09d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e62389eb2b8cb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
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
		return ;
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice81817f7d6ac388(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i72bc45ae36d16264(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

