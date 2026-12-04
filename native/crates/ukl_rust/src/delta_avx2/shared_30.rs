//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a5504aeeadffa93(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v12: R<1>;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v96: u64;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v149: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v151: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v152: R<1>;
	let mut v228: u32;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v233: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v185: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v240: bool;
	let mut v248: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: u64;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v284: R<1>;
	let mut v299: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v301: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v364: bool;
	let mut v324: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v366: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v393: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v402: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v395: R<1>;
	let mut v467: R<2>;
	let mut v469: u64;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v482: R<1>;
	let mut v410: R<2>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: u64;
	let mut v424: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: u64;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v428: R<1>;
	let mut v432: u32;
	let mut v433: u32;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v520: bool;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v522: R<1>;
	let mut v441: R<1>;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v555: bool;
	let mut v564: u32;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v557: R<1>;
	let mut v572: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: u64;
	let mut v586: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v590: R<1>;
	let mut v595: R<1>;
	let mut v611: u32;
	let mut v604: R<2>;
	let mut v597: R<2>;
	let mut v598: u32;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v607: R<2>;
	let mut v609: R<1>;
	let mut v627: R<1>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v617: u32;
	let mut v620: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				'b8: {
					v44 = fla(cx.fp as u64 + 768, 80);
					v45 = fla(cx.fp as u64 + 3328, 80);
					v47 = splat(if ((a0 == a0)) { u32::MAX } else { 0 });
					v48 = bic_r(v40, v47);
					v49 = any(&v48);
					if v49 {
						i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, splat64(a0 as u64), v34);
						v53 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v40, 80);
						break 'b8;
					} else {
						if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
						v57 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v40, 80);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v40, 80);
				v61 = fla(cx.fp as u64 + 816, 80);
				v62 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
				v63 = fla(cx.fp as u64 + 812, 80);
				v64 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
				v65 = sub_r(v62, v64);
				v66 = fla(cx.fp as u64 + 820, 80);
				v67 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
				v68 = bsl_r(v40, v67, v34);
				v69 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64 + 768), iota(0), 80); core::ptr::copy(f[first(&v40)] as *const u8, (v69 as u64) as *mut u8, 80); }
				v72 = ceq_r(v65, splat(0u32 as u32));
				v73 = and_r(v40, v72);
				v74 = bic_r(v40, v73);
				v75 = any(&v74);
				if v75 {
					'b15: {
						v77 = fla(cx.fp as u64 + 832, 80);
						v78 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v79 = v78;
						v80 = and_r(v74, v79);
						v81 = any(&v80);
						if v81 {
							'b16: {
								v84 = a0.wrapping_add(304u64);
								v85 = (((v84 as u64)) as *const u32).read_unaligned();
								if ((v85 != 0u32)) {
									v94 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
									v96 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v104 = lda_u64(add64(v94, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v96.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v80);
									v107 = v104;
									break 'b16;
								} else {
									v107 = splat64(0u64 as u64);
									break 'b16;
								}
							}
							v109 = eq64(v107, splat64(0u64 as u64));
							v110 = and_r(v80, v109);
							v112 = bsl_r(v110, add_r(v35, v65), v35);
							v113 = orr_r(v73, v110);
							v114 = bic_r(v80, v113);
							v115 = any(&v114);
							if v115 {
								v117 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v119 = lda_u32(add64(v117, splat64(632u64 as u64)), v114);
								v121 = v107;
								v128 = mul64(shr64(add64(add64(v121, mul64(splat64(4u64 as u64), add64(cat_w(v119, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v129 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v130 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v114, splat64(a0 as u64), 0u32);
								v143 = lda_u32(add64(v129, add64(v107, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v130, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v119)), R([vdupq_n_u32(0); 1])))), v114);
								(v146, v147, v148) = (v114, v143, v112);
								'l23: loop {
									'b31: {
										v149 = any(&v146);
										if v149 {
											v155 = cne_r(v147, splat(0u32 as u32));
											v156 = and_r(v146, v155);
											v157 = any(&v156);
											if v157 {
												'b38: {
													v160 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v162 = sub_r(add_r(v160, v147), splat(1u32 as u32));
													v163 = (((v84 as u64)) as *const u32).read_unaligned();
													v164 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v156, splat64(a0 as u64), v44, v162, splat(v163 as u32));
													v165 = ceq_r(v164, splat((0i64 as i32) as u32));
													v166 = v165;
													v167 = and_r(v156, v166);
													v168 = any(&v167);
													if v168 {
														v171 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v174 = id1dd0df613587eeb(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v167, splat64(a0 as u64), v44, sub_r(add_r(v171, v147), splat(1u32 as u32)));
														v176 = bsl_r(v167, ceq_r(v174, R([vdupq_n_u32(0); 1])), v165);
														v179 = v176;
														break 'b38;
													} else {
														v179 = v165;
														break 'b38;
													}
												}
												v180 = v179;
												v181 = and_r(v156, v180);
												v183 = bsl_r(v181, add_r(v148, splat(1u32 as u32)), v148);
												if v157 {
													v185 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
													v192 = lda_u32(add64(v185, add64(v128, cat_w(mul_r(splat(4u32 as u32), sub_r(v147, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v156);
													v193 = bsl_r(v156, v192, v147);
													(v146, v147, v148) = (v156, v193, v183);
													continue 'l23;
												} else {
													v151 = v183;
													break 'b31;
												}
											} else {
												v151 = v148;
												break 'b31;
											}
										} else {
											v151 = v148;
											break 'b31;
										}
									}
									v152 = orr_r(v113, v114);
									(v89, v90) = (v152, v151);
									break 'b15;
								}
							} else {
								(v89, v90) = (v113, v112);
								break 'b15;
							}
						} else {
							(v89, v90) = (v73, v35);
							break 'b15;
						}
					}
					v91 = bic_r(v74, v89);
					v92 = any(&v91);
					if v92 {
						'b24: {
							v196 = a0.wrapping_add(304u64);
							v197 = (((v196 as u64)) as *const u32).read_unaligned();
							v198 = (v197 != 0u32);
							if v198 {
								v201 = i72926c7e3410c485(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v91, splat64(a0 as u64), v34);
								v203 = bsl_r(v91, ceq_r(v201, R([vdupq_n_u32(0); 1])), splat(if v198 { u32::MAX } else { 0 }));
								v206 = v203;
								break 'b24;
							} else {
								v206 = splat(if v198 { u32::MAX } else { 0 });
								break 'b24;
							}
						}
						v207 = v206;
						v208 = and_r(v91, v207);
						v209 = orr_r(v89, v208);
						v210 = bic_r(v91, v209);
						v211 = any(&v210);
						if v211 {
							v213 = ib845692c5d041b00(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v210, splat64(a0 as u64), v44);
							v214 = v213;
							v215 = and_r(v210, v214);
							v216 = a0.wrapping_add(332u64);
							v217 = (((base_on(&v215, (v216 as u64)) as u64)) as *const u32).read_unaligned();
							v218 = a0.wrapping_add(328u64);
							v219 = (((base_on(&v215, (v218 as u64)) as u64)) as *const u32).read_unaligned();
							v222 = bsl_r(v215, add_r(v90, splat(v217.wrapping_sub(v219) as u32)), v90);
							v223 = orr_r(v209, v215);
							v224 = bic_r(v210, v223);
							v225 = any(&v224);
							if v225 {
								v228 = (((v196 as u64)) as *const u32).read_unaligned();
								if ((v228 == 0u32)) {
									v233 = bsl_r(v224, add_r(v222, v65), v222);
									(v33, v34, v35) = (v40, v68, v233);
									continue 'l1;
								} else {
									if v225 {
										(v238, v239) = (v224, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v240 = any(&v238);
												if v240 {
													'b49: {
														v248 = (((v196 as u64)) as *const u32).read_unaligned();
														v249 = clt_r(v239, splat(v248 as u32));
														v250 = v249;
														v251 = and_r(v238, v250);
														v252 = fla(cx.fp as u64 + 824, 80);
														v253 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
														v255 = and_r(v249, clt_r(v239, v253));
														v256 = v255;
														v257 = and_r(v238, v256);
														v258 = any(&v257);
														if v258 {
															v261 = fla(cx.fp as u64 + 792, 80);
															v262 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
															v265 = lda_u8(add64(v262, cat_w(v239, R([vdupq_n_u32(0); 1]))), v257);
															v266 = v265;
															v268 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v275 = bsl_r(v257, ceq_r(v266, and_r((lo::<1, 2>(shrv64(splat64(v268 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v239), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v255);
															v278 = v275;
															break 'b49;
														} else {
															v278 = v255;
															break 'b49;
														}
													}
													v279 = v278;
													v280 = and_r(v238, v279);
													v281 = any(&v280);
													if v281 {
														v284 = bsl_r(v280, add_r(v239, splat(1u32 as u32)), v239);
														(v238, v239) = (v280, v284);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v242 = (((v196 as u64)) as *const u32).read_unaligned();
												v244 = ceq_r(v239, splat(v242 as u32));
												v245 = and_r(v224, v244);
												v246 = any(&v245);
												if v246 {
													v287 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v288 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
													(v296, v297, v298) = (v245, v287, v288);
													'l54: loop {
														'b62: {
															v299 = any(&v296);
															if v299 {
																v304 = clt_r(v297, v298);
																v305 = and_r(v296, v304);
																v306 = any(&v305);
																if v306 {
																	v310 = R(core::array::from_fn(|r| vshlq_u32(add_r(v297, v298).0[r], vdupq_n_s32(-1))));
																	v311 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v305, splat64(a0 as u64), v44, v310, v239);
																	v313 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v314 = and_r(v305, v313);
																	v315 = bic_r(v305, v313);
																	v317 = bsl_r(v314, add_r(v310, splat(1u32 as u32)), v297);
																	v318 = bsl_r(v315, v310, v298);
																	(v296, v297, v298) = (v305, v317, v318);
																	continue 'l54;
																} else {
																	break 'b62;
																}
															} else {
																break 'b62;
															}
														}
														v301 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v321, v322, v323) = (v245, v297, v301);
														'l64: loop {
															'b74: {
																v324 = any(&v321);
																if v324 {
																	v332 = clt_r(v322, v323);
																	v333 = and_r(v321, v332);
																	v334 = any(&v333);
																	if v334 {
																		v338 = R(core::array::from_fn(|r| vshlq_u32(add_r(v322, v323).0[r], vdupq_n_s32(-1))));
																		v339 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v333, splat64(a0 as u64), v44, v338, v239);
																		v341 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v339.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v342 = and_r(v333, v341);
																		v343 = bic_r(v333, v341);
																		v345 = bsl_r(v342, add_r(v338, splat(1u32 as u32)), v322);
																		v346 = bsl_r(v343, v338, v323);
																		(v321, v322, v323) = (v333, v345, v346);
																		continue 'l64;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v328 = bsl_r(v245, add_r(v222, sub_r(v322, v297)), v222);
															v329 = orr_r(v223, v245);
															(v291, v292) = (v329, v328);
															break 'b55;
														}
													}
												} else {
													(v291, v292) = (v223, v222);
													break 'b55;
												}
											}
											v293 = bic_r(v224, v291);
											v294 = any(&v293);
											if v294 {
												v349 = fla(cx.fp as u64 + 9216, 80);
												cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v293, 80);
												v351 = fla(cx.fp as u64 + 9280, 80);
												v352 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v353 = v352;
												v354 = bic_r(v293, v353);
												v355 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
												v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
												v358 = bsl_r(v354, v357, splat(0u32 as u32));
												(v361, v362, v363) = (v293, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l63: loop {
													'b71: {
														v364 = any(&v361);
														if v364 {
															v368 = clt_r(v362, v358);
															v371 = and_r(v368, ceq_r(v363, splat(4294967295u32 as u32)));
															v372 = and_r(v361, v371);
															v373 = any(&v372);
															if v373 {
																v376 = (words1(v362)[first(&v372)] as u32);
																v377 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v372, v44, v376);
																v379 = lda_u32(add64(v377, splat64(4u64 as u64)), v372);
																v380 = ceq_r(v379, splat(2u32 as u32));
																v381 = v380;
																v382 = and_r(v372, v381);
																v384 = lda_u32(add64(v377, splat64(0u64 as u64)), v382);
																v385 = (((base_on(&v382, (v196 as u64)) as u64)) as *const u32).read_unaligned();
																v387 = and_r(v380, cge_r(v384, splat(v385 as u32)));
																(v390, v391, v392) = (v372, splat(0u32 as u32), v387);
																'l75: loop {
																	'b84: {
																		v393 = any(&v390);
																		if v393 {
																			v402 = (((v196 as u64)) as *const u32).read_unaligned();
																			v405 = and_r(clt_r(v391, splat(v402 as u32)), v392);
																			v406 = and_r(v390, v405);
																			v407 = any(&v406);
																			if v407 {
																				v410 = add64(v377, splat64(8u64 as u64));
																				v414 = lda_u16(add64(v410, cat_w(mul_r(splat(2u32 as u32), v391), R([vdupq_n_u32(0); 1]))), v406);
																				v415 = v414;
																				v417 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v424 = bsl_r(v406, ceq_r(v415, and_r((lo::<1, 2>(shrv64(splat64(v417 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v391), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v392);
																				if v407 {
																					v428 = bsl_r(v406, add_r(v391, splat(1u32 as u32)), v391);
																					(v390, v391, v392) = (v406, v428, v424);
																					continue 'l75;
																				} else {
																					v395 = v424;
																					break 'b84;
																				}
																			} else {
																				v395 = v392;
																				break 'b84;
																			}
																		} else {
																			v395 = v392;
																			break 'b84;
																		}
																	}
																	'b95: {
																		v397 = ceq_r(v395, R([vdupq_n_u32(0); 1]));
																		v398 = and_r(v372, v397);
																		v399 = bic_r(v372, v398);
																		v400 = any(&v399);
																		if v400 {
																			i8349e816c9237148(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v399, splat64(a0 as u64), v377);
																			v432 = (((v216 as u64)) as *const u32).read_unaligned();
																			v433 = (((v218 as u64)) as *const u32).read_unaligned();
																			v435 = bsl_r(v399, splat(v432.wrapping_sub(v433) as u32), v363);
																			v438 = v435;
																			break 'b95;
																		} else {
																			v438 = v363;
																			break 'b95;
																		}
																	}
																	if v373 {
																		v441 = bsl_r(v372, add_r(v362, splat(1u32 as u32)), v362);
																		(v361, v362, v363) = (v372, v441, v438);
																		continue 'l63;
																	} else {
																		v366 = v438;
																		break 'b71;
																	}
																}
															} else {
																v366 = v363;
																break 'b71;
															}
														} else {
															v366 = v363;
															break 'b71;
														}
													}
													if v294 {
														'b87: {
															v444 = ceq_r(v366, splat(4294967295u32 as u32));
															v445 = v444;
															v446 = and_r(v293, v445);
															v447 = (((base_on(&v446, (v196 as u64)) as u64)) as *const u32).read_unaligned();
															v449 = and_r(v444, splat(if ((v447 == 1u32)) { u32::MAX } else { 0 }));
															v450 = v449;
															v451 = and_r(v293, v450);
															v452 = fla(cx.fp as u64 + 800, 80);
															v453 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
															v455 = and_r(v449, ne64(v453, splat64(0u64 as u64)));
															v456 = v455;
															v457 = and_r(v293, v456);
															v458 = fla(cx.fp as u64 + 808, 80);
															v459 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
															v462 = and_r(v455, cne_r(v459, splat(2u32 as u32)));
															v463 = and_r(v293, v462);
															v464 = any(&v463);
															if v464 {
																v467 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v469 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v473 = iba8ab1eae14dbad9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v463, v467, splat(((((v469.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v475 = v473;
																v477 = ne64(v475, splat64(0u64 as u64));
																v478 = and_r(v463, v477);
																v479 = any(&v478);
																if v479 {
																	'b96: {
																		v492 = fla(cx.fp as u64 + 7168, 8);
																		v493 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, splat64(a0 as u64), 0u32);
																		v494 = fla(cx.fp as u64 + 7424, 8);
																		v495 = (l64(v475)[first(&v478)] as u64);
																		v497 = eq64(v475, splat64(v495 as u64));
																		v498 = bic_r(v478, v497);
																		v499 = any(&v498);
																		if v499 {
																			if60bc7b92c40ba46(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, v475, v493);
																			v503 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v478, 8);
																			break 'b96;
																		} else {
																			i1e872a418f1f20b6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, v495, v493);
																			v507 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v478, 8);
																			break 'b96;
																		}
																	}
																	cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v478, 8);
																	v511 = fla(cx.fp as u64 + 7172, 8);
																	v512 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																	v513 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																	v515 = bsl_r(v478, sub_r(v512, v513), v366);
																	v482 = v515;
																	break 'b87;
																} else {
																	v482 = v366;
																	break 'b87;
																}
															} else {
																v482 = v366;
																break 'b87;
															}
														}
														cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v293, 80);
														v484 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v485 = v484;
														v486 = bic_r(v293, v485);
														v487 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
														v489 = lda_u32(add64(v487, splat64(36u64 as u64)), v486);
														v490 = bsl_r(v486, v489, splat(0u32 as u32));
														(v517, v518, v519) = (v293, splat(0u32 as u32), v482);
														'l94: loop {
															'b103: {
																v520 = any(&v517);
																if v520 {
																	v530 = clt_r(v518, v490);
																	v533 = and_r(v530, ceq_r(v519, splat(4294967295u32 as u32)));
																	v534 = and_r(v517, v533);
																	v535 = any(&v534);
																	if v535 {
																		v538 = (words1(v518)[first(&v534)] as u32);
																		v539 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v534, v44, v538);
																		v541 = lda_u32(add64(v539, splat64(4u64 as u64)), v534);
																		v542 = ceq_r(v541, splat(0u32 as u32));
																		v543 = v542;
																		v544 = and_r(v534, v543);
																		v546 = lda_u32(add64(v539, splat64(0u64 as u64)), v544);
																		v547 = (((base_on(&v544, (v196 as u64)) as u64)) as *const u32).read_unaligned();
																		v549 = and_r(v542, ceq_r(v546, splat(v547 as u32)));
																		(v552, v553, v554) = (v534, splat(0u32 as u32), v549);
																		'l104: loop {
																			'b109: {
																				v555 = any(&v552);
																				if v555 {
																					v564 = (((v196 as u64)) as *const u32).read_unaligned();
																					v567 = and_r(clt_r(v553, splat(v564 as u32)), v554);
																					v568 = and_r(v552, v567);
																					v569 = any(&v568);
																					if v569 {
																						v572 = add64(v539, splat64(8u64 as u64));
																						v576 = lda_u16(add64(v572, cat_w(mul_r(splat(2u32 as u32), v553), R([vdupq_n_u32(0); 1]))), v568);
																						v577 = v576;
																						v579 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v586 = bsl_r(v568, ceq_r(v577, and_r((lo::<1, 2>(shrv64(splat64(v579 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v553), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v554);
																						if v569 {
																							v590 = bsl_r(v568, add_r(v553, splat(1u32 as u32)), v553);
																							(v552, v553, v554) = (v568, v590, v586);
																							continue 'l104;
																						} else {
																							v557 = v586;
																							break 'b109;
																						}
																					} else {
																						v557 = v554;
																						break 'b109;
																					}
																				} else {
																					v557 = v554;
																					break 'b109;
																				}
																			}
																			'b116: {
																				v559 = ceq_r(v557, R([vdupq_n_u32(0); 1]));
																				v560 = and_r(v534, v559);
																				v561 = bic_r(v534, v560);
																				v562 = any(&v561);
																				if v562 {
																					'b119: {
																						if v562 {
																							v611 = (((v196 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v611)) {
																								(v597, v598) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l122: loop {
																									v599 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																									v600 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, splat64(a0 as u64), v598);
																									v602 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, v599, 0u32, v597, v600);
																									if v562 {
																										v617 = v598.wrapping_add(1u32);
																										if v562 {
																											v620 = (((v196 as u64)) as *const u32).read_unaligned();
																											if ((v617 < v620)) {
																												(v597, v598) = (v602, v617);
																												continue 'l122;
																											} else {
																												v604 = v602;
																												break 'b119;
																											}
																										} else {
																											v604 = v602;
																											break 'b119;
																										}
																									} else {
																										v604 = v602;
																										break 'b119;
																									}
																								}
																							} else {
																								v604 = splat64(2611923443488327891u64 as u64);
																								break 'b119;
																							}
																						} else {
																							v604 = splat64(2611923443488327891u64 as u64);
																							break 'b119;
																						}
																					}
																					v605 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																					v606 = (words1(v518)[first(&v561)] as u32);
																					v607 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, v605, 0u32, v606, v604);
																					v609 = bsl_r(v561, (lo::<1, 2>(v607)), v519);
																					v595 = v609;
																					break 'b116;
																				} else {
																					v595 = v519;
																					break 'b116;
																				}
																			}
																			if v535 {
																				v627 = bsl_r(v534, add_r(v518, splat(1u32 as u32)), v518);
																				(v517, v518, v519) = (v534, v627, v595);
																				continue 'l94;
																			} else {
																				v522 = v595;
																				break 'b103;
																			}
																		}
																	} else {
																		v522 = v519;
																		break 'b103;
																	}
																} else {
																	v522 = v519;
																	break 'b103;
																}
															}
															v524 = ceq_r(v522, splat(4294967295u32 as u32));
															v525 = bic_r(v293, v524);
															v528 = bsl_r(v293, add_r(v292, bsl_r(v525, v522, v65)), v292);
															(v33, v34, v35) = (v40, v68, v528);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v68, v292);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v68, v292);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v68, v222);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v68, v222);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v68, v90);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v68, v90);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v68, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a7541f60362b280(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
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
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `own_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a93b96dbfff435d(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v44: R<2>;
	v3 = k;
	v13 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla(cx.fp as u64 + 7168, 248);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 7176, 248);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 7184, 248);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 7188, 248);
	v30 = fla(cx.fp as u64 + 15104, 64);
	i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, v13);
	v32 = fla(cx.fp as u64 + 28672, 64);
	cpy(at((cx.fp as u64 + 15104), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
	v35 = ld_u32(((cx.fp as u64 + 15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 7192, 248);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64 + 7168).wrapping_add(32u64), iota(0), 248), [(a0 as u64); 8], &v3, 216);
	v44 = fla(cx.fp as u64 + 17408, 248);
	cpy(at((cx.fp as u64 + 17408), iota(0), 248), at((cx.fp as u64 + 7168), iota(0), 248), &v3, 248);
	return ;
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a97e3440db9c17e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4aa7c47ea95833ca(cx: Cx) {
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
	ic4e06c0ef2ac8951(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4aab9a0ed5fc5b64(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v47: R<1>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v168: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v170: R<1>;
	let mut v186: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v204: R<1>;
	let mut v208: R<1>;
	'b5: {
		v7 = k;
		v21 = (l64(a0)[first(&v7)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = ceq_r(a2, splat(0u32 as u32));
			v29 = and_r(v7, v28);
			v30 = bic_r(v7, v29);
			v31 = any(&v30);
			if v31 {
				v38 = lda_u32(add64(a0, splat64(56u64 as u64)), v30);
				v39 = cle_r(a2, v38);
				(v42, v43, v44) = (v30, splat(0u32 as u32), v39);
				'l6: loop {
					'b11: {
						v45 = any(&v42);
						if v45 {
							v57 = and_r(clt_r(v43, a2), v44);
							v58 = and_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = lda_u64(add64(a0, splat64(24u64 as u64)), v58);
								v66 = lda_u8(add64(v63, cat_w(v43, R([vdupq_n_u32(0); 1]))), v58);
								v67 = v66;
								v74 = bsl_r(v58, ceq_r(v67, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v44);
								v75 = bic_r(v58, v29);
								v76 = any(&v75);
								if v76 {
									v80 = bsl_r(v75, add_r(v43, splat(1u32 as u32)), v43);
									(v42, v43, v44) = (v75, v80, v74);
									continue 'l6;
								} else {
									v47 = v74;
									break 'b11;
								}
							} else {
								v47 = v44;
								break 'b11;
							}
						} else {
							v47 = v44;
							break 'b11;
						}
					}
					v48 = v47;
					v49 = and_r(v30, v48);
					v50 = bsl_r(v49, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v51 = orr_r(v29, v49);
					v52 = bic_r(v30, v51);
					v53 = any(&v52);
					if v53 {
						'b18: {
							v83 = ceq_r(a2, splat(1u32 as u32));
							v84 = v83;
							v85 = and_r(v52, v84);
							v86 = add64(a0, splat64(32u64 as u64));
							v87 = lda_u64(v86, v85);
							v89 = and_r(v83, ne64(v87, splat64(0u64 as u64)));
							v90 = v89;
							v91 = and_r(v52, v90);
							v93 = lda_u32(add64(a0, splat64(40u64 as u64)), v91);
							v95 = and_r(v89, cne_r(v93, splat(2u32 as u32)));
							v96 = v95;
							v97 = and_r(v52, v96);
							v98 = any(&v97);
							if v98 {
								v101 = lda_u64(v86, v97);
								v104 = iba8ab1eae14dbad9(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v97, v101, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
								v106 = bsl_r(v97, ne64(v104, splat64(0u64 as u64)), v95);
								v109 = v106;
								break 'b18;
							} else {
								v109 = v95;
								break 'b18;
							}
						}
						v110 = v109;
						v111 = and_r(v52, v110);
						v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v50);
						v113 = orr_r(v51, v111);
						v114 = bic_r(v52, v113);
						v115 = any(&v114);
						if v115 {
							v118 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v114), R([vdupq_n_u32(0); 1]));
							v119 = v118;
							v120 = bic_r(v114, v119);
							v121 = lda_u64(a0, v120);
							v123 = lda_u32(add64(v121, splat64(36u64 as u64)), v120);
							v124 = bsl_r(v120, v123, splat(0u32 as u32));
							(v127, v128, v129, v130) = (v114, splat(0u32 as u32), v113, v112);
							'l21: loop {
								'b26: {
									v131 = any(&v127);
									if v131 {
										v139 = clt_r(v128, v124);
										v140 = and_r(v127, v139);
										v141 = any(&v140);
										if v141 {
											v144 = (words1(v128)[first(&v140)] as u32);
											v145 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v140, a0, v144);
											v147 = lda_u32(add64(v145, splat64(0u64 as u64)), v140);
											v149 = lda_u32(add64(v145, splat64(4u64 as u64)), v140);
											v150 = ceq_r(v149, splat(2u32 as u32));
											v153 = orr_r(v150, ceq_r(v149, splat(3u32 as u32)));
											v154 = bic_r(v140, v153);
											v156 = and_r(cge_r(v147, a2), splat(1));
											v157 = ceq_r(v149, splat(0u32 as u32));
											v162 = cne_r(bsl_r(v154, and_r(and_r(v157, ceq_r(v147, a2)), splat(1)), v156), R([vdupq_n_u32(0); 1]));
											(v165, v166, v167) = (v140, splat(0u32 as u32), v162);
											'l27: loop {
												'b32: {
													v168 = any(&v165);
													if v168 {
														v181 = and_r(clt_r(v166, a2), v167);
														v182 = and_r(v165, v181);
														v183 = any(&v182);
														if v183 {
															v186 = add64(v145, splat64(8u64 as u64));
															v190 = lda_u16(add64(v186, cat_w(mul_r(splat(2u32 as u32), v166), R([vdupq_n_u32(0); 1]))), v182);
															v191 = v190;
															v198 = bsl_r(v182, ceq_r(v191, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v166), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v167);
															v199 = bic_r(v182, v129);
															v200 = any(&v199);
															if v200 {
																v204 = bsl_r(v199, add_r(v166, splat(1u32 as u32)), v166);
																(v165, v166, v167) = (v199, v204, v198);
																continue 'l27;
															} else {
																v170 = v198;
																break 'b32;
															}
														} else {
															v170 = v167;
															break 'b32;
														}
													} else {
														v170 = v167;
														break 'b32;
													}
												}
												v171 = bic_r(v140, v129);
												v172 = v170;
												v173 = and_r(v171, v172);
												v174 = bsl_r(v173, splat(if true { u32::MAX } else { 0 }), v130);
												v175 = orr_r(v129, v173);
												v176 = bic_r(v140, v175);
												v177 = any(&v176);
												if v177 {
													v208 = bsl_r(v176, add_r(v128, splat(1u32 as u32)), v128);
													(v127, v128, v129, v130) = (v176, v208, v175, v174);
													continue 'l21;
												} else {
													(v133, v134) = (v175, v174);
													break 'b26;
												}
											}
										} else {
											(v133, v134) = (v129, v130);
											break 'b26;
										}
									} else {
										(v133, v134) = (v129, v130);
										break 'b26;
									}
								}
								v135 = bic_r(v114, v133);
								v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v134);
								v35 = v136;
								break 'b5;
							}
						} else {
							v35 = v112;
							break 'b5;
						}
					} else {
						v35 = v50;
						break 'b5;
					}
				}
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = i4fc6a3cb91d8e305(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v21, a1, a2);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4adf5c39de96460e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v203: u64;
	let mut v204: R<2>;
	let mut v206: R<1>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 55808);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla(cx.fp as u64 + 19968, 216);
				v113 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v67, v70, true);
				v115 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v100, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v100, 216);
				v118 = fla(cx.fp as u64 + 33792, 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v120);
				v122 = fla(cx.fp as u64 + 20180, 216);
				v123 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v124 = fla(cx.fp as u64 + 35840, 64);
				v126 = splat(if ((v121 == v121)) { u32::MAX } else { 0 });
				v127 = bic_r(v100, v126);
				v128 = any(&v127);
				if v128 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, splat64(v121 as u64), v123);
					v132 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v100, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v121, v123);
					v136 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v100, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v100, 64);
				v140 = (((v119 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v140);
				v142 = fla(cx.fp as u64 + 20144, 216);
				v143 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
				v145 = lda_u32(add64(v143, splat64(340u64 as u64)), v100);
				v148 = bsl_r(v100, cne_r(v145, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
				v149 = and_r(v100, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v149, 64);
					v154 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v159 = fla(cx.fp as u64 + 38912, 64);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v100, 64);
				v161 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v163 = lda_u32(add64(v161, splat64(8u64 as u64)), v100);
				v166 = ceq_r(cne_r(v163, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v167 = and_r(v100, v166);
				v168 = any(&v167);
				if v168 {
					i1e16c11b65f281b3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v167, v112, v141);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v174 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v174);
				i05b0bb33a6aa88d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v112, v118, v141, v175);
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v100, 64);
				v178 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v180 = lda_u32(add64(v178, splat64(8u64 as u64)), v100);
				v183 = ceq_r(cne_r(v180, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v184 = and_r(v100, v183);
				v185 = any(&v184);
				if v185 {
					v187 = v78.wrapping_add(372u64);
					v189 = (((v141.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v187 as u64)) as *mut u32).write_unaligned(((v189 as u32)));
					break 'b22;
				} else {
					break 'b22;
				}
			}
			cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v100, 64);
			v195 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
			v197 = lda_u32(add64(v195, splat64(8u64 as u64)), v100);
			v199 = cne_r(v197, splat(0u32 as u32));
			v200 = and_r(v100, v199);
			v201 = any(&v200);
			if v201 {
				v203 = v78.wrapping_add(360u64);
				v204 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(8u64 as u64)), v200);
				(((v203 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v206))[last(&v200)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b113d967f0cd1af(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v63: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v65: R<1>;
	let mut v123: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v114: R<1>;
	let mut v137: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v150: bool;
	let mut v110: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v152: R<1>;
	let mut v201: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v179: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v195: R<1>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v191: R<1>;
	let mut v235: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v253: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v255: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v275: R<2>;
	let mut v280: R<2>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v20 = (l64(a0)[first(&v3)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = (l64(a1)[first(&v3)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v3)] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			(v41, v42, v43, v44) = (v3, splat(0u32 as u32), v10, splat(if v18 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v45 = any(&v41);
					if v45 {
						v53 = clt_r(v42, a5);
						v54 = and_r(v41, v53);
						v55 = any(&v54);
						if v55 {
							(v60, v61, v62) = (v54, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l10: loop {
								'b18: {
									v63 = any(&v60);
									if v63 {
										v75 = clt_r(v61, splat(4u32 as u32));
										v76 = and_r(v60, v75);
										v77 = any(&v76);
										if v77 {
											'b28: {
												v80 = v62;
												v81 = and_r(v76, v80);
												v82 = any(&v81);
												if v82 {
													v86 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v42));
													v87 = mul_r(splat(8u32 as u32), v61);
													v91 = lda_u64(add64(a1, cat_w(add_r(v86, v87), R([vdupq_n_u32(0); 1]))), v81);
													v92 = v91;
													v98 = lda_u64(add64(a1, cat_w(add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v87), R([vdupq_n_u32(0); 1]))), v81);
													v101 = bsl_r(v81, eq64(v92, v98), v62);
													v104 = v101;
													break 'b28;
												} else {
													v104 = v62;
													break 'b28;
												}
											}
											v105 = bsl_r(v76, v104, v62);
											v106 = bic_r(v76, v43);
											v107 = any(&v106);
											if v107 {
												v110 = bsl_r(v106, add_r(v61, splat(1u32 as u32)), v61);
												(v60, v61, v62) = (v106, v110, v105);
												continue 'l10;
											} else {
												v65 = v105;
												break 'b18;
											}
										} else {
											v65 = v62;
											break 'b18;
										}
									} else {
										v65 = v62;
										break 'b18;
									}
								}
								v66 = bic_r(v54, v43);
								v67 = v65;
								v68 = and_r(v66, v67);
								v69 = bsl_r(v68, splat(if false { u32::MAX } else { 0 }), v44);
								v70 = orr_r(v43, v68);
								v71 = bic_r(v54, v70);
								v72 = any(&v71);
								if v72 {
									v114 = bsl_r(v71, add_r(v42, splat(1u32 as u32)), v42);
									(v41, v42, v43, v44) = (v71, v114, v70, v69);
									continue 'l3;
								} else {
									(v47, v48) = (v70, v69);
									break 'b9;
								}
							}
						} else {
							(v47, v48) = (v43, v44);
							break 'b9;
						}
					} else {
						(v47, v48) = (v43, v44);
						break 'b9;
					}
				}
				v49 = bic_r(v3, v47);
				v50 = any(&v49);
				if v50 {
					(v119, v120, v121, v122) = (v49, splat(0u32 as u32), v47, v48);
					'l15: loop {
						'b27: {
							v123 = any(&v119);
							if v123 {
								v131 = clt_r(v120, a3);
								v132 = and_r(v119, v131);
								v133 = any(&v132);
								if v133 {
									v137 = lda_u64(add64(a2, splat64(600u64 as u64)), v132);
									v143 = lda_u32(add64(a2, add64(v137, cat_w(mul_r(splat(4u32 as u32), v120), R([vdupq_n_u32(0); 1])))), v132);
									v144 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v143.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									(v147, v148, v149) = (v132, splat(0u32 as u32), v144);
									'l29: loop {
										'b40: {
											v150 = any(&v147);
											if v150 {
												v162 = clt_r(v148, splat(4u32 as u32));
												v163 = and_r(v147, v162);
												v164 = any(&v163);
												if v164 {
													'b49: {
														v167 = v149;
														v168 = and_r(v163, v167);
														v169 = any(&v168);
														if v169 {
															v172 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v168, a2, v120, v148);
															v174 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
															v179 = lda_u64(add64(a1, cat_w(add_r(v174, mul_r(splat(8u32 as u32), v148)), R([vdupq_n_u32(0); 1]))), v168);
															v182 = bsl_r(v168, eq64(v172, v179), v149);
															v185 = v182;
															break 'b49;
														} else {
															v185 = v149;
															break 'b49;
														}
													}
													v186 = bsl_r(v163, v185, v149);
													v187 = bic_r(v163, v121);
													v188 = any(&v187);
													if v188 {
														v191 = bsl_r(v187, add_r(v148, splat(1u32 as u32)), v148);
														(v147, v148, v149) = (v187, v191, v186);
														continue 'l29;
													} else {
														v152 = v186;
														break 'b40;
													}
												} else {
													v152 = v149;
													break 'b40;
												}
											} else {
												v152 = v149;
												break 'b40;
											}
										}
										v153 = bic_r(v132, v121);
										v154 = v152;
										v155 = and_r(v153, v154);
										v156 = bsl_r(v155, splat(if false { u32::MAX } else { 0 }), v122);
										v157 = orr_r(v121, v155);
										v158 = bic_r(v132, v157);
										v159 = any(&v158);
										if v159 {
											v195 = bsl_r(v158, add_r(v120, splat(1u32 as u32)), v120);
											(v119, v120, v121, v122) = (v158, v195, v157, v156);
											continue 'l15;
										} else {
											(v125, v126) = (v157, v156);
											break 'b27;
										}
									}
								} else {
									(v125, v126) = (v121, v122);
									break 'b27;
								}
							} else {
								(v125, v126) = (v121, v122);
								break 'b27;
							}
						}
						v127 = bic_r(v49, v125);
						v128 = any(&v127);
						if v128 {
							if ((a4 == 4294967295u32)) {
								v201 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v126);
								v39 = v201;
								break 'b4;
							} else {
								if v128 {
									'b50: {
										v204 = fla(cx.fp as u64 + 6912, 368);
										v206 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
										v210 = lda_u64(add64(a1, cat_w(add_r(v206, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v127);
										v211 = v210;
										v212 = fla(cx.fp as u64 + 18688, 368);
										v213 = (l64(a0)[first(&v127)] as u64);
										v215 = eq64(a0, splat64(v213 as u64));
										v216 = bic_r(v127, v215);
										v217 = any(&v216);
										if v217 {
											if97bc7d175cd950d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v127, a0, splat(a4 as u32), 0u32, v211);
											v221 = fla(cx.fp as u64 + 61952, 368);
											cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v127, 368);
											break 'b50;
										} else {
											i21044f4f82631d4c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v127, v213, a4, 0u32, v211);
											v225 = fla(cx.fp as u64 + 61952, 368);
											cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v127, 368);
											break 'b50;
										}
									}
									cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v127, 368);
									v229 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v127, v204);
									(v231, v232, v233, v234) = (v127, v229, v125, v126);
									'l53: loop {
										'b58: {
											v235 = any(&v231);
											if v235 {
												v243 = cne_r(v232, splat(4294967295u32 as u32));
												v244 = and_r(v231, v243);
												v245 = any(&v244);
												if v245 {
													(v250, v251, v252) = (v244, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
													'l59: loop {
														'b64: {
															v253 = any(&v250);
															if v253 {
																v265 = clt_r(v251, splat(4u32 as u32));
																v266 = and_r(v250, v265);
																v267 = any(&v266);
																if v267 {
																	'b69: {
																		v270 = v252;
																		v271 = and_r(v266, v270);
																		v272 = any(&v271);
																		if v272 {
																			v275 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v271, a0, splat(a4 as u32), v232, v251);
																			v280 = lda_u64(add64(a1, cat_w(add_r(v206, mul_r(splat(8u32 as u32), v251)), R([vdupq_n_u32(0); 1]))), v271);
																			v283 = bsl_r(v271, eq64(v275, v280), v252);
																			v286 = v283;
																			break 'b69;
																		} else {
																			v286 = v252;
																			break 'b69;
																		}
																	}
																	v287 = bsl_r(v266, v286, v252);
																	v288 = bic_r(v266, v233);
																	v289 = any(&v288);
																	if v289 {
																		v292 = bsl_r(v288, add_r(v251, splat(1u32 as u32)), v251);
																		(v250, v251, v252) = (v288, v292, v287);
																		continue 'l59;
																	} else {
																		v255 = v287;
																		break 'b64;
																	}
																} else {
																	v255 = v252;
																	break 'b64;
																}
															} else {
																v255 = v252;
																break 'b64;
															}
														}
														v256 = bic_r(v244, v233);
														v257 = v255;
														v258 = and_r(v256, v257);
														v259 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v234);
														v260 = orr_r(v233, v258);
														v261 = bic_r(v244, v260);
														v262 = any(&v261);
														if v262 {
															v295 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v261, v204);
															v296 = bsl_r(v261, v295, v232);
															(v231, v232, v233, v234) = (v261, v296, v260, v259);
															continue 'l53;
														} else {
															(v237, v238) = (v260, v259);
															break 'b58;
														}
													}
												} else {
													(v237, v238) = (v233, v234);
													break 'b58;
												}
											} else {
												(v237, v238) = (v233, v234);
												break 'b58;
											}
										}
										v239 = bic_r(v127, v237);
										v240 = bsl_r(v239, splat(if true { u32::MAX } else { 0 }), v238);
										v39 = v240;
										break 'b4;
									}
								} else {
									v39 = v126;
									break 'b4;
								}
							}
						} else {
							v39 = v126;
							break 'b4;
						}
					}
				} else {
					v39 = v48;
					break 'b4;
				}
			}
		} else {
			v37 = i6facfd13f9e838c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, v24, v29, a3, a4, a5);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4ee00be19b4882(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i60f958b85ced6964(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b6bf99a1ffb0df4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v136: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64 + 7936);
	v81 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64 + 37376);
	{ let f = [(v83 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
	{ let f = [(v81 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v80 as u64) as *mut u8, 176); }
	v86 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(8u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b89d7d9074421e0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v24: u32;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v10.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(v14.wrapping_add(a1).wrapping_mul(v16).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
	return v24.checked_rem(v16).unwrap_or(0);
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b953f0061a90d1f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ba4235fdcf87c4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = (((v13 as u64)) as *const u32).read_unaligned();
				v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
				v35 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v25, v32), 1);
				v36 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v35, a4);
				v37 = (a5 == 6u32);
				if v37 {
					v47 = splat(if v37 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v43 = i40409016b43e81e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v36);
					v45 = bsl_r(v25, cne_r(v43, splat(a5 as u32)), splat(if v37 { u32::MAX } else { 0 }));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v25, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v13 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = i2517d294bafcf67e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v49, a0, a1, v59);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 1])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v25, v66);
			v68 = orr_r(v24, v67);
			v69 = bic_r(v25, v68);
			v70 = bsl_r(v69, v36, splat(4294967295u32 as u32));
			v40 = v70;
			break 'b5;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bc01959ef314244(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v14: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla(cx.fp as u64 + 6400, 80);
					v24 = fla(cx.fp as u64 + 8960, 80);
					if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v19, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v19, 80);
					v29 = fla(cx.fp as u64 + 6444, 80);
					v30 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v32 = cge_r(splat(a2 as u32), v30);
					v33 = and_r(v19, v32);
					v34 = fla(cx.fp as u64 + 6448, 80);
					v35 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v37 = clt_r(splat(a2 as u32), v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla(cx.fp as u64 + 6452, 80);
					v44 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be5c1dfac5b5920(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v2)] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v34 = lo::<1, 2>(shr64(v32, (32u64 as u32) % 64));
				v35 = lo::<1, 2>(v32);
				v40 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v43 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v40)), v35);
				v44 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, v43, 1u32);
				v45 = lo::<1, 2>(v44);
				v46 = cge_r(v45, splat(240u32 as u32));
				v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
				v50 = bic_r(v2, v49);
				v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
				v53 = sub_r(a3, v52);
				v55 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, sub_r(v43, v52), 1u32);
				v56 = lo::<1, 2>(v55);
				v58 = ceq_r(v56, splat(255u32 as u32));
				v59 = and_r(v2, v58);
				v60 = any(&v59);
				if v60 {
					v66 = i108e01b8c81558ca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v59, a0, a1, a2, 4u32, v53);
					v67 = bsl_r(v59, v66, v56);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			v71 = ceq_r(v70, splat(0u32 as u32));
			v74 = orr_r(v71, cgt_r(v70, v53));
			v75 = bic_r(v2, v74);
			v77 = bsl_r(v75, sub_r(v53, v70), splat(4294967295u32 as u32));
			v64 = v77;
			break 'b5;
		} else {
			v62 = i07c21fa1e40e26e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, v25, a3);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `ch_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be9bf740062c178(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v28: u32;
	let mut v33: R<1>;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20, v21) = (v2, 0u32, v11, v6);
			'l3: loop {
				'b7: {
					v28 = (((base_on(&v18, (a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v19)))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v28 == 6u32)) {
						v38 = if any(&v18) { true } else { v20 };
						v39 = orr_r(v21, v18);
						(v42, v43) = (v39, v38);
						break 'b7;
					} else {
						(v42, v43) = (v21, v20);
						break 'b7;
					}
				}
				v44 = bic_r(v18, v42);
				v45 = any(&v44);
				if v45 {
					v48 = if any(&v44) { v19.wrapping_add(1u32) } else { v19 };
					if v45 {
						v51 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v18, v19, v20, v21) = (v44, v48, v43, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v42, v43);
							break 'b4;
						}
					} else {
						(v31, v32) = (v42, v43);
						break 'b4;
					}
				} else {
					(v31, v32) = (v42, v43);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v6, v11);
			break 'b4;
		}
	}
	v33 = bic_r(v2, v31);
	return (if any(&v33) { false } else { v32 });
}

