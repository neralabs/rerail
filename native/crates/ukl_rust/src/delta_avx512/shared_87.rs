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

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4b149c39b4b6d74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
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
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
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
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = ie32ba80b4f5b4213(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1ea5df67c30c6ba2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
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

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4c7392d39ee8272(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v38: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	v7 = k;
	v38 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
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
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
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
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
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
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v159 = mul_r(v90, v158);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v163 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v142, 176);
									v166 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v142, v159), 4);
									v167 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v142, v163, v166);
									v169 = lda_u32(add64(v167, splat64(320u64 as u64)), v142);
									v170 = bsl_r(v142, v169, v92);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v92;
									break 'b23;
								}
							}
							v174 = bsl_r(v155, splat(0u32 as u32), v173);
							v175 = (l64(v111)[first(&v101)] as u64);
							v176 = (words1(v174)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v175, a3, v176);
							v178 = bic_r(v101, v59);
							v179 = any(&v178);
							if v179 {
								v182 = bsl_r(v178, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v178, v182, v140, v174);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i89f20a284dfe8dc6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4cb1d078aa96ef4(cx: Cx) {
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
	ic08a4dbb5a60fc71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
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

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4dc6438f37c9185(cx: Cx, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v50: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v5 = 0u64;
	v6 = R([vdupq_n_u32(0); 1]);
	(v13, v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat64(0u64 as u64), splat64(v5 as u64), v6);
	'l1: loop {
		'b6: {
			v18 = any(&v13);
			if v18 {
				v26 = clt_r(v14, splat(64u32 as u32));
				v27 = and_r(v13, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v27, splat64(a0 as u64));
					v32 = v31;
					v34 = cat_w(and_r(v32, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
					v38 = bsl_w(v27, orr_r(v15, shlv64(v34, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)))), v15);
					v41 = ceq_r(and_r(v32, splat(128u32 as u32)), splat(0u32 as u32));
					v42 = and_r(v27, v41);
					v43 = bsl_w(v42, v38, v16);
					v44 = orr_r(v17, v42);
					v45 = bic_r(v27, v44);
					v46 = any(&v45);
					if v46 {
						v50 = bsl_r(v45, add_r(v14, splat(7u32 as u32)), v14);
						(v13, v14, v15, v16, v17) = (v45, v50, v38, v43, v44);
						continue 'l1;
					} else {
						(v20, v21) = (v44, v43);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		'b11: {
			v22 = bic_r(v2, v20);
			v23 = any(&v22);
			if v23 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v55 = bsl_w(v22, splat64(0u64 as u64), v21);
				v58 = v55;
				break 'b11;
			} else {
				v58 = v21;
				break 'b11;
			}
		}
		return v58;
	}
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

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib51cc2a72fe138f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25700, 104);
	v75 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v77 = cne_r(v75, splat(0u32 as u32));
	v78 = bic_r(v73, v77);
	return bsl_r(v73, bsl_r(v78, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib524ca588c055094(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	v0 = k;
	v8 = (l64(a0)[first(&v0)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v0, v10);
	v12 = any(&v11);
	if v12 {
		v14 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
		v15 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
		v16 = add64(a0, splat64(344u64 as u64));
		v17 = lda_u32(v16, v0);
		v18 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v17); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v19 = lda_u32(v16, v0);
		v20 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v21 = add64(a0, splat64(248u64 as u64));
		v23 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
		v24 = i9933775d5da19263(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v21, v23, v20);
		v26 = cge_r(v14, v24);
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v33 = fla(cx.fp as u64 + 12544, 32);
				v34 = (l64(v21)[first(&v28)] as u64);
				v36 = eq64(v21, splat64(v34 as u64));
				v37 = bic_r(v28, v36);
				v38 = any(&v37);
				if v38 {
					i980db000d105f057(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, v21, v20, v14, v18);
					v42 = fla(cx.fp as u64 + 19456, 32);
					cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v28, 32);
					break 'b7;
				} else {
					i7ab273c5ff744081(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, v34, v20, v14, v18);
					v46 = fla(cx.fp as u64 + 19456, 32);
					cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 19456), iota(0), 32), &v28, 32);
					break 'b7;
				}
			}
			v49 = fla(cx.fp as u64 + 14336, 104);
			cpy(at((cx.fp as u64 + 14336), iota(0), 104), l64(v21), &v28, 104);
			v51 = fla(cx.fp as u64 + 14376, 104);
			v52 = ld_u32(((cx.fp as u64 + 14376)) as *const u8, iota(0), 104);
			v53 = fla(cx.fp as u64 + 14432, 104);
			v54 = ld_u32(((cx.fp as u64 + 14432)) as *const u8, iota(0), 104);
			i213497df171f5817(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v28, a0, v33, add_r(v52, mul_r(add_r(mul_r(add_r(mul_r(v20, v54), v18), splat(6u32 as u32)), v14), splat(128u32 as u32))));
			return ;
		} else {
			return ;
		}
	} else {
		ie6453c52c37125d5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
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

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5515b513f718250(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v16: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v141: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v16 = 0i64;
		v17 = (l64(a0)[first(&v1)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = (l64(a1)[first(&v1)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(248u64 as u64)), v1);
			v30 = add64(a1, splat64(20u64 as u64));
			v31 = lda_u32(v30, v1);
			v34 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v31, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
			(v40, v41, v42) = (v1, v34, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v40);
					if v43 {
						v70 = cgt_r(sub_r(v41, v42), splat(1u32 as u32));
						v71 = and_r(v40, v70);
						v72 = any(&v71);
						if v72 {
							v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v42, v41).0[r], vdupq_n_s32(-1))));
							v78 = lda_u32(add64(a1, splat64(24u64 as u64)), v71);
							v80 = lda_u32(add64(a1, splat64(28u64 as u64)), v71);
							v86 = lda_u32(add64(v29, cat_w(add_r(add_r(v78, mul_r(v76, v80)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
							v88 = cle_r(v86, a2);
							v89 = and_r(v71, v88);
							v90 = bic_r(v71, v88);
							v91 = bsl_r(v89, v76, v42);
							v92 = bsl_r(v90, v76, v41);
							(v40, v41, v42) = (v71, v92, v91);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v45 = mul_r(v42, splat(128u32 as u32));
					v46 = lda_u32(v30, v1);
					v47 = add_r(v45, splat(128u32 as u32));
					v49 = clt_r(v46, v47);
					v50 = bic_r(v1, v49);
					v51 = bsl_r(v50, v47, v46);
					v53 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
					v55 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
					v61 = lda_u32(add64(v29, cat_w(add_r(add_r(v53, mul_r(v42, v55)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
					v63 = cgt_r(v45, splat(0u32 as u32));
					v64 = and_r(v1, v63);
					v65 = bic_r(v1, v63);
					v66 = any(&v64);
					if v66 {
						v96 = i99d95f8decce0d4b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v64, a0, a1, sub_r(v45, splat(1u32 as u32)));
						v99 = v96;
						break 'b12;
					} else {
						v99 = splat64(v16 as u64);
						break 'b12;
					}
				}
				v100 = bsl_w(v65, splat64((0i64 as i64) as u64), v99);
				(v102, v103, v104, v105, v106, v107) = (v1, v45, v100, v61, splat(v8 as u32), v5);
				'l13: loop {
					'b18: {
						v108 = any(&v102);
						if v108 {
							v116 = clt_r(v103, v51);
							v117 = and_r(v102, v116);
							v118 = any(&v117);
							if v118 {
								v121 = i99d95f8decce0d4b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v117, a0, a1, v103);
								v122 = ceq_r(v103, splat(0u32 as u32));
								v125 = orr_r(v122, ne64(v121, v104));
								v126 = and_r(v117, v125);
								v128 = ceq_r(v105, a2);
								v129 = and_r(v126, v128);
								v130 = bsl_r(v129, v103, v106);
								v131 = orr_r(v107, v129);
								v132 = bic_r(v126, v131);
								v134 = bsl_r(v132, add_r(v105, splat(1u32 as u32)), v105);
								v135 = bic_r(v117, v131);
								v136 = bsl_w(v135, v121, v104);
								v137 = any(&v135);
								if v137 {
									v141 = bsl_r(v135, add_r(v103, splat(1u32 as u32)), v103);
									(v102, v103, v104, v105, v106, v107) = (v135, v141, v136, v134, v130, v131);
									continue 'l13;
								} else {
									(v110, v111) = (v131, v130);
									break 'b18;
								}
							} else {
								(v110, v111) = (v107, v106);
								break 'b18;
							}
						} else {
							(v110, v111) = (v107, v106);
							break 'b18;
						}
					}
					v112 = bic_r(v1, v110);
					v113 = bsl_r(v112, v51, v111);
					v38 = v113;
					break 'b4;
				}
			}
		} else {
			v36 = i629339ae083bd96c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, v21, a2);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib57a504b5852340d(cx: Cx) {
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
	ia2fd3566cc3404e2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5afc88f8c91233b(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = fla(cx.fp as u64 + 40960, 248);
		cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v13 = i1898abbde9055c6e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v14 = ge64(v13, splat64(2u64 as u64));
		v18 = and_r(v14, ge64(v13, splat64(((a1 as u64)) as u64)));
		v19 = and_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 19200, 64);
				v23 = fla(cx.fp as u64 + 21248, 64);
				v24 = (l64(v7)[first(&v19)] as u64);
				v26 = eq64(v7, splat64(v24 as u64));
				v27 = bic_r(v19, v26);
				v28 = any(&v27);
				if v28 {
					i62f933c1c568c6f8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v7, a1);
					v36 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v19, 64);
					break 'b6;
				} else {
					i9ff422664fbbd2ee(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v24, a1);
					v40 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v19, 64);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v19, 64);
			v44 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v46 = ceq_r(v44, splat(5u32 as u32));
			v47 = and_r(v19, v46);
			v48 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v47, 64);
			v31 = v47;
			break 'b5;
		} else {
			v31 = v5;
			break 'b5;
		}
	}
	v32 = bic_r(v1, v31);
	v33 = any(&v32);
	if v33 {
		'b11: {
			v51 = fla(cx.fp as u64 + 19200, 64);
			v52 = (l64(v7)[first(&v32)] as u64);
			v54 = eq64(v7, splat64(v52 as u64));
			v55 = bic_r(v32, v54);
			v56 = any(&v55);
			if v56 {
				i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v32, v7);
				v60 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v32, 64);
				break 'b11;
			} else {
				i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v32, v52);
				v64 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v32, 64);
				break 'b11;
			}
		}
		v67 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v32, 64);
		return ;
	} else {
		return ;
	}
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

