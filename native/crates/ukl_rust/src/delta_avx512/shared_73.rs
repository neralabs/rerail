//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3fbdc52a767b35c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v241: bool;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v215: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: u64;
	let mut v253: u64;
	let mut v307: bool;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v281: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: u64;
	let mut v319: u64;
	let mut v373: bool;
	let mut v363: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v347: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v426: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v439: bool;
	let mut v429: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v413: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v492: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: u64;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: u64;
	let mut v451: u64;
	let mut v505: bool;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v479: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v548: R<2>;
	let mut v549: R<1>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v558: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v534: R<2>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: u64;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: u64;
	let mut v517: u64;
	let mut v571: bool;
	let mut v561: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v545: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v593: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v573: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v577: u64;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v582: u64;
	let mut v583: u64;
	let mut v629: bool;
	let mut v611: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v651: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v658: R<2>;
	let mut v662: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v635: u64;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: u64;
	let mut v641: u64;
	let mut v669: R<1>;
	v13 = k;
	v62 = (l64(a3)[first(&v13)] as u64);
	v64 = eq64(a3, splat64(v62 as u64));
	v65 = bic_r(v13, v64);
	v66 = any(&v65);
	if v66 {
		v68 = (cx.fp as u64 + 7936);
		v69 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v71 = (cx.fp as u64 + 37888);
		{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v69 as u64) as *mut u8, 176); }
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
		v74 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v13, v76);
		v78 = bic_r(v13, v77);
		v79 = any(&v78);
		if v79 {
			'b7: {
				v83 = (words1(v74)[first(&v78)] as u32);
				v84 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v78, a5, a3, v83);
				v86 = lda_u32(add64(a3, splat64(12u64 as u64)), v78);
				v91 = bsl_w(v78, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v74, v86), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v93 = lda_u32(add64(a3, splat64(16u64 as u64)), v78);
				v97 = bsl_w(v78, add64(splat64(a2 as u64), cat_w(mul_r(v74, v93), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v103 = mul64(cat_w(mul_r(v74, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v105 = bsl_w(v78, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v78, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v84), splat(16u32 as u32)), a28);
				v111 = lda_u32(a3, v78);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v78);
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
				'b13: {
					v142 = add64(v97, splat64(16u64 as u64));
					v143 = lda_u32(v142, v139);
					v147 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v143.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v148 = and_r(v139, v147);
					v149 = any(&v148);
					if v149 {
						v152 = add64(v91, splat64(52u64 as u64));
						v153 = lda_u32(v152, v148);
						v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v148, v68, v153);
						v156 = lda_u32(add64(v154, splat64(324u64 as u64)), v148);
						v158 = lda_u32(add64(v97, splat64(12u64 as u64)), v148);
						v162 = add_r(v156, mul_r(splat(128u32 as u32), add_r(mul_r(v158, splat(8u32 as u32)), splat(0u32 as u32))));
						(v173, v174) = (v148, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v175 = any(&v173);
								if v175 {
									v191 = clt_r(v174, splat(32u32 as u32));
									v192 = and_r(v173, v191);
									v193 = any(&v192);
									if v193 {
										v197 = lda_u32(add64(v91, splat64(20u64 as u64)), v192);
										v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v192, v68, v197);
										v199 = mul_r(splat(4u32 as u32), v174);
										v202 = add64(v198, cat_w(add_r(splat(344u32 as u32), v199), R([vdupq_n_u32(0); 1])));
										v203 = lda_u32(v152, v192);
										v204 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v192, v68, v203);
										v208 = lda_u32(add64(v204, cat_w(add_r(v162, v199), R([vdupq_n_u32(0); 1]))), v192);
										sta_u32(v202, v192, v208);
										v210 = bic_r(v192, v138);
										v211 = any(&v210);
										if v211 {
											v215 = bsl_r(v210, add_r(v174, splat(1u32 as u32)), v174);
											(v173, v174) = (v210, v215);
											continue 'l12;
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
							v177 = bic_r(v148, v138);
							v178 = add64(v91, splat64(20u64 as u64));
							v179 = lda_u32(v178, v177);
							v180 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v177, v68, v179);
							v181 = (((base_on(&v177, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v182 = lda_u32(v178, v177);
							v183 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v177, v181, v182);
							v185 = lda_u64(add64(v183, splat64(24u64 as u64)), v177);
							v186 = (l64(v180)[first(&v177)] as u64);
							v187 = (l64(v185)[first(&v177)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v177, v186, v187);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v165 = lda_u32(v142, v139);
					v169 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v170 = and_r(v139, v169);
					v171 = any(&v170);
					if v171 {
						v218 = add64(v91, splat64(52u64 as u64));
						v219 = lda_u32(v218, v170);
						v220 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v170, v68, v219);
						v222 = lda_u32(add64(v220, splat64(324u64 as u64)), v170);
						v224 = lda_u32(add64(v97, splat64(12u64 as u64)), v170);
						v228 = add_r(v222, mul_r(splat(128u32 as u32), add_r(mul_r(v224, splat(8u32 as u32)), splat(1u32 as u32))));
						(v239, v240) = (v170, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v241 = any(&v239);
								if v241 {
									v257 = clt_r(v240, splat(32u32 as u32));
									v258 = and_r(v239, v257);
									v259 = any(&v258);
									if v259 {
										v263 = lda_u32(add64(v91, splat64(24u64 as u64)), v258);
										v264 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v258, v68, v263);
										v265 = mul_r(splat(4u32 as u32), v240);
										v268 = add64(v264, cat_w(add_r(splat(344u32 as u32), v265), R([vdupq_n_u32(0); 1])));
										v269 = lda_u32(v218, v258);
										v270 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v258, v68, v269);
										v274 = lda_u32(add64(v270, cat_w(add_r(v228, v265), R([vdupq_n_u32(0); 1]))), v258);
										sta_u32(v268, v258, v274);
										v276 = bic_r(v258, v138);
										v277 = any(&v276);
										if v277 {
											v281 = bsl_r(v276, add_r(v240, splat(1u32 as u32)), v240);
											(v239, v240) = (v276, v281);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v243 = bic_r(v170, v138);
							v244 = add64(v91, splat64(24u64 as u64));
							v245 = lda_u32(v244, v243);
							v246 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v243, v68, v245);
							v247 = (((base_on(&v243, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v248 = lda_u32(v244, v243);
							v249 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v243, v247, v248);
							v251 = lda_u64(add64(v249, splat64(24u64 as u64)), v243);
							v252 = (l64(v246)[first(&v243)] as u64);
							v253 = (l64(v251)[first(&v243)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v243, v252, v253);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v231 = lda_u32(v142, v139);
					v235 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v231.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v236 = and_r(v139, v235);
					v237 = any(&v236);
					if v237 {
						v284 = add64(v91, splat64(52u64 as u64));
						v285 = lda_u32(v284, v236);
						v286 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v236, v68, v285);
						v288 = lda_u32(add64(v286, splat64(324u64 as u64)), v236);
						v290 = lda_u32(add64(v97, splat64(12u64 as u64)), v236);
						v294 = add_r(v288, mul_r(splat(128u32 as u32), add_r(mul_r(v290, splat(8u32 as u32)), splat(2u32 as u32))));
						(v305, v306) = (v236, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v307 = any(&v305);
								if v307 {
									v323 = clt_r(v306, splat(32u32 as u32));
									v324 = and_r(v305, v323);
									v325 = any(&v324);
									if v325 {
										v329 = lda_u32(add64(v91, splat64(28u64 as u64)), v324);
										v330 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v324, v68, v329);
										v331 = mul_r(splat(4u32 as u32), v306);
										v334 = add64(v330, cat_w(add_r(splat(344u32 as u32), v331), R([vdupq_n_u32(0); 1])));
										v335 = lda_u32(v284, v324);
										v336 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v324, v68, v335);
										v340 = lda_u32(add64(v336, cat_w(add_r(v294, v331), R([vdupq_n_u32(0); 1]))), v324);
										sta_u32(v334, v324, v340);
										v342 = bic_r(v324, v138);
										v343 = any(&v342);
										if v343 {
											v347 = bsl_r(v342, add_r(v306, splat(1u32 as u32)), v306);
											(v305, v306) = (v342, v347);
											continue 'l32;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							}
							v309 = bic_r(v236, v138);
							v310 = add64(v91, splat64(28u64 as u64));
							v311 = lda_u32(v310, v309);
							v312 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v309, v68, v311);
							v313 = (((base_on(&v309, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v314 = lda_u32(v310, v309);
							v315 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v309, v313, v314);
							v317 = lda_u64(add64(v315, splat64(24u64 as u64)), v309);
							v318 = (l64(v312)[first(&v309)] as u64);
							v319 = (l64(v317)[first(&v309)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v309, v318, v319);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v297 = lda_u32(v142, v139);
					v301 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v297.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v302 = and_r(v139, v301);
					v303 = any(&v302);
					if v303 {
						v350 = add64(v91, splat64(52u64 as u64));
						v351 = lda_u32(v350, v302);
						v352 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v302, v68, v351);
						v354 = lda_u32(add64(v352, splat64(324u64 as u64)), v302);
						v356 = lda_u32(add64(v97, splat64(12u64 as u64)), v302);
						v360 = add_r(v354, mul_r(splat(128u32 as u32), add_r(mul_r(v356, splat(8u32 as u32)), splat(3u32 as u32))));
						(v371, v372) = (v302, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v373 = any(&v371);
								if v373 {
									v389 = clt_r(v372, splat(32u32 as u32));
									v390 = and_r(v371, v389);
									v391 = any(&v390);
									if v391 {
										v395 = lda_u32(add64(v91, splat64(32u64 as u64)), v390);
										v396 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v390, v68, v395);
										v397 = mul_r(splat(4u32 as u32), v372);
										v400 = add64(v396, cat_w(add_r(splat(344u32 as u32), v397), R([vdupq_n_u32(0); 1])));
										v401 = lda_u32(v350, v390);
										v402 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v390, v68, v401);
										v406 = lda_u32(add64(v402, cat_w(add_r(v360, v397), R([vdupq_n_u32(0); 1]))), v390);
										sta_u32(v400, v390, v406);
										v408 = bic_r(v390, v138);
										v409 = any(&v408);
										if v409 {
											v413 = bsl_r(v408, add_r(v372, splat(1u32 as u32)), v372);
											(v371, v372) = (v408, v413);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v375 = bic_r(v302, v138);
							v376 = add64(v91, splat64(32u64 as u64));
							v377 = lda_u32(v376, v375);
							v378 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v375, v68, v377);
							v379 = (((base_on(&v375, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v380 = lda_u32(v376, v375);
							v381 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v375, v379, v380);
							v383 = lda_u64(add64(v381, splat64(24u64 as u64)), v375);
							v384 = (l64(v378)[first(&v375)] as u64);
							v385 = (l64(v383)[first(&v375)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v375, v384, v385);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v363 = lda_u32(v142, v139);
					v367 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v363.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v368 = and_r(v139, v367);
					v369 = any(&v368);
					if v369 {
						v416 = add64(v91, splat64(52u64 as u64));
						v417 = lda_u32(v416, v368);
						v418 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v368, v68, v417);
						v420 = lda_u32(add64(v418, splat64(324u64 as u64)), v368);
						v422 = lda_u32(add64(v97, splat64(12u64 as u64)), v368);
						v426 = add_r(v420, mul_r(splat(128u32 as u32), add_r(mul_r(v422, splat(8u32 as u32)), splat(4u32 as u32))));
						(v437, v438) = (v368, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v439 = any(&v437);
								if v439 {
									v455 = clt_r(v438, splat(32u32 as u32));
									v456 = and_r(v437, v455);
									v457 = any(&v456);
									if v457 {
										v461 = lda_u32(add64(v91, splat64(36u64 as u64)), v456);
										v462 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v456, v68, v461);
										v463 = mul_r(splat(4u32 as u32), v438);
										v466 = add64(v462, cat_w(add_r(splat(344u32 as u32), v463), R([vdupq_n_u32(0); 1])));
										v467 = lda_u32(v416, v456);
										v468 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v456, v68, v467);
										v472 = lda_u32(add64(v468, cat_w(add_r(v426, v463), R([vdupq_n_u32(0); 1]))), v456);
										sta_u32(v466, v456, v472);
										v474 = bic_r(v456, v138);
										v475 = any(&v474);
										if v475 {
											v479 = bsl_r(v474, add_r(v438, splat(1u32 as u32)), v438);
											(v437, v438) = (v474, v479);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v441 = bic_r(v368, v138);
							v442 = add64(v91, splat64(36u64 as u64));
							v443 = lda_u32(v442, v441);
							v444 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v441, v68, v443);
							v445 = (((base_on(&v441, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v446 = lda_u32(v442, v441);
							v447 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v441, v445, v446);
							v449 = lda_u64(add64(v447, splat64(24u64 as u64)), v441);
							v450 = (l64(v444)[first(&v441)] as u64);
							v451 = (l64(v449)[first(&v441)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v441, v450, v451);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v429 = lda_u32(v142, v139);
					v433 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v429.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v434 = and_r(v139, v433);
					v435 = any(&v434);
					if v435 {
						v482 = add64(v91, splat64(52u64 as u64));
						v483 = lda_u32(v482, v434);
						v484 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v434, v68, v483);
						v486 = lda_u32(add64(v484, splat64(324u64 as u64)), v434);
						v488 = lda_u32(add64(v97, splat64(12u64 as u64)), v434);
						v492 = add_r(v486, mul_r(splat(128u32 as u32), add_r(mul_r(v488, splat(8u32 as u32)), splat(5u32 as u32))));
						(v503, v504) = (v434, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v505 = any(&v503);
								if v505 {
									v521 = clt_r(v504, splat(32u32 as u32));
									v522 = and_r(v503, v521);
									v523 = any(&v522);
									if v523 {
										v527 = lda_u32(add64(v91, splat64(40u64 as u64)), v522);
										v528 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v522, v68, v527);
										v529 = mul_r(splat(4u32 as u32), v504);
										v532 = add64(v528, cat_w(add_r(splat(344u32 as u32), v529), R([vdupq_n_u32(0); 1])));
										v533 = lda_u32(v482, v522);
										v534 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v522, v68, v533);
										v538 = lda_u32(add64(v534, cat_w(add_r(v492, v529), R([vdupq_n_u32(0); 1]))), v522);
										sta_u32(v532, v522, v538);
										v540 = bic_r(v522, v138);
										v541 = any(&v540);
										if v541 {
											v545 = bsl_r(v540, add_r(v504, splat(1u32 as u32)), v504);
											(v503, v504) = (v540, v545);
											continue 'l65;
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
							v507 = bic_r(v434, v138);
							v508 = add64(v91, splat64(40u64 as u64));
							v509 = lda_u32(v508, v507);
							v510 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v507, v68, v509);
							v511 = (((base_on(&v507, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v512 = lda_u32(v508, v507);
							v513 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v507, v511, v512);
							v515 = lda_u64(add64(v513, splat64(24u64 as u64)), v507);
							v516 = (l64(v510)[first(&v507)] as u64);
							v517 = (l64(v515)[first(&v507)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v507, v516, v517);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v495 = lda_u32(v142, v139);
					v499 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v495.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v500 = and_r(v139, v499);
					v501 = any(&v500);
					if v501 {
						v548 = add64(v91, splat64(52u64 as u64));
						v549 = lda_u32(v548, v500);
						v550 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v500, v68, v549);
						v552 = lda_u32(add64(v550, splat64(324u64 as u64)), v500);
						v554 = lda_u32(add64(v97, splat64(12u64 as u64)), v500);
						v558 = add_r(v552, mul_r(splat(128u32 as u32), add_r(mul_r(v554, splat(8u32 as u32)), splat(6u32 as u32))));
						(v569, v570) = (v500, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v571 = any(&v569);
								if v571 {
									v587 = clt_r(v570, splat(32u32 as u32));
									v588 = and_r(v569, v587);
									v589 = any(&v588);
									if v589 {
										v593 = lda_u32(add64(v91, splat64(44u64 as u64)), v588);
										v594 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v588, v68, v593);
										v595 = mul_r(splat(4u32 as u32), v570);
										v598 = add64(v594, cat_w(add_r(splat(344u32 as u32), v595), R([vdupq_n_u32(0); 1])));
										v599 = lda_u32(v548, v588);
										v600 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v588, v68, v599);
										v604 = lda_u32(add64(v600, cat_w(add_r(v558, v595), R([vdupq_n_u32(0); 1]))), v588);
										sta_u32(v598, v588, v604);
										v606 = bic_r(v588, v138);
										v607 = any(&v606);
										if v607 {
											v611 = bsl_r(v606, add_r(v570, splat(1u32 as u32)), v570);
											(v569, v570) = (v606, v611);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v573 = bic_r(v500, v138);
							v574 = add64(v91, splat64(44u64 as u64));
							v575 = lda_u32(v574, v573);
							v576 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v573, v68, v575);
							v577 = (((base_on(&v573, (v68 as u64)) as u64)) as *const u64).read_unaligned();
							v578 = lda_u32(v574, v573);
							v579 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v573, v577, v578);
							v581 = lda_u64(add64(v579, splat64(24u64 as u64)), v573);
							v582 = (l64(v576)[first(&v573)] as u64);
							v583 = (l64(v581)[first(&v573)] as u64);
							i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v573, v582, v583);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v561 = lda_u32(v142, v139);
				v565 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v561.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v566 = and_r(v139, v565);
				v567 = any(&v566);
				if v567 {
					v614 = add64(v91, splat64(52u64 as u64));
					v615 = lda_u32(v614, v566);
					v616 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v566, v68, v615);
					v618 = lda_u32(add64(v616, splat64(324u64 as u64)), v566);
					v620 = lda_u32(add64(v97, splat64(12u64 as u64)), v566);
					v624 = add_r(v618, mul_r(splat(128u32 as u32), add_r(mul_r(v620, splat(8u32 as u32)), splat(7u32 as u32))));
					(v627, v628) = (v566, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v629 = any(&v627);
							if v629 {
								v645 = clt_r(v628, splat(32u32 as u32));
								v646 = and_r(v627, v645);
								v647 = any(&v646);
								if v647 {
									v651 = lda_u32(add64(v91, splat64(48u64 as u64)), v646);
									v652 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v646, v68, v651);
									v653 = mul_r(splat(4u32 as u32), v628);
									v656 = add64(v652, cat_w(add_r(splat(344u32 as u32), v653), R([vdupq_n_u32(0); 1])));
									v657 = lda_u32(v614, v646);
									v658 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v646, v68, v657);
									v662 = lda_u32(add64(v658, cat_w(add_r(v624, v653), R([vdupq_n_u32(0); 1]))), v646);
									sta_u32(v656, v646, v662);
									v664 = bic_r(v646, v138);
									v665 = any(&v664);
									if v665 {
										v669 = bsl_r(v664, add_r(v628, splat(1u32 as u32)), v628);
										(v627, v628) = (v664, v669);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v631 = bic_r(v566, v138);
						v632 = add64(v91, splat64(48u64 as u64));
						v633 = lda_u32(v632, v631);
						v634 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v631, v68, v633);
						v635 = (((base_on(&v631, (v68 as u64)) as u64)) as *const u64).read_unaligned();
						v636 = lda_u32(v632, v631);
						v637 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v631, v635, v636);
						v639 = lda_u64(add64(v637, splat64(24u64 as u64)), v631);
						v640 = (l64(v634)[first(&v631)] as u64);
						v641 = (l64(v639)[first(&v631)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v631, v640, v641);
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
		id562573e8d3ec3a4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v62, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib41d0c653f703b20(cx: Cx) {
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
	i4652a81758a3aed5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib41d962927705ebd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v218: R<2>;
	let mut v222: u64;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v228: R<2>;
	let mut v232: u64;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v243: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: R<2>;
	let mut v260: u64;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v273: R<2>;
	let mut v277: u64;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 99840);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 208);
					v127 = fla(cx.fp as u64 + 26624, 208);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v128, v129, false);
					v131 = fla(cx.fp as u64 + 102400, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102400), &v123, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 86016, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v123, 64);
						break 'b12;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 86016, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86016), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(8u64 as u64)), v123);
					v162 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 82944, 64);
					cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 40960, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 108544, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v123, 104);
						break 'b15;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 108544, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 108544), &v123, 104);
						break 'b15;
					}
				}
				'b20: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v123, 104);
					v189 = fla(cx.fp as u64 + 82944, 208);
					cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 19968), &v123, 208);
					v191 = fla(cx.fp as u64 + 83128, 208);
					v192 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v123);
					v197 = clt_r(v94, add_r(v194, splat(8u32 as u32)));
					v198 = and_r(v123, v197);
					v199 = any(&v198);
					if v199 {
						'b21: {
							v201 = fla(cx.fp as u64 + 44288, 280);
							v202 = (l64(v126)[first(&v198)] as u64);
							v204 = eq64(v126, splat64(v202 as u64));
							v205 = bic_r(v198, v204);
							v206 = (l64(v158)[first(&v198)] as u64);
							v208 = eq64(v158, splat64(v206 as u64));
							v209 = bic_r(v198, v208);
							v210 = orr_r(v205, v209);
							v211 = any(&v210);
							if v211 {
								i6a10327cd2d1e2e0(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v126, v158);
								v218 = fla(cx.fp as u64 + 107008, 280);
								cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 107008), &v198, 280);
								break 'b21;
							} else {
								i58e2c3bfe44824bb(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v202, v206);
								v222 = (cx.fp as u64 + 107008);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), [(v222 as u64); 16], &v198, 280);
								break 'b21;
							}
						}
						i04911acd4c5ea76e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v158, v159, v201, v94);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v214 = fla(cx.fp as u64 + 53248, 216);
					v215 = any(&v176);
					if v215 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v126);
						v228 = fla(cx.fp as u64 + 98304, 216);
						cpyb((cx.fp as u64 + 53248), (cx.fp as u64 + 98304), &v123, 216);
						break 'b24;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v173);
						v232 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), [(v232 as u64); 16], &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v235 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
					v236 = fla(cx.fp as u64 + 60160, 216);
					if v215 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v126);
						v239 = fla(cx.fp as u64 + 98304, 216);
						cpyb((cx.fp as u64 + 60160), (cx.fp as u64 + 98304), &v123, 216);
						break 'b27;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v173);
						v243 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), [(v243 as u64); 16], &v123, 216);
						break 'b27;
					}
				}
				v247 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v248 = add_r(v235, v247);
				cpyb((cx.fp as u64 + 82944), (cx.fp as u64 + 33280), &v123, 64);
				v250 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v252 = lda_u32(add64(v250, splat64(4u64 as u64)), v123);
				v255 = clt_r(v94, mul_r(v248, v252));
				v256 = and_r(v123, v255);
				v257 = any(&v256);
				if v257 {
					'b32: {
						v259 = fla(cx.fp as u64 + 67072, 472);
						v260 = (l64(v126)[first(&v256)] as u64);
						v262 = eq64(v126, splat64(v260 as u64));
						v263 = bic_r(v256, v262);
						v264 = (l64(v158)[first(&v256)] as u64);
						v266 = eq64(v158, splat64(v264 as u64));
						v267 = bic_r(v256, v266);
						v268 = orr_r(v263, v267);
						v269 = any(&v268);
						if v269 {
							i13561de56cdddcbe(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v126, v158);
							v273 = fla(cx.fp as u64 + 119808, 472);
							cpyb((cx.fp as u64 + 67072), (cx.fp as u64 + 119808), &v256, 472);
							break 'b32;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v260, v264);
							v277 = (cx.fp as u64 + 119808);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), [(v277 as u64); 16], &v256, 472);
							break 'b32;
						}
					}
					v280 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v281 = fla(cx.fp as u64 + 37656, 104);
					v282 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v283 = fla(cx.fp as u64 + 37660, 104);
					v284 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v286 = lda_u32(add64(v280, splat64(36u64 as u64)), v256);
					v288 = cne_r(v286, splat(0u32 as u32));
					v289 = bic_r(v256, v288);
					i0a88b6fd7d5024f7(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v158, v159, v259, bsl_r(v289, v282, v284), v94);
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
		i7ba99f21aef96ae9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4311aa7e9f1384f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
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
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v199: u32;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v210: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v195: R<1>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u32;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v275: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v358: u64;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v315: R<1>;
	let mut v317: R<2>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v328: bool;
	let mut v347: R<1>;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v343: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 41984);
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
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
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v132 = 4u32.wrapping_add(v131);
			v133 = (((v80 as u64)) as *const u32).read_unaligned();
			(v136, v137, v138, v139, v140, v141, v142) = (v110, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v143 = any(&v136);
					if v143 {
						v150 = clt_r(v137, splat(v129 as u32));
						v151 = and_r(v136, v150);
						v152 = any(&v151);
						if v152 {
							'b21: {
								v156 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v151, splat(v156 as u32), v138);
								v162 = bsl_r(v151, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v157, v137), splat(3u32 as u32)))), v139);
								v165 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v151, v162), 1);
								v168 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
								v169 = and_r(v151, v168);
								v170 = bic_r(v151, v169);
								v171 = bic_r(v170, v109);
								v172 = any(&v171);
								if v172 {
									v175 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v171, splat64(v124 as u64), splat64(v127 as u64), v137, v133);
									v176 = v175;
									v177 = and_r(v171, v176);
									v178 = bic_r(v171, v176);
									v179 = and_r(v165, splat(268435455u32 as u32));
									v181 = bsl_r(v177, add_r(v140, v179), v140);
									v183 = bsl_r(v178, add_r(v141, v179), v141);
									v185 = bsl_r(v178, add_r(v142, splat(1u32 as u32)), v142);
									(v188, v189, v190) = (v181, v183, v185);
									break 'b21;
								} else {
									(v188, v189, v190) = (v140, v141, v142);
									break 'b21;
								}
							}
							v191 = bic_r(v151, v109);
							v192 = any(&v191);
							if v192 {
								v195 = bsl_r(v191, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137, v138, v139, v140, v141, v142) = (v191, v195, v157, v162, v188, v189, v190);
								continue 'l11;
							} else {
								(v145, v146, v147) = (v189, v188, v190);
								break 'b16;
							}
						} else {
							(v145, v146, v147) = (v141, v140, v142);
							break 'b16;
						}
					} else {
						(v145, v146, v147) = (v141, v140, v142);
						break 'b16;
					}
				}
				if v111 {
					'b26: {
						v199 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v199 != 0u32)) {
							v210 = 0u32;
							break 'b26;
						} else {
							v205 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v205);
							v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v210 = v208;
							break 'b26;
						}
					}
					v211 = v77.wrapping_add(28u64);
					v212 = (((v211 as u64)) as *const u32).read_unaligned();
					v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v212);
					v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v216 = 4u32.wrapping_mul(v132);
					v221 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v88, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v216 as u32), add_r(splat(v210 as u32), v145))), R([vdupq_n_u32(0); 1])));
					v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
					v224 = and_r(v110, v223);
					v225 = orr_r(v109, v224);
					v226 = bic_r(v110, v225);
					v227 = any(&v226);
					if v227 {
						v233 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v226, v88, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v216 as u32), add_r(splat(v215 as u32), v146))), R([vdupq_n_u32(0); 1])));
						v235 = ceq_r(v233, R([vdupq_n_u32(0); 1]));
						v236 = and_r(v226, v235);
						v237 = orr_r(v225, v236);
						v238 = bic_r(v226, v237);
						v239 = any(&v238);
						if v239 {
							v243 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v244 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v243);
							v245 = (((v211 as u64)) as *const u32).read_unaligned();
							v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v245);
							v248 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v238, v63, v248);
							(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v238, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v215 as u32), splat(v43 as u32), splat(v43 as u32), splat(v210 as u32));
							'l31: loop {
								'b36: {
									v262 = any(&v252);
									if v262 {
										v268 = clt_r(v253, splat(v129 as u32));
										v269 = and_r(v252, v268);
										v270 = any(&v269);
										if v270 {
											'b43: {
												v273 = v127.wrapping_add(324u64);
												v274 = (((v273 as u64)) as *const u32).read_unaligned();
												v275 = bsl_r(v269, splat(v274 as u32), v254);
												v280 = bsl_r(v269, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v275, v253), splat(3u32 as u32)))), v255);
												v283 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v269, v280), 1);
												v286 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v283.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
												v287 = and_r(v269, v286);
												v288 = bic_r(v269, v287);
												v289 = bic_r(v288, v237);
												v290 = any(&v289);
												if v290 {
													'b44: {
														v293 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v289, splat64(v124 as u64), splat64(v127 as u64), v253, v133);
														v294 = v293;
														v295 = and_r(v289, v294);
														v296 = bic_r(v289, v294);
														v297 = any(&v295);
														if v297 {
															v309 = (((v273 as u64)) as *const u32).read_unaligned();
															v310 = bsl_r(v295, splat(v309 as u32), v256);
															v315 = bsl_r(v295, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v310, v253), splat(3u32 as u32)))), v257);
															v317 = add64(splat64(v127 as u64), cat_w(v315, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v315); stj_u32(v295, orr_r(splat(268435456u32 as u32), v258), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v322 = bsl_r(v295, add_r(v258, and_r(v283, splat(268435455u32 as u32))), v258);
															(v325, v326, v327) = (v310, v315, v322);
															break 'b44;
														} else {
															(v325, v326, v327) = (v256, v257, v258);
															break 'b44;
														}
													}
													v328 = any(&v296);
													if v328 {
														v330 = (((v273 as u64)) as *const u32).read_unaligned();
														v331 = bsl_r(v296, splat(v330 as u32), v259);
														v336 = bsl_r(v296, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v331, v253), splat(3u32 as u32)))), v260);
														v338 = add64(splat64(v127 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v336); stj_u32(v296, orr_r(splat(268435456u32 as u32), v261), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v343 = bsl_r(v296, add_r(v261, and_r(v283, splat(268435455u32 as u32))), v261);
														(v300, v301, v302, v303, v304, v305) = (v325, v326, v327, v331, v336, v343);
														break 'b43;
													} else {
														(v300, v301, v302, v303, v304, v305) = (v325, v326, v327, v259, v260, v261);
														break 'b43;
													}
												} else {
													(v300, v301, v302, v303, v304, v305) = (v256, v257, v258, v259, v260, v261);
													break 'b43;
												}
											}
											v306 = bic_r(v269, v237);
											v307 = any(&v306);
											if v307 {
												v347 = bsl_r(v306, add_r(v253, splat(1u32 as u32)), v253);
												(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v306, v347, v275, v280, v300, v301, v302, v303, v304, v305);
												continue 'l31;
											} else {
												(v264, v265) = (v305, v302);
												break 'b36;
											}
										} else {
											(v264, v265) = (v261, v258);
											break 'b36;
										}
									} else {
										(v264, v265) = (v261, v258);
										break 'b36;
									}
								}
								if v239 {
									(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v264)[last(&v238)] as u32));
									(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v265)[last(&v238)] as u32));
									(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									v358 = v249.wrapping_add(336u64);
									v359 = cat_w(v147, R([vdupq_n_u32(0); 1]));
									v360 = (((v358 as u64)) as *const u64).read_unaligned();
									(((v358 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v360 as u64), v359))[last(&v238)] as u64));
									v363 = v249.wrapping_add(328u64);
									v364 = cat_w(v145, R([vdupq_n_u32(0); 1]));
									v365 = (((v363 as u64)) as *const u64).read_unaligned();
									(((v363 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v365 as u64), v364))[last(&v238)] as u64));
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
			}
		} else {
			return ;
		}
	}
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4ba0e07bca16850(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v42: bool;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	'b5: {
		v3 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = and_r(clt_r(a2, splat(v15 as u32)), splat(1));
		v28 = cne_r(and_r(and_r(v21, splat(((((a3 < v19)) as i32)) as u32)), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = ibca26b06b49a08db(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = id021a8de275e7fba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				if ((((((v35 == 4u32)) as i32)) != (0i64 as i32))) {
					v44 = lo::<1, 2>(a4);
					v45 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					if0992b9e795ea068(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, v45, cat_w(v44, R([vdupq_n_u32(0); 1])));
					v48 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
					v54 = v48;
					break 'b6;
				} else {
					icff97454a5c344f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, cat_w(v34, R([vdupq_n_u32(0); 1])), a4);
					v52 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
					v54 = v52;
					break 'b6;
				}
			}
			v55 = bsl_r(v29, v54, splat(0u32 as u32));
			v41 = v55;
			break 'b5;
		} else {
			v41 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b9: {
		v42 = any(&v30);
		if v42 {
			v59 = i5118b47317156422(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, ((a1.wrapping_add(16u32) as u64)), 1u32);
			v60 = bsl_r(v30, splat(0u32 as u32), v41);
			v63 = v60;
			break 'b9;
		} else {
			v63 = v41;
			break 'b9;
		}
	}
	return v63;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4d5cdf535c2f234(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i47a7e4387b8867c4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i1fa64e76d1457fbf(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4ea9f41efd649d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v78: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v104: R<1>;
	'b5: {
		v3 = k;
		v12 = 0i64;
		v17 = (l64(a0)[first(&v3)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ibaf48d9589b74baa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
			v25 = ceq_r(v23, splat(4294967295u32 as u32));
			v26 = and_r(v3, v25);
			v27 = bic_r(v3, v26);
			v28 = any(&v27);
			if v28 {
				v34 = add64(a0, splat64(16u64 as u64));
				v35 = lda_u64(v34, v27);
				v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v27);
				v38 = add64(a0, splat64(8u64 as u64));
				v39 = lda_u64(v38, v27);
				v40 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v39, 0u32, v23, splat(5u32 as u32), 0u64);
				v43 = add_r(v37, (lo::<1, 2>(v40)));
				v44 = lda_u64(v38, v27);
				v45 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v44, 0u32, v23, splat(3u32 as u32), 0u64);
				v48 = add_r(v43, (lo::<1, 2>(v45)));
				(v51, v52, v53, v54) = (v27, v43, v48, splat64(v12 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v51);
						if v55 {
							v63 = clt_r(v52, v53);
							v64 = and_r(v51, v63);
							v65 = any(&v64);
							if v65 {
								'b16: {
									v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v52, v53).0[r], vdupq_n_s32(-1))));
									v71 = lda_u64(add64(a0, splat64(72u64 as u64)), v64);
									v73 = ne64(v71, splat64(0u64 as u64));
									v74 = and_r(v64, v73);
									v75 = any(&v74);
									if v75 {
										{ let a = l64(v71); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v74); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v81 = lda_u64(v34, v64);
								v82 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v64, v81, 0u32, v69, splat(1u32 as u32), 0u64);
								v84 = bsl_w(v64, v82, v54);
								v87 = clt_r((lo::<1, 2>(v84)), a2);
								v88 = and_r(v64, v87);
								v89 = bic_r(v64, v87);
								v91 = bsl_r(v88, add_r(v69, splat(1u32 as u32)), v52);
								v92 = bsl_r(v89, v69, v53);
								v93 = bic_r(v64, v26);
								(v51, v52, v53, v54) = (v93, v91, v92, v84);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v57 = clt_r(v52, v48);
						v58 = v57;
						v59 = and_r(v27, v58);
						v60 = any(&v59);
						if v60 {
							v95 = lda_u64(v34, v59);
							v96 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v59, v95, 0u32, v52, splat(1u32 as u32), 0u64);
							v100 = bsl_r(v59, ceq_r((lo::<1, 2>(v96)), a2), v57);
							v103 = v100;
							break 'b17;
						} else {
							v103 = v57;
							break 'b17;
						}
					}
					v104 = bsl_r(v27, v103, splat(if false { u32::MAX } else { 0 }));
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i0786cc7666d55e95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5088d593c3fb5a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib52be9a54b1965fa(cx: Cx, k: R<1>, a0: u64) -> i32 {
	let mut v0: R<1>;
	let mut v8: i32;
	let mut v9: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = 0i32;
			v9 = R([vdupq_n_u32(0); 1]);
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i27a9a7acd6bc869b(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words1(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v9, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v8);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v8);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5371e5676834e6b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v35: u32;
	let mut v33: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = (l64(a3)[first(&v1)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a0.wrapping_add(360u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				v22 = (v21 as u32);
				if ((v22 == 0u32)) {
					v35 = 0u32;
					break 'b6;
				} else {
					v33 = (((a0.wrapping_add(((v22.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v35 = v33;
					break 'b6;
				}
			}
			if ((v35 == 0u32)) {
				v27 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				v39 = (((v20 as u64)) as *const u64).read_unaligned();
				v41 = ((v39 as u32)).wrapping_add(32u32);
				v42 = iaeafdec4065a955c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
				v43 = v35.wrapping_sub(1u32);
				v44 = and_r(v42, splat(v43 as u32));
				(v46, v47, v48, v49) = (v1, v44, splat(v7 as u32), v6);
				'l9: loop {
					'b12: {
						v51 = add_r(splat(v41 as u32), mul_r(splat(4u32 as u32), v47));
						v54 = ld_u32(base_on(&v46, 0u64.wrapping_add((a0 as u64))), ix_on(v46, v51), 1);
						v56 = ceq_r(v54, splat(0u32 as u32));
						v57 = and_r(v46, v56);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v48);
						v59 = orr_r(v49, v57);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v63 = i9873c623b742452b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v60, a0, v54, a1, a2, a3);
							v64 = v63;
							v65 = and_r(v60, v64);
							v66 = bsl_r(v65, v54, v58);
							v67 = orr_r(v59, v65);
							(v70, v71) = (v67, v66);
							break 'b12;
						} else {
							(v70, v71) = (v59, v58);
							break 'b12;
						}
					}
					v72 = bic_r(v46, v70);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, and_r(add_r(v47, splat(1u32 as u32)), splat(v43 as u32)), v47);
						if v73 {
							(v46, v47, v48, v49) = (v72, v77, v71, v70);
							continue 'l9;
						} else {
							v27 = v71;
							break 'b5;
						}
					} else {
						v27 = v71;
						break 'b5;
					}
				}
			}
		} else {
			v25 = i79e90bfb2fc83bd7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, a2, v14);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib54681219b46318b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v20 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v15 as u64), v17);
			v25 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
	v33 = (((v13 as u64)) as *const u32).read_unaligned();
	v34 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v33);
	v35 = fla(cx.fp as u64 + 20748, 64);
	v36 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return v36;
}

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib54cbc28504418f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = (l64(a0)[first(&v4)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v4, v30);
		v32 = (l64(a1)[first(&v4)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(184u64 as u64));
				v40 = lda_u64(v39, v4);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v4);
				v46 = lda_u32(add64(v42, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v47 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v40, v46);
				v48 = ceq_r(v47, splat(4294967295u32 as u32));
				v49 = v48;
				v50 = bic_r(v4, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a0, splat64(192u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = lda_u64(v57, v50);
					v61 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
					v63 = lda_u32(add64(v59, splat64(324u64 as u64)), v50);
					v70 = lda_u32(add64(v58, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, v61), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v77 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v70), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v79 = bsl_r(v50, cne_r(v77, v47), v48);
					v82 = v79;
					break 'b6;
				} else {
					v82 = v48;
					break 'b6;
				}
			}
			'b9: {
				v83 = v82;
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = add64(a0, splat64(192u64 as u64));
					v89 = lda_u64(v88, v84);
					v90 = lda_u64(v88, v84);
					v92 = lda_u32(add64(a0, splat64(200u64 as u64)), v84);
					v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v84);
					v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v92), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v84);
					v102 = i0f24dbdc281e5fe8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, v87, v101);
					v104 = bsl_r(v84, ceq_r(v102, R([vdupq_n_u32(0); 1])), v82);
					v107 = v104;
					break 'b9;
				} else {
					v107 = v82;
					break 'b9;
				}
			}
			v108 = v107;
			v109 = and_r(v4, v108);
			v110 = bic_r(v4, v109);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(v39, v110);
				v120 = lda_u32(add64(v113, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v47), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v121 = add64(a0, splat64(192u64 as u64));
				v122 = lda_u64(v121, v110);
				v123 = lda_u64(v121, v110);
				v125 = lda_u32(add64(a0, splat64(200u64 as u64)), v110);
				v127 = lda_u32(add64(v123, splat64(324u64 as u64)), v110);
				v134 = lda_u32(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v127, v125), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v136 = ceq_r(v120, splat(4294967295u32 as u32));
				v137 = and_r(v110, v136);
				v138 = orr_r(v109, v137);
				v139 = bic_r(v110, v138);
				v140 = any(&v139);
				if v140 {
					(v145, v146, v147, v148, v149, v150, v151) = (v139, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v138, splat64(v27 as u64));
					'l14: loop {
						'b19: {
							v152 = any(&v145);
							if v152 {
								v159 = lda_u64(v41, v145);
								v163 = lda_u32(add64(v159, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v164 = bsl_r(v145, v163, v147);
								v166 = clt_r(v146, v164);
								v167 = and_r(v145, v166);
								v168 = any(&v167);
								if v168 {
									'b22: {
										v175 = bsl_r(v167, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v148);
										v176 = lda_u64(v41, v167);
										v179 = lda_u32(add64(v176, cat_w(v175, R([vdupq_n_u32(0); 1]))), v167);
										v180 = ceq_r(v179, splat(3u32 as u32));
										v181 = v180;
										v182 = and_r(v167, v181);
										v183 = any(&v182);
										if v183 {
											v186 = lda_u64(v39, v182);
											v187 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v186, v47, v120, v134, v146);
											v188 = lda_u64(v39, v182);
											v189 = lda_u64(v41, v182);
											v193 = lda_u32(add64(v189, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
											v196 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v188, v47, v120, v134, and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v198 = bsl_r(v182, ne64(v187, v196), v180);
											v201 = v198;
											break 'b22;
										} else {
											v201 = v180;
											break 'b22;
										}
									}
									'b27: {
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v149);
										v205 = orr_r(v150, v203);
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											'b28: {
												v209 = ceq_r(v179, splat(4u32 as u32));
												v211 = orr_r(v209, ceq_r(v179, splat(5u32 as u32)));
												v212 = v211;
												v213 = and_r(v206, v212);
												v214 = any(&v213);
												if v214 {
													v223 = lda_u64(v39, v213);
													v224 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v213, a0, v223, v47, v120, v134, v146);
													v225 = lda_u64(v41, v213);
													v229 = lda_u32(add64(v225, cat_w(add_r(v175, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
													v234 = lda_u32(add64(v225, cat_w(add_r(v175, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v239 = bsl_w(v213, orr_r(v230, shl64(cat_w(v234, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v151);
													v241 = bsl_r(v213, ne64(v224, v239), v211);
													(v244, v245) = (v241, v239);
													break 'b28;
												} else {
													(v244, v245) = (v211, v151);
													break 'b28;
												}
											}
											v246 = v244;
											v247 = and_r(v206, v246);
											v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), v204);
											v249 = orr_r(v205, v247);
											(v217, v218, v219) = (v249, v248, v245);
											break 'b27;
										} else {
											(v217, v218, v219) = (v205, v204, v151);
											break 'b27;
										}
									}
									v220 = bic_r(v167, v217);
									v221 = any(&v220);
									if v221 {
										v252 = bsl_r(v220, add_r(v146, splat(1u32 as u32)), v146);
										(v145, v146, v147, v148, v149, v150, v151) = (v220, v252, v164, v175, v218, v217, v219);
										continue 'l14;
									} else {
										(v154, v155) = (v217, v218);
										break 'b19;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b19;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b19;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = bsl_r(v156, splat(if true { u32::MAX } else { 0 }), v155);
						v55 = v157;
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = i062f8de1cf671474(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v28, v32, a2);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `order_open_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5976ae3cfecfa2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	ife52b3ec5c8f1f91(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5bd39bcad519a13(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	v0 = k;
	v7 = 0u32;
	v15 = (l64(a0)[first(&v0)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0)] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v0);
		(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
		'l3: loop {
			v47 = any(&v34);
			if v47 {
				v50 = clt_r(v35, v30);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b10: {
						v55 = bsl_r(v51, v27, v36);
						v56 = add_r(v55, splat(4u32 as u32));
						v57 = mul_r(splat(5u32 as u32), v35);
						v63 = lda_u32(add64(a0, cat_w(add_r(v56, mul_r(splat(4u32 as u32), add_r(v57, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v51);
						v64 = bsl_r(v51, v63, v37);
						v66 = cne_r(v64, a2);
						v67 = and_r(v51, v66);
						v68 = bic_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v72 = bsl_r(v68, v27, v38);
							v73 = add_r(v72, splat(4u32 as u32));
							v79 = lda_u32(add64(a0, cat_w(add_r(v73, mul_r(splat(4u32 as u32), add_r(v57, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v80 = bsl_r(v68, v79, v39);
							v81 = bsl_r(v68, v27, v40);
							v82 = add_r(v81, splat(4u32 as u32));
							v88 = lda_u32(add64(a0, cat_w(add_r(v82, mul_r(splat(4u32 as u32), add_r(v57, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v89 = bsl_r(v68, v88, v41);
							v90 = bsl_r(v68, v27, v42);
							v91 = add_r(v90, splat(4u32 as u32));
							v97 = lda_u32(add64(a0, cat_w(add_r(v91, mul_r(splat(4u32 as u32), add_r(v57, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v98 = bsl_r(v68, v97, v43);
							v99 = i8e364a0a524962eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v108 = { let a = l64(v106); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v109 = bsl_r(v68, v108, v44);
							v110 = bsl_r(v68, v27, v45);
							v111 = add_r(v110, splat(4u32 as u32));
							v117 = lda_u32(add64(a0, cat_w(add_r(v111, mul_r(splat(4u32 as u32), add_r(v57, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v118 = bsl_r(v68, v117, v46);
							sta_u32(add64(a0, cat_w(add_r(v118, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v68, v109);
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v72, v80, v81, v89, v90, v98, v109, v110, v118);
							break 'b10;
						} else {
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v38, v39, v40, v41, v42, v43, v44, v45, v46);
							break 'b10;
						}
					}
					if v52 {
						v137 = bsl_r(v51, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v51, v137, v55, v64, v126, v127, v128, v129, v130, v131, v132, v133, v134);
						continue 'l3;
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
		i9806f06f1950e29d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5d791ec309f318e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v29;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