/// `wv_xv`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c53174ef14d2e55(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v23 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v25 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v28 = lda_u32(add64(v25, cat_w(v23, R([vdupq_n_u32(0); 1]))), v0);
				v30 = ceq_r(v28, splat(1u32 as u32));
				v31 = and_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v31);
					v41 = lda_u32(add64(a0, splat64(264u64 as u64)), v31);
					v43 = lda_u32(add64(a0, splat64(268u64 as u64)), v31);
					v45 = lda_u32(add64(a0, splat64(272u64 as u64)), v31);
					v46 = ieba61d2f4ffb3b24(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, a2);
					v47 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v31, a0, v39, v41, v43, v45, v46);
					(v50, v51) = (v31, v47);
					break 'b6;
				} else {
					(v50, v51) = (v4, splat64(v13 as u64));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				v55 = ic48393e234925ca0(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, v23);
				v56 = bsl_w(v52, v55, v51);
				v36 = v56;
				break 'b5;
			} else {
				v36 = v51;
				break 'b5;
			}
		} else {
			v34 = i7cd7abdac9a4f8f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `one_chunk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c72cdd3d56186bc(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ccf8c8b0ad39194(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla(cx.fp as u64 + 6400, 80);
								v34 = fla(cx.fp as u64 + 8960, 80);
								v35 = (l64(a0)[first(&v29)] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v19);
									v43 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v29, 80);
									break 'b12;
								} else {
									if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v19);
									v47 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v29, 80);
									break 'b12;
								}
							}
							cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v29, 80);
							v51 = fla(cx.fp as u64 + 6444, 80);
							v52 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
							v54 = cge_r(a2, v52);
							v55 = and_r(v29, v54);
							v56 = fla(cx.fp as u64 + 6448, 80);
							v57 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
							v59 = clt_r(a2, v57);
							v60 = bic_r(v55, v59);
							v62 = bsl_r(v55, bsl_r(v60, splat(4294967295u32 as u32), v19), v20);
							v63 = orr_r(v21, v55);
							v64 = bic_r(v29, v63);
							v65 = fla(cx.fp as u64 + 6452, 80);
							v66 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
							v67 = bsl_r(v64, v66, v19);
							(v18, v19, v20, v21) = (v64, v67, v62, v63);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = i3b6c58ed0a3f3cdf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce748229fe43cc9(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d2ef153702234e5(cx: Cx) {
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
	i03c2576699956281(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d43eb8263a47197(cx: Cx) {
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
	ia1be424bded6300c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