/// `state_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5bd83d89db3150e(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = fla(cx.fp as u64 + 6400, 368);
				v12 = fla(cx.fp as u64 + 18176, 368);
				if v9 {
					i73e33c2777530e8a(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
					v19 = fla(cx.fp as u64 + 60928, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 60928), iota(0), 368), &v0, 368);
					break 'b6;
				} else {
					if8d42ebc3be1bcfb(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v5, a1, a2, a3);
					v23 = fla(cx.fp as u64 + 60928, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 60928), iota(0), 368), &v0, 368);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v27 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v16 = v27;
			break 'b5;
		} else {
			v14 = ie869d0dc33e15ece(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5c2f4212633805f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	v1 = k;
	v9 = (cx.fp as u64 + 6912);
	v10 = (cx.fp as u64 + 18688);
	iac605dc8f59d0b75(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 60416);
	{ let f = [(v12 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 368); }
	{ let f = [(v10 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v9 as u64) as *mut u8, 368); }
	v15 = (cx.fp as u64 + 7216);
	(((v15 as u64)) as *mut u32).write_unaligned(2u32);
	v17 = (cx.fp as u64 + 7192);
	v18 = (a2 as u64);
	(((v17 as u64)) as *mut u64).write_unaligned(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v23 = (cx.fp as u64 + 7176);
	(((v23 as u64)) as *mut i64).write_unaligned(a3);
	v25 = (cx.fp as u64 + 7184);
	(((v25 as u64)) as *mut i64).write_unaligned(a5);
	v27 = (cx.fp as u64 + 30720);
	{ let f = [(v9 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v27 as u64) as *mut u8, 368); }
	return ;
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

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5fc89da84ff7edd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	'b3: {
		v7 = k;
		v16 = fla(cx.fp as u64 + 7424, 216);
		v17 = fla(cx.fp as u64 + 14336, 216);
		i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, a1, a2, true);
		v19 = fla(cx.fp as u64 + 60416, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v7, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v7, 216);
		v22 = fla(cx.fp as u64 + 21248, 64);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v24);
		v26 = fla(cx.fp as u64 + 7636, 216);
		v27 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v28 = fla(cx.fp as u64 + 23296, 64);
		v30 = splat(if ((v25 == v25)) { u32::MAX } else { 0 });
		v31 = bic_r(v7, v30);
		v32 = any(&v31);
		if v32 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, splat64(v25 as u64), v27);
			v35 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v25, v27);
			v39 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v7, 64);
		v43 = (((v23 as u64)) as *const u32).read_unaligned();
		v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v43);
		v45 = fla(cx.fp as u64 + 40448, 64);
		cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v7, 64);
		v47 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
		v49 = lda_u32(add64(v47, splat64(8u64 as u64)), v7);
		v51 = cne_r(v49, splat(0u32 as u32));
		v52 = and_r(v7, v51);
		v53 = bic_r(v7, v52);
		v54 = any(&v53);
		if v54 {
			'b9: {
				v56 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v53, 64);
				v58 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v60 = lda_u32(add64(v58, splat64(0u64 as u64)), v53);
				v61 = add64(v56, splat64(24u64 as u64));
				v62 = lda_u32(v61, v53);
				v64 = cge_r(v62, v60);
				v65 = and_r(v53, v64);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					v72 = mul_r(splat(16u32 as u32), v62);
					sta_u32(v61, v66, v72);
					v74 = add64(v56, splat64(28u64 as u64));
					v75 = lda_u32(v74, v66);
					sta_u32(v74, v66, eor_r(v75, splat(1u32 as u32)));
					v79 = bsl_r(v66, clt_r(v72, v60), splat(if false { u32::MAX } else { 0 }));
					v82 = v79;
					break 'b9;
				} else {
					v82 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			'b12: {
				v83 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v84 = fla(cx.fp as u64 + 26112, 216);
				v85 = (l64(v16)[first(&v53)] as u64);
				v87 = eq64(v16, splat64(v85 as u64));
				v88 = bic_r(v53, v87);
				v89 = any(&v88);
				if v89 {
					i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v16);
					v92 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b12;
				} else {
					i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v85);
					v96 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b12;
				}
			}
			'b15: {
				v99 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
				v100 = fla(cx.fp as u64 + 33024, 216);
				if v89 {
					i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v16);
					v103 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b15;
				} else {
					i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v85);
					v107 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b15;
				}
			}
			'b18: {
				v111 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v53, 64);
				v114 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v53);
				v117 = mul_r(v112, v116);
				v118 = add64(v83, splat64(32u64 as u64));
				v119 = lda_u32(v118, v53);
				v121 = cge_r(v119, v117);
				v122 = and_r(v53, v121);
				v123 = bic_r(v53, v122);
				v124 = any(&v123);
				if v124 {
					v126 = mul_r(splat(16u32 as u32), v119);
					sta_u32(v118, v123, v126);
					v128 = add64(v83, splat64(36u64 as u64));
					v129 = lda_u32(v128, v123);
					sta_u32(v128, v123, eor_r(v129, splat(1u32 as u32)));
					v133 = bsl_r(v123, clt_r(v126, v117), splat(if false { u32::MAX } else { 0 }));
					v136 = v133;
					break 'b18;
				} else {
					v136 = splat(if false { u32::MAX } else { 0 });
					break 'b18;
				}
			}
			v138 = bsl_r(v53, orr_r(v82, v136), splat(if false { u32::MAX } else { 0 }));
			v70 = v138;
			break 'b8;
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v70;
}

