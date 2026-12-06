//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ic_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b4bcaf35c5c8c4a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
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
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u64;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v326: R<2>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: u64;
	let mut v413: R<2>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v421: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v469: R<2>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 15] as u64);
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
						v59 = iec448a3eff235e95(cx, fp.wrapping_add(4096), v55, a0);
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
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 1]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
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
											v174 = R([{ let r = 0usize; vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1)) }]);
											v175 = i53d33822cdcf29e0(cx, fp.wrapping_add(4096), v169, a0, v174);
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
								v126 = iec448a3eff235e95(cx, fp.wrapping_add(4096), v125, a0);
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
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 1]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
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
										v202 = iec448a3eff235e95(cx, fp.wrapping_add(4096), v193, a0);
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
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 1]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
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
								v241 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v244 = mul64(v241, cat_w((lo::<1, 2>(v240)), R([vdupq_n_u32(0); 1])));
								v245 = cat_w(a1, R([vdupq_n_u32(0); 1]));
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
									v268 = i965049c8eaf379b5(cx, fp.wrapping_add(4096), v264, a0);
									v269 = v268;
									v270 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))) }]);
									v272 = lda_u32(add64(a0, splat64(16u64 as u64)), v264);
									v273 = cat_w(v272, R([vdupq_n_u32(0); 1]));
									v274 = cat_w(v38, R([vdupq_n_u32(0); 1]));
									v279 = mul64(add64(shr64(add64(mul64(v273, v274), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v280 = v269;
									v281 = cat_w(v270, R([vdupq_n_u32(0); 1]));
									v282 = mul64(v281, v274);
									v284 = ceq_r(v38, splat(0u32 as u32));
									v285 = bic_r(v264, v284);
									v287 = cge_r(v38, splat(64u32 as u32));
									v288 = bic_r(v285, v287);
									v289 = (!0u64);
									v293 = bsl_w(v285, bsl_w(v288, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v274), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v295 = lo::<1, 2>(shr64(v282, (6u64 as u32) % 64));
									v297 = lo::<1, 2>(and_r(v282, splat64(63u64 as u64)));
									v298 = mul_r(splat(8u32 as u32), v295);
									v301 = lda_u64_o(add64(v280, cat_w(v298, R([vdupq_n_u32(0); 1]))), v264);
									v305 = lda_u64_o(add64(v280, cat_w(add_r(v298, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
									v307 = shrv64(v301, and_r(lo::<1, 2>(cat_w(v297, R([vdupq_n_u32(0); 1]))), splat(63)));
									v308 = shl64(v305, (1u64 as u32) % 64);
									v313 = and_r(orr_r(v307, shlv64(v308, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v297), R([vdupq_n_u32(0); 1]))), splat(63)))), v293);
									v314 = cat_w(v40, R([vdupq_n_u32(0); 1]));
									v316 = add64(v279, mul64(v281, v314));
									v318 = ceq_r(v40, splat(0u32 as u32));
									v319 = bic_r(v264, v318);
									v321 = cge_r(v40, splat(64u32 as u32));
									v322 = bic_r(v319, v321);
									v326 = bsl_w(v319, bsl_w(v322, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v314), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v328 = lo::<1, 2>(shr64(v316, (6u64 as u32) % 64));
									v330 = lo::<1, 2>(and_r(v316, splat64(63u64 as u64)));
									v331 = mul_r(splat(8u32 as u32), v328);
									v334 = lda_u64_o(add64(v280, cat_w(v331, R([vdupq_n_u32(0); 1]))), v264);
									v338 = lda_u64_o(add64(v280, cat_w(add_r(v331, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
									v340 = shrv64(v334, and_r(lo::<1, 2>(cat_w(v330, R([vdupq_n_u32(0); 1]))), splat(63)));
									v341 = shl64(v338, (1u64 as u32) % 64);
									v346 = and_r(orr_r(v340, shlv64(v341, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v330), R([vdupq_n_u32(0); 1]))), splat(63)))), v326);
									v348 = lo::<1, 2>(and_r(v346, splat64(127u64 as u64)));
									v349 = iec448a3eff235e95(cx, fp.wrapping_add(4096), v264, a0);
									v350 = shr64(v346, (7u64 as u32) % 64);
									v352 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
									v353 = cat_w(v348, R([vdupq_n_u32(0); 1]));
									v355 = add64(v350, mul64(v352, v353));
									v357 = ceq_r(v348, splat(0u32 as u32));
									v358 = bic_r(v264, v357);
									v360 = cge_r(v348, splat(64u32 as u32));
									v361 = bic_r(v358, v360);
									v365 = bsl_w(v358, bsl_w(v361, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v353), splat(63))), splat64(1u64 as u64)), splat64(v289 as u64)), splat64(0u64 as u64));
									v367 = lo::<1, 2>(shr64(v355, (6u64 as u32) % 64));
									v369 = lo::<1, 2>(and_r(v355, splat64(63u64 as u64)));
									v370 = mul_r(splat(8u32 as u32), v367);
									v373 = lda_u64_o(add64(v349, cat_w(v370, R([vdupq_n_u32(0); 1]))), v264);
									v377 = lda_u64_o(add64(v349, cat_w(add_r(v370, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
									v379 = shrv64(v373, and_r(lo::<1, 2>(cat_w(v369, R([vdupq_n_u32(0); 1]))), splat(63)));
									v380 = shl64(v377, (1u64 as u32) % 64);
									v385 = and_r(orr_r(v379, shlv64(v380, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v369), R([vdupq_n_u32(0); 1]))), splat(63)))), v365);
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
								v399 = iec448a3eff235e95(cx, fp.wrapping_add(4096), v396, a0);
								v400 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v401 = cat_w(v40, R([vdupq_n_u32(0); 1]));
								v402 = mul64(v400, v401);
								v404 = ceq_r(v40, splat(0u32 as u32));
								v405 = bic_r(v396, v404);
								v407 = cge_r(v40, splat(64u32 as u32));
								v408 = bic_r(v405, v407);
								v409 = (!0u64);
								v413 = bsl_w(v405, bsl_w(v408, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v401), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v415 = lo::<1, 2>(shr64(v402, (6u64 as u32) % 64));
								v417 = lo::<1, 2>(and_r(v402, splat64(63u64 as u64)));
								v418 = mul_r(splat(8u32 as u32), v415);
								v421 = lda_u64_o(add64(v399, cat_w(v418, R([vdupq_n_u32(0); 1]))), v396);
								v425 = lda_u64_o(add64(v399, cat_w(add_r(v418, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
								v427 = shrv64(v421, and_r(lo::<1, 2>(cat_w(v417, R([vdupq_n_u32(0); 1]))), splat(63)));
								v428 = shl64(v425, (1u64 as u32) % 64);
								v433 = and_r(orr_r(v427, shlv64(v428, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v417), R([vdupq_n_u32(0); 1]))), splat(63)))), v413);
								v434 = i965049c8eaf379b5(cx, fp.wrapping_add(4096), v396, a0);
								v435 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v436 = mul64(v433, v435);
								v438 = ceq_r(v38, splat(0u32 as u32));
								v439 = bic_r(v396, v438);
								v441 = cge_r(v38, splat(64u32 as u32));
								v442 = bic_r(v439, v441);
								v446 = bsl_w(v439, bsl_w(v442, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v435), splat(63))), splat64(1u64 as u64)), splat64(v409 as u64)), splat64(0u64 as u64));
								v448 = lo::<1, 2>(shr64(v436, (6u64 as u32) % 64));
								v450 = lo::<1, 2>(and_r(v436, splat64(63u64 as u64)));
								v451 = mul_r(splat(8u32 as u32), v448);
								v454 = lda_u64_o(add64(v434, cat_w(v451, R([vdupq_n_u32(0); 1]))), v396);
								v458 = lda_u64_o(add64(v434, cat_w(add_r(v451, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
								v460 = shrv64(v454, and_r(lo::<1, 2>(cat_w(v450, R([vdupq_n_u32(0); 1]))), splat(63)));
								v461 = shl64(v458, (1u64 as u32) % 64);
								v469 = bsl_w(v396, add64(v42, and_r(orr_r(v460, shlv64(v461, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v450), R([vdupq_n_u32(0); 1]))), splat(63)))), v446)), v395);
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
			v49 = ia3d703921c6b9988(cx, fp.wrapping_add(0), v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b7d9a0d33e2cb15(cx: Cx) {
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
	iff3b0ce64846c281(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c0652cea3b95678(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i5e3528aeb7ce5ecc(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c31994be19a882c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v49: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v68: R<1>;
	let mut v72: bool;
	let mut v129: R<1>;
	let mut v74: u32;
	let mut v84: R<1>;
	let mut v86: u64;
	let mut v87: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v100: u32;
	let mut v120: R<1>;
	let mut v127: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla((fp as u64).wrapping_add(8192), 368);
	v24 = fla((fp as u64).wrapping_add(39680), 368);
	v25 = (fp as u64).wrapping_add(51456);
	i2e8ee27b6599c040(cx, fp.wrapping_add(75264), v2, a0, v22);
	v27 = (fp as u64).wrapping_add(93184);
	core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 368);
	cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v25 as u64); 16], &v2, 368);
	v30 = fla((fp as u64).wrapping_add(39984), 368);
	stj_u32(v2, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(39960), 368);
	stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(39944), 368);
	stj_u64(v2, a4, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(63488), 368);
	cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v2, 368);
	v39 = fla((fp as u64).wrapping_add(19968), 368);
	cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v2, 368);
	v42 = i279c6eaacfac0fa9(cx, fp.wrapping_add(33280), v2, v23);
	(v44, v45, v46) = (v2, v42, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v44);
			if v47 {
				v52 = cne_r(v45, splat(4294967295u32 as u32));
				v53 = and_r(v44, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v57 = i340b42756edaa1d9(cx, fp.wrapping_add(33280), v53, a0, a1, v45);
						v59 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
						v60 = and_r(v53, v59);
						v61 = bic_r(v53, v60);
						v62 = any(&v61);
						if v62 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v62 {
											if ((0u32 < a3)) {
												v74 = 0u32;
												'l22: loop {
													v75 = add_r(a7, v46);
													v76 = icbeb058e3ffcb6a6(cx, fp.wrapping_add(43008), v61, a0, splat(v22 as u32), v45);
													v77 = fla((fp as u64).wrapping_add(39680), 80);
													i103007cf1d32687c(cx, fp.wrapping_add(43008), v61, a0, v76);
													v79 = fla((fp as u64).wrapping_add(51712), 80);
													cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51712), &v61, 80);
													v81 = ib658c5e57ca5b651(cx, fp.wrapping_add(43008), v61, v77, v45, splat(v74 as u32));
													ie240f68871c3129d(cx, fp.wrapping_add(33280), v61, a6, v75, v74, v81);
													if v62 {
														v100 = v74.wrapping_add(1u32);
														if v62 {
															if ((v100 < a3)) {
																v74 = v100;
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
									v84 = add_r(a7, v46);
									v86 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v84);
									{ let i = words1(v87); stj_u32(v61, a5, |j| ((0u64.wrapping_add((v86 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i23373f07ad018e66(cx, fp.wrapping_add(34816), v61, a6, v84, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v72 = (a8 != 0u64);
								if v72 {
									v110 = bsl_r(v61, ceq_r(a5, splat(a10 as u32)), splat(if v72 { u32::MAX } else { 0 }));
									v113 = v110;
									break 'b23;
								} else {
									v113 = splat(if v72 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v114 = v113;
								v115 = and_r(v61, v114);
								v116 = any(&v115);
								if v116 {
									v120 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v46)));
									{ let i = words1(v120); stj_u64(v115, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v127 = bsl_r(v61, add_r(v46, splat(1u32 as u32)), v46);
							v68 = v127;
							break 'b11;
						} else {
							v68 = v46;
							break 'b11;
						}
					}
					if v54 {
						v129 = i279c6eaacfac0fa9(cx, fp.wrapping_add(33280), v53, v23);
						(v44, v45, v46) = (v53, v129, v68);
						continue 'l1;
					} else {
						v49 = v68;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		return v49;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c6e1ab0a97d014c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c7f4698d52a3dd0(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i328004bd387bf448(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caf77aeff63e85e(cx: Cx) {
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
	id2daca8810deef79(cx, fp.wrapping_add(8192), v1, splat64(v5 as u64), v64, v65);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ce55f65363f71a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = ie319f9fccfae339a(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 16]; if b != 0 { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d70aea768ffb0cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]);
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(3072), v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v75 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<1, 2>(cat_w(v78, R([vdupq_n_u32(0); 1]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d9191facb07a57a(cx: Cx) {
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
	if1ae5bb4013a8e8f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d9358481bd621fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dee85b540141b25(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v44: bool;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = (l64(a0)[first(&v3) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<1, 2>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<1, 2>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = i1b83606d16d627f7(cx, fp.wrapping_add(8704), v32, a0, add_r(v75, splat(40u32 as u32)), v123, a3);
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = i1b83606d16d627f7(cx, fp.wrapping_add(8704), v33, a0, splat(a1.wrapping_add(40u32) as u32), v133, a3);
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = if579fae93d8ad1f0(cx, fp.wrapping_add(0), v3, v17, a1, a2, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e3ac7a980d7b577(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1) & 15] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i1054f4bc82c6f17c(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
			v28 = lo::<1, 2>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<1, 2>(v26);
			v30 = iff8aaf5e1644254b(cx, fp.wrapping_add(3072), v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<1, 2>(v30);
			(v37, v38, v39) = (v1, 1u32, v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(splat(v38 as u32), v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i8f0d94406bac80b9(cx, fp.wrapping_add(3072), v44, a0, a1, a2, v28, splat(v38 as u32), 1u32, 2u32, add_r(sub_r(a3, v29), splat(v38 as u32)));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v55 = v38.wrapping_add(1u32);
							(v37, v38, v39) = (v44, v55, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i3dd3fc1f89bfaeb4(cx, fp.wrapping_add(0), v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e4353d3906d2a87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v20: u32;
	let mut v25: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v20 = (v14.wrapping_add(v17.wrapping_mul((8i64 as i32))) as u32);
	v25 = (((v8.wrapping_add(((v20.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e72654a246c89bf(cx: Cx) {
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
	i53bc1b3b448ac5d5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9d976bd16369dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f05c792d2bf8fac(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v18); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = ia8a7e118733e2133(cx, fp.wrapping_add(25088), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R([{ let r = 0usize; vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = id12963b5ed926c73(cx, fp.wrapping_add(25088), v3, v32, v33, v22, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(v34); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])));
			v37 = ie108a7a9ec0b4d51(cx, fp.wrapping_add(25088), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
			v45 = i09046a890095d5dc(cx, fp.wrapping_add(25088), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<1, 2>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1])))); let xs = words1(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<1, 2>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f071a5d40d46f31(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	'b3: {
		v0 = k;
		v55 = fla((fp as u64).wrapping_add(0), 4);
		v56 = (fp as u64).wrapping_add(0);
		v57 = a0.wrapping_sub(v56);
		v58 = add64(v55, splat64(v57 as u64));
		v7 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v8 = add64(v58, splat64(256u64 as u64));
		v9 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
		v10 = mul_r(splat(4u32 as u32), a1);
		v14 = lda_u32_o(add64(v7, cat_w(add_r(v9, v10), R([vdupq_n_u32(0); 1]))), v0);
		v15 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v16 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
		v17 = mul_r(splat(4u32 as u32), a2);
		v21 = lda_u32_o(add64(v15, cat_w(add_r(v16, v17), R([vdupq_n_u32(0); 1]))), v0);
		v23 = cne_r(v14, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v14, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v30 = add64(v58, splat64(384u64 as u64));
			v31 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v35 = lda_u32_o(add64(v29, cat_w(add_r(v31, v10), R([vdupq_n_u32(0); 1]))), v26);
			v36 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			v37 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v41 = lda_u32_o(add64(v36, cat_w(add_r(v37, v17), R([vdupq_n_u32(0); 1]))), v26);
			v43 = cne_r(v35, v41);
			v44 = and_r(v26, v43);
			v46 = bsl_r(v44, clt_r(v35, v41), v25);
			v47 = orr_r(v24, v44);
			v48 = bic_r(v26, v47);
			v50 = bsl_r(v48, clt_r(a1, a2), v46);
			v53 = v50;
			break 'b3;
		} else {
			v53 = v25;
			break 'b3;
		}
	}
	return v53;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f48491c71e1cbf9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i0823fd895df0d641(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f50f34546e433d6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f5ebaac4e7233cb(cx: Cx) {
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
	i2fc539b9bce43530(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `anti_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f72bb6eab7a324e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f77bdf4831f0f9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = ib98555e918ba2361(cx, fp.wrapping_add(9728), v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fa8c79dc12dd465(cx: Cx) {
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
	i6a85bd4cb6eab30d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc23a6e3f4c4f33(cx: Cx) {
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
	i39e704cf84445486(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ff444cb5143aede(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v15 = fla((fp as u64).wrapping_add(1536), 40);
	v16 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	stj_u32(v1, v19, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v20, splat64(28u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v20, splat64(32u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = add64(v20, splat64(36u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(2816), 40);
	cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(2816), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 40);
	cpyb((fp as u64).wrapping_add(5376), (fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(5376), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = ib72cc03bb043f9de(cx, fp.wrapping_add(7680), v48, v15);
		v52 = ib72cc03bb043f9de(cx, fp.wrapping_add(7680), v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8000124246e46a30(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i76f64b9bad5e882c(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia0205d18ff48ef97(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802ffa320b2699e9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = i0c5c49a0392bc3e0(cx, fp.wrapping_add(1536), v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8037f820eff4ef16(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		icf9fd912c1f43f9c(cx, fp.wrapping_add(8704), v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		icf9fd912c1f43f9c(cx, fp.wrapping_add(8704), v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i34451a7278878ad4(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				icf9fd912c1f43f9c(cx, fp.wrapping_add(8704), v103, a0, v88, v99, v95, 8u32);
				icfdefa792d1cb241(cx, fp.wrapping_add(8704), v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						icf9fd912c1f43f9c(cx, fp.wrapping_add(8704), v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						icfdefa792d1cb241(cx, fp.wrapping_add(8704), v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `ch_rules`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i804e1108b4c7ead8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				i751108fbacea0a97(cx, fp.wrapping_add(17920), v0, a0, v23);
				v29 = (fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

