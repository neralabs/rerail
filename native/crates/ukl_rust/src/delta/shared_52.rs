//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ic_get`, called.
pub(super) unsafe extern "C" fn i9d95321c1ed2d317(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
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
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: u64;
	let mut v293: R<4>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<4>;
	let mut v305: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v326: R<4>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<4>;
	let mut v338: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v373: R<4>;
	let mut v377: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: u64;
	let mut v413: R<4>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v421: R<4>;
	let mut v425: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v446: R<4>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v454: R<4>;
	let mut v458: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v469: R<4>;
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
						v59 = if2266261b7333192(cx, fp.wrapping_add(4096), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3]);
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
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 2]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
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
											v174 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v175 = i7093bf105616a5fd(cx, fp.wrapping_add(4096), v169[0], v169[1], a0[0], a0[1], a0[2], a0[3], v174[0], v174[1]);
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
								v126 = if2266261b7333192(cx, fp.wrapping_add(4096), v125[0], v125[1], a0[0], a0[1], a0[2], a0[3]);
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
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 2]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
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
										v202 = if2266261b7333192(cx, fp.wrapping_add(4096), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3]);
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
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 2]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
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
								v241 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v244 = mul64(v241, cat_w((lo::<2, 4>(v240)), R([vdupq_n_u32(0); 2])));
								v245 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v249 = shl64(mul64(v245, sar64(v240, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v253 = add64(v42, add64(v249, shr64(v244, (16u64 as u32) % 64)));
								v255 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v256 = add64(v253, v255);
								v259 = bsl_w(v187, add64(v256, v238), v116);
								v260 = orr_r(v115, v187);
								(v197, v198) = (v260, v259);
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
								v263 = ceq_r(v36, splat(4u32 as u32));
								v264 = and_r(v199, v263);
								v265 = any(&v264);
								if v265 {
									v268 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v264[0], v264[1], a0[0], a0[1], a0[2], a0[3]);
									v269 = v268;
									v270 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) };
									v272 = lda_u32(add64(a0, splat64(16u64 as u64)), v264);
									v273 = cat_w(v272, R([vdupq_n_u32(0); 2]));
									v274 = cat_w(v38, R([vdupq_n_u32(0); 2]));
									v279 = mul64(add64(shr64(add64(mul64(v273, v274), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v280 = v269;
									v281 = cat_w(v270, R([vdupq_n_u32(0); 2]));
									v282 = mul64(v281, v274);
									v284 = ceq_r(v38, splat(0u32 as u32));
									v285 = bic_r(v264, v284);
									v287 = cge_r(v38, splat(64u32 as u32));
									v288 = bic_r(v285, v287);
									v289 = (!0u64);
									v293 = bsl_w(v285, bsl_w(v288, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v274), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v295 = lo::<2, 4>(shr64(v282, (6u64 as u32) % 64));
									v297 = lo::<2, 4>(and_r(v282, splat64(63u64 as u64)));
									v298 = mul_r(splat(8u32 as u32), v295);
									v301 = lda_u64_o(add64(v280, cat_w(v298, R([vdupq_n_u32(0); 2]))), v264);
									v305 = lda_u64_o(add64(v280, cat_w(add_r(v298, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
									v307 = shrv64(v301, and_r(lo::<2, 4>(cat_w(v297, R([vdupq_n_u32(0); 2]))), splat(63)));
									v308 = shl64(v305, (1u64 as u32) % 64);
									v313 = and_r(orr_r(v307, shlv64(v308, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v297), R([vdupq_n_u32(0); 2]))), splat(63)))), v293);
									v314 = cat_w(v40, R([vdupq_n_u32(0); 2]));
									v316 = add64(v279, mul64(v281, v314));
									v318 = ceq_r(v40, splat(0u32 as u32));
									v319 = bic_r(v264, v318);
									v321 = cge_r(v40, splat(64u32 as u32));
									v322 = bic_r(v319, v321);
									v326 = bsl_w(v319, bsl_w(v322, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v314), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v328 = lo::<2, 4>(shr64(v316, (6u64 as u32) % 64));
									v330 = lo::<2, 4>(and_r(v316, splat64(63u64 as u64)));
									v331 = mul_r(splat(8u32 as u32), v328);
									v334 = lda_u64_o(add64(v280, cat_w(v331, R([vdupq_n_u32(0); 2]))), v264);
									v338 = lda_u64_o(add64(v280, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
									v340 = shrv64(v334, and_r(lo::<2, 4>(cat_w(v330, R([vdupq_n_u32(0); 2]))), splat(63)));
									v341 = shl64(v338, (1u64 as u32) % 64);
									v346 = and_r(orr_r(v340, shlv64(v341, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v330), R([vdupq_n_u32(0); 2]))), splat(63)))), v326);
									v348 = lo::<2, 4>(and_r(v346, splat64(127u64 as u64)));
									v349 = if2266261b7333192(cx, fp.wrapping_add(4096), v264[0], v264[1], a0[0], a0[1], a0[2], a0[3]);
									v350 = shr64(v346, (7u64 as u32) % 64);
									v352 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
									v353 = cat_w(v348, R([vdupq_n_u32(0); 2]));
									v355 = add64(v350, mul64(v352, v353));
									v357 = ceq_r(v348, splat(0u32 as u32));
									v358 = bic_r(v264, v357);
									v360 = cge_r(v348, splat(64u32 as u32));
									v361 = bic_r(v358, v360);
									v365 = bsl_w(v358, bsl_w(v361, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v353), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v367 = lo::<2, 4>(shr64(v355, (6u64 as u32) % 64));
									v369 = lo::<2, 4>(and_r(v355, splat64(63u64 as u64)));
									v370 = mul_r(splat(8u32 as u32), v367);
									v373 = lda_u64_o(add64(v349, cat_w(v370, R([vdupq_n_u32(0); 2]))), v264);
									v377 = lda_u64_o(add64(v349, cat_w(add_r(v370, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
									v379 = shrv64(v373, and_r(lo::<2, 4>(cat_w(v369, R([vdupq_n_u32(0); 2]))), splat(63)));
									v380 = shl64(v377, (1u64 as u32) % 64);
									v385 = and_r(orr_r(v379, shlv64(v380, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v369), R([vdupq_n_u32(0); 2]))), splat(63)))), v365);
									v387 = add64(v42, v313);
									v390 = bsl_w(v264, add64(v387, v385), v198);
									v391 = orr_r(v197, v264);
									(v394, v395) = (v391, v390);
									break 'b32;
								} else {
									(v394, v395) = (v197, v198);
									break 'b32;
								}
							}
							v396 = bic_r(v199, v394);
							v397 = any(&v396);
							if v397 {
								v399 = if2266261b7333192(cx, fp.wrapping_add(4096), v396[0], v396[1], a0[0], a0[1], a0[2], a0[3]);
								v400 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v401 = cat_w(v40, R([vdupq_n_u32(0); 2]));
								v402 = mul64(v400, v401);
								v404 = ceq_r(v40, splat(0u32 as u32));
								v405 = bic_r(v396, v404);
								v407 = cge_r(v40, splat(64u32 as u32));
								v408 = bic_r(v405, v407);
								v409 = (!0u64);
								v413 = bsl_w(v405, bsl_w(v408, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v401), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v415 = lo::<2, 4>(shr64(v402, (6u64 as u32) % 64));
								v417 = lo::<2, 4>(and_r(v402, splat64(63u64 as u64)));
								v418 = mul_r(splat(8u32 as u32), v415);
								v421 = lda_u64_o(add64(v399, cat_w(v418, R([vdupq_n_u32(0); 2]))), v396);
								v425 = lda_u64_o(add64(v399, cat_w(add_r(v418, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v396);
								v427 = shrv64(v421, and_r(lo::<2, 4>(cat_w(v417, R([vdupq_n_u32(0); 2]))), splat(63)));
								v428 = shl64(v425, (1u64 as u32) % 64);
								v433 = and_r(orr_r(v427, shlv64(v428, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v417), R([vdupq_n_u32(0); 2]))), splat(63)))), v413);
								v434 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v396[0], v396[1], a0[0], a0[1], a0[2], a0[3]);
								v435 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v436 = mul64(v433, v435);
								v438 = ceq_r(v38, splat(0u32 as u32));
								v439 = bic_r(v396, v438);
								v441 = cge_r(v38, splat(64u32 as u32));
								v442 = bic_r(v439, v441);
								v446 = bsl_w(v439, bsl_w(v442, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v435), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v448 = lo::<2, 4>(shr64(v436, (6u64 as u32) % 64));
								v450 = lo::<2, 4>(and_r(v436, splat64(63u64 as u64)));
								v451 = mul_r(splat(8u32 as u32), v448);
								v454 = lda_u64_o(add64(v434, cat_w(v451, R([vdupq_n_u32(0); 2]))), v396);
								v458 = lda_u64_o(add64(v434, cat_w(add_r(v451, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v396);
								v460 = shrv64(v454, and_r(lo::<2, 4>(cat_w(v450, R([vdupq_n_u32(0); 2]))), splat(63)));
								v461 = shl64(v458, (1u64 as u32) % 64);
								v469 = bsl_w(v396, add64(v42, and_r(orr_r(v460, shlv64(v461, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v450), R([vdupq_n_u32(0); 2]))), splat(63)))), v446)), v395);
								v51 = v469;
								break 'b5;
							} else {
								v51 = v395;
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
			v49 = i7780d2e64be53af2(cx, fp.wrapping_add(0), v17[0], v17[1], v29, a1[0], a1[1]);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `enc_join`, called.
pub(super) unsafe extern "C" fn i9dd0d55ba7b49073(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v35: R<4>;
	let mut v36: i64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<4>;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v133: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v159: u64;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v181: R<4>;
	let mut v185: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v188: u32;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v210: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	v4 = k;
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v54 = add64(a1, splat64(20u64 as u64));
	v55 = lda_u32(v54, v4);
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = lda_u32(v54, v57);
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = lda_u32(add64(a1, splat64(24u64 as u64)), v83);
					v90 = lda_u32(add64(a1, splat64(28u64 as u64)), v83);
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = lda_u32(v54, v83);
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 2]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 16);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					stj_u64(v83, v110, |j| (((fp as u64).wrapping_add(18432)).wrapping_add(j as u64 * 16)) as *mut u8);
					v112 = fla((fp as u64).wrapping_add(18440), 16);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					stj_u64(v83, v116, |j| (((fp as u64).wrapping_add(18440)).wrapping_add(j as u64 * 16)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(18944), 16);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					stj_u64(v83, v122, |j| (((fp as u64).wrapping_add(18944)).wrapping_add(j as u64 * 16)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(18952), 16);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					stj_u64(v83, v128, |j| (((fp as u64).wrapping_add(18952)).wrapping_add(j as u64 * 16)) as *mut u8);
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 16);
					v158 = (fp as u64).wrapping_add(19712);
					v159 = (fp as u64).wrapping_add(23040);
					i3b116fd83e9155d1(cx, fp.wrapping_add(21504), v83[0], v83[1], v38[0], v38[1], v38[2], v38[3], v106[0], v106[1], v106[2], v106[3], v158.wrapping_sub(v159));
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(19712), iota(0), 16), &v83, 16);
					v163 = fla((fp as u64).wrapping_add(20224), 16);
					v164 = (fp as u64).wrapping_add(20224);
					i6fdb0fd0c743fd11(cx, fp.wrapping_add(21504), v83[0], v83[1], v48[0], v48[1], v48[2], v48[3], v118[0], v118[1], v118[2], v118[3], v164.wrapping_sub(v159));
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(20224), iota(0), 16), &v83, 16);
					v170 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v171 = cat_w(v98, R([vdupq_n_u32(0); 2]));
					v172 = v105;
					v174 = sub64(v172, v101);
					v175 = { let w0 = l64(v174); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
					v181 = bsl_w(v83, add64(v59, mul64(v171, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v175))), R([vdupq_n_u32(0); 2])))), v59);
					v185 = bsl_r(v83, orr_r(v64, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32))), v64);
					if v84 {
						v188 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v188, v181, v170, v146, v151, v156, v185);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v181, v170, v156, v185);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = lda_u32(v54, v4);
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v191 = { let c0: R<2> = splat(0u32 as u32); i8bde7405b746c468(cx, fp.wrapping_add(21504), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
				v192 = bsl_w(v76, v191, splat64((0i64 as i64) as u64));
				v195 = v192;
				break 'b11;
			} else {
				v195 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v196 = lda_u32(v54, v4);
			v198 = ceq_r(v196, splat(0u32 as u32));
			v199 = bic_r(v4, v198);
			v200 = any(&v199);
			if v200 {
				v202 = lda_u32(v54, v199);
				v204 = { let c0: R<2> = sub_r(v202, splat(1u32 as u32)); i8bde7405b746c468(cx, fp.wrapping_add(21504), v199[0], v199[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
				v205 = lda_u32(v54, v199);
				v206 = i4f00863c0854aac3(cx, fp.wrapping_add(21504), v199[0], v199[1], v195[0], v195[1], v195[2], v195[3], v204[0], v204[1], v204[2], v204[3], v205[0], v205[1]);
				v207 = bsl_w(v199, v206, splat64((0i64 as i64) as u64));
				v210 = v207;
				break 'b14;
			} else {
				v210 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 2]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v68);
		v220 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v221 = fla((fp as u64).wrapping_add(13096), 88);
		v222 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v220, v4, v222);
		v226 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v227 = fla((fp as u64).wrapping_add(13104), 88);
		v228 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v226, v4, v228);
		v232 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v233 = fla((fp as u64).wrapping_add(13112), 88);
		v234 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v232, v4, v234);
		v238 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v239 = fla((fp as u64).wrapping_add(13120), 88);
		v240 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v238, v4, v240);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v195);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v210);
		v268 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v269 = v72;
		v270 = bic_r(v4, v269);
		sta_u32_o(v268, v4, bsl_r(v270, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `consolidate_seal_items_inner`, called.
pub(super) unsafe extern "C" fn i9e1f0b7ef2a61239(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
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
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_open_items`'s chunk of every lane.
pub(super) unsafe fn i9e8b2ac2371c4d5b(cx: Cx) {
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
	i211c3a80a2c2a700(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i9ea6044765027e9b(cx: Cx) {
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
	i60c91d92d89f42c5(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `delta_key_col`, called.
pub(super) unsafe extern "C" fn i9eaada7e1fd6d192(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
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
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe extern "C" fn i9f17151c26121a99(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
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
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v5[0], v5[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v55);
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
					i0cabbe0a0052c585(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v63, v66, true, v109.wrapping_sub(v110));
					v114 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v115 = v63.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v116);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(59904);
					i155a4e818b410361(cx, fp.wrapping_add(56832), v105[0], v105[1], v117, v114, v118.wrapping_sub(v119));
					v122 = (((v115 as u64)) as *const u32).read_unaligned();
					v123 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v122);
					v125 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v126 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v125);
					v127 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v118 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
					v129 = (((v127 as u64)) as *const u64).read_unaligned();
					v131 = (((v129.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = (fp as u64).wrapping_add(38144);
					v133 = (fp as u64).wrapping_add(70656);
					if2c714872097bb09(cx, fp.wrapping_add(56832), v105[0], v105[1], v126, v109, v131, v132.wrapping_sub(v133));
					v136 = (fp as u64).wrapping_add(44800);
					v137 = (fp as u64).wrapping_add(89088);
					i76eea17c1a7cd0cd(cx, fp.wrapping_add(56832), v105[0], v105[1], v109, v118, v123, v132, v136.wrapping_sub(v137));
					i221e4fae8adcb43d(cx, fp.wrapping_add(56832), v105[0], v105[1], v136, v123, v74);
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

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i9f5028923452c466(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v46[0], v46[1], v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i01cb46412d3f191d(cx, fp.wrapping_add(0), v1[0], v1[1], v10, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wv_xprobe`, called.
pub(super) unsafe extern "C" fn i9f6eba39ae8f3926(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: bool;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	(v17, v18, v19, v20, v21, v22, v23) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v24 = any(&v17);
			if v24 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v17);
				v42 = lda_u32(add64(v38, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v17);
				v43 = clt_r(splat(v18 as u32), v42);
				v46 = and_r(v43, clt_r(v19, splat(2u32 as u32)));
				v47 = and_r(v17, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = { let c0: R<2> = splat(v18 as u32); i5d2fa4280fb0cc1e(cx, fp.wrapping_add(46592), v47[0], v47[1], v52[0], v52[1], v52[2], v52[3], a3[0], a3[1], c0[0], c0[1]) };
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i483152bab6bddab3(cx, fp.wrapping_add(46592), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v18);
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 2])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v19, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v20);
									v85 = i23d57574a94f5848(cx, fp.wrapping_add(46592), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v18);
									v86 = bsl_w(v73, v85, v21);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v20, v21);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v22);
									v94 = i23d57574a94f5848(cx, fp.wrapping_add(46592), v74[0], v74[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v18);
									v95 = bsl_w(v74, v94, v23);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v22, v23);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v19, splat(1u32 as u32)), v19);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v19, v20, v21, v22, v23);
							break 'b17;
						}
					}
					if v48 {
						v103 = v18.wrapping_add(1u32);
						(v17, v18, v19, v20, v21, v22, v23) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v26, v27, v28, v29, v30) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
					break 'b6;
				}
			} else {
				(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
				break 'b6;
			}
		}
		'b12: {
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				v106 = (fp as u64).wrapping_add(11264);
				v107 = (fp as u64).wrapping_add(64512);
				i5530031b11d6037d(cx, fp.wrapping_add(46592), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v106.wrapping_sub(v107));
				break 'b12;
			} else {
				v111 = (fp as u64).wrapping_add(11264);
				v112 = (fp as u64).wrapping_add(64512);
				i36ab32d4124624fa(cx, fp.wrapping_add(46592), v2[0], v2[1], v31, a4[0], a4[1], v111.wrapping_sub(v112));
				break 'b12;
			}
		}
		v116 = fla((fp as u64).wrapping_add(11568), 368);
		stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 368)) as *mut u8);
		v118 = fla((fp as u64).wrapping_add(11544), 368);
		v119 = cat_w(v27, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v119, shl64(cat_w(v28, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 368)) as *mut u8);
		v124 = fla((fp as u64).wrapping_add(11528), 368);
		stj_u64(v2, v29, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 368)) as *mut u8);
		v126 = fla((fp as u64).wrapping_add(11536), 368);
		stj_u64(v2, v30, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 368)) as *mut u8);
		v128 = fla((fp as u64).wrapping_add(11264), 368);
		v129 = fla((fp as u64).wrapping_add(34816), 368);
		cpyb((fp as u64).wrapping_add(34816).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i9f8ea8c8ee576d66(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v26: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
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
			ife57c07d947a6150(cx, fp.wrapping_add(32768), v0[0], v0[1], a0, v13, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v24 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(32768), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3]);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(2u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v35[0], v35[1], a0, c0[0], c0[1], v29[0], v29[1], c1[0], c1[1]) };
							v40 = eq64(v39, a3);
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(3u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v42[0], v42[1], a0, c0[0], c0[1], v29[0], v29[1], c1[0], c1[1]) };
								v48 = bsl_r(v42, eq64(v46, a4), v40);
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
							v57 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(32768), v35[0], v35[1], v17[0], v17[1], v17[2], v17[3]);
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

/// `consolidate_sort_items_inner`, called.
pub(super) unsafe extern "C" fn i9fb824021728056b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = ia80aa25ed72ffbab(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_compare`, called.
pub(super) unsafe extern "C" fn i9fbec71eb13966a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn ia0078430b1838a38(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn ia00d42e7bb155a22(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = ia6fe039ff9eeefd2(cx, fp.wrapping_add(0), v2[0], v2[1], v9, a1[0], a1[1]);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn ia07f5a77230c2271(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `cand_key`, called.
pub(super) unsafe extern "C" fn ia09d3091aaa92772(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<4>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v38 = add64(v35, splat64(a5.wrapping_sub(v36) as u64));
		v8 = 0u32;
		v12 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i19c6a74f3254a158(cx, fp.wrapping_add(8192), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i9ab2d894654939ab(cx, fp.wrapping_add(8192), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3, v23[0], v23[1], a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `merge_place_items`'s chunk of every lane.
pub(super) unsafe fn ia0aa17dbee1c6aee(cx: Cx) {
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
	i51a49d6b80fb98b1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn ia0b29f73ca928987(cx: Cx) {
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
	i3a68aea2855b8d00(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_tape_start`, called.
pub(super) unsafe extern "C" fn ia0de7d2cbb56467d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i86de7c62a1e19df2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i45f968dd1e14ac9b(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn ia112bd4f39d41075(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v32: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v42: u32;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v43: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v9);
			'l3: loop {
				'b9: {
					v15 = (fp as u64).wrapping_add(8960);
					v16 = (fp as u64).wrapping_add(20992);
					i494f3c76fea64db8(cx, fp.wrapping_add(12288), v0[0], v0[1], a0, v12, v15.wrapping_sub(v16));
					v19 = fla((fp as u64).wrapping_add(8960), 80);
					v20 = (l64(v19)[first(&v0) & 7] as u64);
					core::ptr::copy((v20 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v23 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v25 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v23)) {
						'b10: {
							if ((a2 < v25)) {
								v42 = v12;
								break 'b10;
							} else {
								v42 = 4294967295u32;
								break 'b10;
							}
						}
						v43 = orr_r(v13, v0);
						(v45, v46, v47) = (v43, v12, v42);
						break 'b9;
					} else {
						(v45, v46, v47) = (v13, v27, v14);
						break 'b9;
					}
				}
				v48 = bic_r(v0, v45);
				v49 = any(&v48);
				if v49 {
					if ((v46 != 4294967295u32)) {
						(v12, v13, v14) = (v46, v45, v47);
						continue 'l3;
					} else {
						(v30, v31) = (v45, v47);
						break 'b4;
					}
				} else {
					(v30, v31) = (v45, v47);
					break 'b4;
				}
			}
		} else {
			(v30, v31) = (v4, v9);
			break 'b4;
		}
	}
	v32 = bic_r(v0, v30);
	return (if any(&v32) { 4294967295u32 } else { v31 });
}

/// `clif_bloom_may`, called.
pub(super) unsafe extern "C" fn ia1441a13813f63cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v50: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v50 = 1u32;
			break 'b3;
		} else {
			v25 = (a2.wrapping_shr(32u64 as u32) as u32);
			v28 = (v25 & v17.wrapping_add(((18446744073709551615u64 as u32))));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v43 = (((a0.wrapping_add(((v38.wrapping_add(v28.wrapping_shl(3u32 as u32)) as u64))) as u64)) as *const u64).read_unaligned();
			v44 = { let c0: R<2> = splat(a1 as u32); ic81de26e7d7000fc(cx, fp.wrapping_add(7680), v4[0], v4[1], a0, c0[0], c0[1], a2) };
			if ((((((((v43 & v44)) == v44)) as i32)) != (0i64 as i32))) {
				v50 = 1u32;
				break 'b3;
			} else {
				v50 = 0u32;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `consolidate_places_items_inner`, called.
pub(super) unsafe extern "C" fn ia16f27ebd3a0c6c4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i24b6ac7ae340bec8(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `merge_enckeys`'s chunk of every lane.
pub(super) unsafe fn ia18bf13a4fe4158b(cx: Cx) {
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
	i61bce84d94f6850c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_claimant`, called.
pub(super) unsafe extern "C" fn ia1ab13b762db96e3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u32, a10: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = { let c0: R<4> = splat64(a1 as u64); i7eb7e211d8525423(cx, fp.wrapping_add(10752), v33[0], v33[1], c0[0], c0[1], c0[2], c0[3], a4, a6, a8[0], a8[1], a9) };
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = ibabb753c96cf243a(cx, fp.wrapping_add(10752), v44[0], v44[1], a1, v54[0], v54[1], a9);
			v56 = id9820ac68ecd37ce(cx, fp.wrapping_add(10752), v44[0], v44[1], a1, a4, a6, a8[0], a8[1], a9, a10);
			v57 = if9adffafc8b970ef(cx, fp.wrapping_add(10752), v44[0], v44[1], a0, a1, a2, a3, a4, a5, a6, a7, a8[0], a8[1], v55[0], v55[1], v56[0], v56[1], a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ldg_u32_o(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `probe_may`, called.
pub(super) unsafe extern "C" fn ia209bc127851614c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v97: u32;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<2>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = ifb64803d849ff25c(cx, fp.wrapping_add(4096), v8[0], v8[1], a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4096), v88[0], v88[1], a0, 0u32);
								v119 = a0.wrapping_add(304u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4096), v88[0], v88[1], a0, v134);
													v137 = ica033577463d1101(cx, fp.wrapping_add(4096), v88[0], v88[1], 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = ica033577463d1101(cx, fp.wrapping_add(4096), v88[0], v88[1], 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = if8af43e2f46016c2(cx, fp.wrapping_add(4096), v88[0], v88[1], 0u64, 0u32, ((v126 as u64)));
							v130 = ia1441a13813f63cc(cx, fp.wrapping_add(4096), v88[0], v88[1], v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

