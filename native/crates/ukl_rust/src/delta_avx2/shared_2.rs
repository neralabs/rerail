//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0849dc3e7a00b998(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v140: u32;
	let mut v148: u32;
	let mut v143: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v161: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v176: u32;
	let mut v202: u32;
	let mut v197: u32;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v215: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v225: u64;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v248: u32;
	let mut v230: u32;
	let mut v256: u32;
	let mut v251: u32;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v279: u64;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: u32;
	let mut v302: u32;
	let mut v284: u32;
	let mut v310: u32;
	let mut v305: u32;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v317: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v323: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u64;
	let mut v346: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v356: u32;
	let mut v338: u32;
	let mut v364: u32;
	let mut v359: u32;
	let mut v366: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v377: u32;
	let mut v380: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v454: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v458: u32;
	let mut v460: u32;
	let mut v464: u32;
	let mut v446: u32;
	let mut v472: u32;
	let mut v467: u32;
	let mut v474: u32;
	let mut v475: u64;
	let mut v476: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v485: u32;
	let mut v488: u64;
	let mut v489: u32;
	let mut v490: u64;
	let mut v491: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v495: u64;
	let mut v508: u64;
	let mut v509: u32;
	let mut v510: u64;
	let mut v512: u32;
	let mut v514: u32;
	let mut v518: u32;
	let mut v500: u32;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: u64;
	let mut v525: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v534: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v540: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v544: u64;
	let mut v549: u32;
	v11 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v11, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v11, v109);
		v111 = bic_r(v11, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v123 = v81.wrapping_add(16u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v130 = v78.wrapping_add(0u64);
						v131 = (((v130 as u64)) as *const u32).read_unaligned();
						v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v131);
						v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v140 = v134.wrapping_add(128u32.wrapping_mul(v136.wrapping_mul(8u32).wrapping_add(0u32)));
						if v112 {
							v148 = 0u32;
							'l16: loop {
								v150 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v150);
								v152 = 4u32.wrapping_mul(v148);
								v155 = v151.wrapping_add(((344u32.wrapping_add(v152) as u64)));
								v156 = (((v130 as u64)) as *const u32).read_unaligned();
								v157 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v156);
								v161 = (((v157.wrapping_add(((v140.wrapping_add(v152) as u64))) as u64)) as *const u32).read_unaligned();
								(((v155 as u64)) as *mut u32).write_unaligned(v161);
								if v112 {
									v176 = v148.wrapping_add(1u32);
									if v112 {
										if ((v176 < 32u32)) {
											v148 = v176;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v164 = v78.wrapping_add(8u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v165);
					v167 = (((v64 as u64)) as *const u64).read_unaligned();
					v168 = (((v164 as u64)) as *const u32).read_unaligned();
					v169 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v167, v168);
					v171 = (((v169.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v166, v171);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v143 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v143.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v184 = v78.wrapping_add(0u64);
						v185 = (((v184 as u64)) as *const u32).read_unaligned();
						v186 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v185);
						v188 = (((v186.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v190 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v194 = v188.wrapping_add(128u32.wrapping_mul(v190.wrapping_mul(8u32).wrapping_add(1u32)));
						if v112 {
							v202 = 0u32;
							'l27: loop {
								v204 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v205 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v204);
								v206 = 4u32.wrapping_mul(v202);
								v209 = v205.wrapping_add(((344u32.wrapping_add(v206) as u64)));
								v210 = (((v184 as u64)) as *const u32).read_unaligned();
								v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v210);
								v215 = (((v211.wrapping_add(((v194.wrapping_add(v206) as u64))) as u64)) as *const u32).read_unaligned();
								(((v209 as u64)) as *mut u32).write_unaligned(v215);
								if v112 {
									v230 = v202.wrapping_add(1u32);
									if v112 {
										if ((v230 < 32u32)) {
											v202 = v230;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v218 = v78.wrapping_add(12u64);
					v219 = (((v218 as u64)) as *const u32).read_unaligned();
					v220 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v219);
					v221 = (((v64 as u64)) as *const u64).read_unaligned();
					v222 = (((v218 as u64)) as *const u32).read_unaligned();
					v223 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v221, v222);
					v225 = (((v223.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v220, v225);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v197 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v238 = v78.wrapping_add(0u64);
						v239 = (((v238 as u64)) as *const u32).read_unaligned();
						v240 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v239);
						v242 = (((v240.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v244 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v248 = v242.wrapping_add(128u32.wrapping_mul(v244.wrapping_mul(8u32).wrapping_add(2u32)));
						if v112 {
							v256 = 0u32;
							'l40: loop {
								v258 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v258);
								v260 = 4u32.wrapping_mul(v256);
								v263 = v259.wrapping_add(((344u32.wrapping_add(v260) as u64)));
								v264 = (((v238 as u64)) as *const u32).read_unaligned();
								v265 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v264);
								v269 = (((v265.wrapping_add(((v248.wrapping_add(v260) as u64))) as u64)) as *const u32).read_unaligned();
								(((v263 as u64)) as *mut u32).write_unaligned(v269);
								if v112 {
									v284 = v256.wrapping_add(1u32);
									if v112 {
										if ((v284 < 32u32)) {
											v256 = v284;
											continue 'l40;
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
						} else {
							break 'b41;
						}
					}
					v272 = v78.wrapping_add(16u64);
					v273 = (((v272 as u64)) as *const u32).read_unaligned();
					v274 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v273);
					v275 = (((v64 as u64)) as *const u64).read_unaligned();
					v276 = (((v272 as u64)) as *const u32).read_unaligned();
					v277 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v275, v276);
					v279 = (((v277.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v274, v279);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v251 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v251.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v292 = v78.wrapping_add(0u64);
						v293 = (((v292 as u64)) as *const u32).read_unaligned();
						v294 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v293);
						v296 = (((v294.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v298 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v302 = v296.wrapping_add(128u32.wrapping_mul(v298.wrapping_mul(8u32).wrapping_add(3u32)));
						if v112 {
							v310 = 0u32;
							'l53: loop {
								v312 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v313 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v312);
								v314 = 4u32.wrapping_mul(v310);
								v317 = v313.wrapping_add(((344u32.wrapping_add(v314) as u64)));
								v318 = (((v292 as u64)) as *const u32).read_unaligned();
								v319 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v318);
								v323 = (((v319.wrapping_add(((v302.wrapping_add(v314) as u64))) as u64)) as *const u32).read_unaligned();
								(((v317 as u64)) as *mut u32).write_unaligned(v323);
								if v112 {
									v338 = v310.wrapping_add(1u32);
									if v112 {
										if ((v338 < 32u32)) {
											v310 = v338;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v326 = v78.wrapping_add(20u64);
					v327 = (((v326 as u64)) as *const u32).read_unaligned();
					v328 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v327);
					v329 = (((v64 as u64)) as *const u64).read_unaligned();
					v330 = (((v326 as u64)) as *const u32).read_unaligned();
					v331 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v329, v330);
					v333 = (((v331.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v328, v333);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v305 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v305.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v346 = v78.wrapping_add(0u64);
						v347 = (((v346 as u64)) as *const u32).read_unaligned();
						v348 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v347);
						v350 = (((v348.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v356 = v350.wrapping_add(128u32.wrapping_mul(v352.wrapping_mul(8u32).wrapping_add(4u32)));
						if v112 {
							v364 = 0u32;
							'l66: loop {
								v366 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v367 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v366);
								v368 = 4u32.wrapping_mul(v364);
								v371 = v367.wrapping_add(((344u32.wrapping_add(v368) as u64)));
								v372 = (((v346 as u64)) as *const u32).read_unaligned();
								v373 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v372);
								v377 = (((v373.wrapping_add(((v356.wrapping_add(v368) as u64))) as u64)) as *const u32).read_unaligned();
								(((v371 as u64)) as *mut u32).write_unaligned(v377);
								if v112 {
									v392 = v364.wrapping_add(1u32);
									if v112 {
										if ((v392 < 32u32)) {
											v364 = v392;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v380 = v78.wrapping_add(24u64);
					v381 = (((v380 as u64)) as *const u32).read_unaligned();
					v382 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v381);
					v383 = (((v64 as u64)) as *const u64).read_unaligned();
					v384 = (((v380 as u64)) as *const u32).read_unaligned();
					v385 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v383, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v382, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v359 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v359.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v78.wrapping_add(0u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v112 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v421 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v112 {
									v446 = v418.wrapping_add(1u32);
									if v112 {
										if ((v446 < 32u32)) {
											v418 = v446;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v434 = v78.wrapping_add(28u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v435);
					v437 = (((v64 as u64)) as *const u64).read_unaligned();
					v438 = (((v434 as u64)) as *const u32).read_unaligned();
					v439 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v437, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v436, v441);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v454 = v78.wrapping_add(0u64);
						v455 = (((v454 as u64)) as *const u32).read_unaligned();
						v456 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v455);
						v458 = (((v456.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v460 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v464 = v458.wrapping_add(128u32.wrapping_mul(v460.wrapping_mul(8u32).wrapping_add(6u32)));
						if v112 {
							v472 = 0u32;
							'l92: loop {
								v474 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v475 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v474);
								v476 = 4u32.wrapping_mul(v472);
								v479 = v475.wrapping_add(((344u32.wrapping_add(v476) as u64)));
								v480 = (((v454 as u64)) as *const u32).read_unaligned();
								v481 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v480);
								v485 = (((v481.wrapping_add(((v464.wrapping_add(v476) as u64))) as u64)) as *const u32).read_unaligned();
								(((v479 as u64)) as *mut u32).write_unaligned(v485);
								if v112 {
									v500 = v472.wrapping_add(1u32);
									if v112 {
										if ((v500 < 32u32)) {
											v472 = v500;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v488 = v78.wrapping_add(32u64);
					v489 = (((v488 as u64)) as *const u32).read_unaligned();
					v490 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v489);
					v491 = (((v64 as u64)) as *const u64).read_unaligned();
					v492 = (((v488 as u64)) as *const u32).read_unaligned();
					v493 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v491, v492);
					v495 = (((v493.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v490, v495);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v467 = (((v123 as u64)) as *const u32).read_unaligned();
			if ((((v467.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v508 = v78.wrapping_add(0u64);
					v509 = (((v508 as u64)) as *const u32).read_unaligned();
					v510 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v509);
					v512 = (((v510.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v514 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v518 = v512.wrapping_add(128u32.wrapping_mul(v514.wrapping_mul(8u32).wrapping_add(7u32)));
					if v112 {
						v521 = 0u32;
						'l104: loop {
							v523 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v524 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v523);
							v525 = 4u32.wrapping_mul(v521);
							v528 = v524.wrapping_add(((344u32.wrapping_add(v525) as u64)));
							v529 = (((v508 as u64)) as *const u32).read_unaligned();
							v530 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v529);
							v534 = (((v530.wrapping_add(((v518.wrapping_add(v525) as u64))) as u64)) as *const u32).read_unaligned();
							(((v528 as u64)) as *mut u32).write_unaligned(v534);
							if v112 {
								v549 = v521.wrapping_add(1u32);
								if v112 {
									if ((v549 < 32u32)) {
										v521 = v549;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v537 = v78.wrapping_add(36u64);
				v538 = (((v537 as u64)) as *const u32).read_unaligned();
				v539 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v538);
				v540 = (((v64 as u64)) as *const u64).read_unaligned();
				v541 = (((v537 as u64)) as *const u32).read_unaligned();
				v542 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v540, v541);
				v544 = (((v542.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v539, v544);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_fits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a89ceffbfb3dd6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = false;
		v23 = add_r(a5, splat(12u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v23), 1);
		v27 = and_r(v26, splat(255u32 as u32));
		v28 = add_r(a5, splat(8u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = i68cce8848838d770(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, splat(0u32 as u32), splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44)))), v45);
								v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
								v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v66), 1);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, splat64(a0 as u64), a1, a2, v27, a6, v44);
									v77 = add_r(v66, splat(4u32 as u32));
									v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v77), 1);
									v83 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, splat64(a0 as u64), a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v96, v66), 1);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, splat64(a0 as u64), a1, a2, v27, a6, v44);
											v118 = ie6747053004d40aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, splat64(a0 as u64), a1, a2, splat64(a3 as u64), a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v130 = bsl_r(v114, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45, v46, v47, v48) = (v114, v130, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08bca339298b47d1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i52f1e1b1defc0b4c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08c40aba76c84284(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v11: R<1>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v126: R<1>;
	let mut v154: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v238: bool;
	let mut v202: R<2>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<1>;
	let mut v231: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v264: R<1>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(8704);
	v61 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words1(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 7] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v130);
			v132 = (cx.fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v85, 2u32, splat64(((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)) as u64));
			v149 = ceq_r(v147, R([vdupq_n_u32(0); 1]));
			v150 = and_r(v11, v149);
			v151 = bic_r(v11, v150);
			v152 = any(&v151);
			if v152 {
				'b18: {
					v154 = (v86 == 0u32);
					if v154 {
						v159 = v87;
						break 'b18;
					} else {
						v159 = splat(if v154 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b22: {
					v160 = v159;
					v161 = and_r(v151, v160);
					v162 = any(&v161);
					if v162 {
						v164 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v166 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v161, v60, v166);
						v168 = fla((cx.fp as u64).wrapping_add(34560), 16);
						zrob((cx.fp as u64).wrapping_add(34560), &v161, 16);
						{ let i = words1(iota(0)); stj_u64(v161, splat64(v167 as u64), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v171 = fla((cx.fp as u64).wrapping_add(34568), 16);
						v173 = (((v167.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v161, splat(v173 as u32), |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v175 = fla((cx.fp as u64).wrapping_add(35328), 16);
						cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(34560), &v161, 16);
						v177 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35328), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v161, 16);
						(v190, v191, v192, v193) = (v161, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32));
						'l21: loop {
							v194 = any(&v190);
							if v194 {
								v197 = clt_r(v191, splat(3u32 as u32));
								v198 = and_r(v190, v197);
								v199 = any(&v198);
								if v199 {
									v202 = fla((cx.fp as u64).wrapping_add(23296), 24);
									v204 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v205 = bsl_r(v198, splat(v204 as u32), v192);
									v207 = add_r(sub_r(v205, splat(3u32 as u32)), v191);
									v208 = fla((cx.fp as u64).wrapping_add(24064), 24);
									ib1fcfb6f1104df15(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v198, v139, v207);
									v210 = fla((cx.fp as u64).wrapping_add(36864), 24);
									cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(36864), &v198, 24);
									cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v198, 24);
									v213 = ida513c7a1819dcbe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v198, v202);
									v214 = i8fb12bc19a261532(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v198, v164, v202, v213);
									v216 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v191));
									v218 = add64(splat64(v131 as u64), cat_w(v216, R([vdupq_n_u32(0); 1])));
									v220 = ceq_r(v214, splat(4294967295u32 as u32));
									v221 = and_r(v198, v220);
									v222 = bic_r(v198, v220);
									v224 = bsl_r(v222, v214, bsl_r(v221, splat(0u32 as u32), v193));
									{ let i = words1(v216); stj_u32(v198, v224, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v226 = bic_r(v198, v150);
									v227 = any(&v226);
									if v227 {
										v231 = bsl_r(v226, add_r(v191, splat(1u32 as u32)), v191);
										(v190, v191, v192, v193) = (v226, v231, v205, v224);
										continue 'l21;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				}
				v182 = fla((cx.fp as u64).wrapping_add(22016), 168);
				v183 = fla((cx.fp as u64).wrapping_add(27392), 168);
				ifffc136f5f4ca9dc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v60, v136, v139, v86);
				v185 = fla((cx.fp as u64).wrapping_add(46080), 168);
				cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(46080), &v151, 168);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27392), &v151, 168);
				v188 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v60, v136, v86);
				(v234, v235, v236, v237) = (v151, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v238 = any(&v234);
						if v238 {
							v246 = clt_r(v235, splat(v188 as u32));
							v247 = and_r(v234, v246);
							v248 = any(&v247);
							if v248 {
								v251 = ib2ff496548ebc259(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v247, v182, v235);
								v252 = v251;
								v253 = and_r(v247, v252);
								v254 = bic_r(v247, v252);
								v256 = bsl_r(v254, splat(0u32 as u32), bsl_r(v253, splat(1u32 as u32), v236));
								v258 = bsl_r(v247, add_r(v237, v256), v237);
								v259 = bic_r(v247, v150);
								v260 = any(&v259);
								if v260 {
									v264 = bsl_r(v259, add_r(v235, splat(a31 as u32)), v235);
									(v234, v235, v236, v237) = (v259, v264, v256, v258);
									continue 'l25;
								} else {
									v240 = v258;
									break 'b34;
								}
							} else {
								v240 = v237;
								break 'b34;
							}
						} else {
							v240 = v237;
							break 'b34;
						}
					}
					v241 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v151, v240, a30, a31, a27);
					v242 = and_r(v151, v88);
					v243 = any(&v242);
					if v243 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v241);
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

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08db354a78f8e7d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v111 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, false);
				v113 = fla((cx.fp as u64).wrapping_add(116736), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(116736), &v98, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v98, 208);
				v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(100352), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(100352), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v131 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i36ff9686e0356cbd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v132, v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					ibf963235acac09a6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v148, v110, v116, v129, v128, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(99328), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(99336), 16);
					v172 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(99340), 16);
					v176 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					cpyb((cx.fp as u64).wrapping_add(99840), (cx.fp as u64).wrapping_add(99328), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = i1e9b277ba0a26d87(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(44800), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(112640), 216);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(51712), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(67584), 472);
				i4e93bdc5f78b8e84(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110, v128);
				v221 = fla((cx.fp as u64).wrapping_add(134144), 472);
				cpyb((cx.fp as u64).wrapping_add(67584), (cx.fp as u64).wrapping_add(134144), &v213, 472);
				v223 = fla((cx.fp as u64).wrapping_add(58624), 280);
				i507a43b4cda9d790(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v129, v219, v128);
				v225 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v213, 280);
				v227 = fla((cx.fp as u64).wrapping_add(82688), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(82688), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(89600), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = iec3b3bf48c524ff8(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 1]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0934dcc15d76783d(cx: Cx) {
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
	ib22ca078b76bafc1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094a2fd137ce97e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094db330677a5f07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(100352);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v112 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(102912), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(102912), &v99, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v99, 208);
				v117 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v123 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(86528), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(86528), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v132 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(83456), 64);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i36ff9686e0356cbd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v133, v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(109056), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(109056), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v99);
				v150 = lda_u32(add64(v144, splat64(24u64 as u64)), v99);
				v152 = clt_r(v150, v148);
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, splat(0u32 as u32), v148);
				v156 = clt_r(v80, v154);
				v157 = and_r(v99, v156);
				v158 = bic_r(v99, v156);
				v159 = any(&v157);
				if v159 {
					cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v157, 64);
					v163 = fla((cx.fp as u64).wrapping_add(85504), 16);
					v164 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v157, v164, |j| (((cx.fp as u64).wrapping_add(85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v166 = fla((cx.fp as u64).wrapping_add(85512), 16);
					v167 = fla((cx.fp as u64).wrapping_add(83480), 64);
					v168 = ld_u32(((cx.fp as u64).wrapping_add(83480)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v157, v168, |j| (((cx.fp as u64).wrapping_add(85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v170 = fla((cx.fp as u64).wrapping_add(85516), 16);
					v171 = fla((cx.fp as u64).wrapping_add(83500), 64);
					v172 = ld_u32(((cx.fp as u64).wrapping_add(83500)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v157, v172, |j| (((cx.fp as u64).wrapping_add(85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v174 = fla((cx.fp as u64).wrapping_add(86016), 16);
					cpyb((cx.fp as u64).wrapping_add(86016), (cx.fp as u64).wrapping_add(85504), &v157, 16);
					v176 = fla((cx.fp as u64).wrapping_add(44544), 16);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(86016), &v157, 16);
					v178 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v179 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(33300), 64);
					v183 = ld_u32(((cx.fp as u64).wrapping_add(33300)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v157, 64);
					v185 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					v187 = lda_u32(add64(v185, splat64(0u64 as u64)), v157);
					v188 = (((cx.fp as u64).wrapping_add(33296).wrapping_add(first(&v157) as u64 * 64)) as *const u32).read_unaligned();
					i6d29d5739b477c48(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v157, v176, v178, 24u32, v179, v188, v183, v187, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v192 = any(&v158);
			if v192 {
				v194 = fla((cx.fp as u64).wrapping_add(54016), 472);
				i4e93bdc5f78b8e84(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v111, v129);
				v196 = fla((cx.fp as u64).wrapping_add(120320), 472);
				cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(120320), &v158, 472);
				v198 = fla((cx.fp as u64).wrapping_add(45056), 280);
				i507a43b4cda9d790(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v130, v194, v129);
				v200 = fla((cx.fp as u64).wrapping_add(111104), 280);
				cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(111104), &v158, 280);
				v202 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v203 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v204 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v205 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v206 = fla((cx.fp as u64).wrapping_add(37660), 104);
				v207 = ld_u32(((cx.fp as u64).wrapping_add(37660)) as *const u8, iota(0), 104);
				v208 = fla((cx.fp as u64).wrapping_add(69120), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v111);
				v210 = fla((cx.fp as u64).wrapping_add(98816), 216);
				cpyb((cx.fp as u64).wrapping_add(69120), (cx.fp as u64).wrapping_add(98816), &v158, 216);
				v212 = ld_u32(((cx.fp as u64).wrapping_add(69120)) as *const u8, iota(0), 216);
				v213 = fla((cx.fp as u64).wrapping_add(76032), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v111);
				cpyb((cx.fp as u64).wrapping_add(76032), (cx.fp as u64).wrapping_add(98816), &v158, 216);
				v217 = ld_u32(((cx.fp as u64).wrapping_add(76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v218 = add_r(v212, v217);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v158, 64);
				v220 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v222 = lda_u32(add64(v220, splat64(4u64 as u64)), v158);
				v223 = mul_r(v218, v222);
				ic64ac5378b915678(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v198, v202, 32u32, v203, v205, v207, v223, sub_r(v80, v154));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096226fff39bbe8c(cx: Cx) {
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
	ia158c8fe1b4cab91(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bd80580e51cfc7(cx: Cx) {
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
	i9009d94ef7214a27(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a20a2ee46f79863(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v122: u64;
	let mut v123: u32;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v161: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: R<1>;
	let mut v198: u32;
	let mut v204: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v208: u32;
	let mut v210: u32;
	let mut v212: u32;
	let mut v215: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v247: u32;
	let mut v249: u32;
	let mut v252: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v264: u32;
	let mut v266: R<1>;
	let mut v272: u32;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u32;
	let mut v282: u32;
	let mut v284: u32;
	let mut v286: u32;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v303: R<1>;
	let mut v309: u32;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u32;
	let mut v319: u32;
	let mut v321: u32;
	let mut v323: u32;
	let mut v326: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v346: u32;
	let mut v352: u32;
	let mut v353: u64;
	let mut v355: u32;
	let mut v356: u32;
	let mut v358: u32;
	let mut v360: u32;
	let mut v363: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v383: u32;
	let mut v389: u32;
	let mut v390: u64;
	let mut v392: u32;
	let mut v393: u32;
	let mut v395: u32;
	let mut v397: u32;
	let mut v400: u32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v406: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u32;
	let mut v414: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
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
			'b13: {
				v122 = v80.wrapping_add(20u64);
				v123 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v123.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v130 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v130);
					v133 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v134 = 320u32.wrapping_add(v133);
					v136 = (((v131.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = v134.wrapping_sub(v136).checked_div(4u32).unwrap_or(0);
					v141 = v138;
					break 'b13;
				} else {
					v141 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v143 = clt_r(v91, splat(v141 as u32));
				v144 = and_r(v110, v143);
				v145 = any(&v144);
				if v145 {
					v147 = v77.wrapping_add(16u64);
					v148 = (((v147 as u64)) as *const u32).read_unaligned();
					v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v63, v148);
					v150 = (((v147 as u64)) as *const u32).read_unaligned();
					v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v63, v150);
					v153 = (((v151.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v155 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v155); stj_u32(v144, splat(0u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v161 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v161.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v167 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v167);
					v170 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = 320u32.wrapping_add(v170);
					v173 = (((v168.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v175 = v171.wrapping_sub(v173).checked_div(4u32).unwrap_or(0);
					v178 = v175;
					break 'b19;
				} else {
					v178 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v180 = clt_r(v91, splat(v178 as u32));
				v181 = and_r(v110, v180);
				v182 = any(&v181);
				if v182 {
					v184 = v77.wrapping_add(20u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v181, v63, v185);
					v187 = (((v184 as u64)) as *const u32).read_unaligned();
					v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v181, v63, v187);
					v190 = (((v188.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v192 = add_r(splat(v190 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v192); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((v186 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v198 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v204 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v205 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v204);
					v207 = (((v205.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v208 = 320u32.wrapping_add(v207);
					v210 = (((v205.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v212 = v208.wrapping_sub(v210).checked_div(4u32).unwrap_or(0);
					v215 = v212;
					break 'b25;
				} else {
					v215 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v217 = clt_r(v91, splat(v215 as u32));
				v218 = and_r(v110, v217);
				v219 = any(&v218);
				if v219 {
					v221 = v77.wrapping_add(24u64);
					v222 = (((v221 as u64)) as *const u32).read_unaligned();
					v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v218, v63, v222);
					v224 = (((v221 as u64)) as *const u32).read_unaligned();
					v225 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v218, v63, v224);
					v227 = (((v225.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v229 = add_r(splat(v227 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v229); stj_u32(v218, splat(0u32 as u32), |j| ((0u64.wrapping_add((v223 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v235 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v235.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v241 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v241);
					v244 = (((v242.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v245 = 320u32.wrapping_add(v244);
					v247 = (((v242.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v249 = v245.wrapping_sub(v247).checked_div(4u32).unwrap_or(0);
					v252 = v249;
					break 'b31;
				} else {
					v252 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v254 = clt_r(v91, splat(v252 as u32));
				v255 = and_r(v110, v254);
				v256 = any(&v255);
				if v256 {
					v258 = v77.wrapping_add(28u64);
					v259 = (((v258 as u64)) as *const u32).read_unaligned();
					v260 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v255, v63, v259);
					v261 = (((v258 as u64)) as *const u32).read_unaligned();
					v262 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v255, v63, v261);
					v264 = (((v262.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v266 = add_r(splat(v264 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v266); stj_u32(v255, splat(0u32 as u32), |j| ((0u64.wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v272 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v272.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v278 = (((v77.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v278);
					v281 = (((v279.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v282 = 320u32.wrapping_add(v281);
					v284 = (((v279.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v286 = v282.wrapping_sub(v284).checked_div(4u32).unwrap_or(0);
					v289 = v286;
					break 'b37;
				} else {
					v289 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v291 = clt_r(v91, splat(v289 as u32));
				v292 = and_r(v110, v291);
				v293 = any(&v292);
				if v293 {
					v295 = v77.wrapping_add(32u64);
					v296 = (((v295 as u64)) as *const u32).read_unaligned();
					v297 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v63, v296);
					v298 = (((v295 as u64)) as *const u32).read_unaligned();
					v299 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v63, v298);
					v301 = (((v299.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v303 = add_r(splat(v301 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v303); stj_u32(v292, splat(0u32 as u32), |j| ((0u64.wrapping_add((v297 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v309 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v309.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v315 = (((v77.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v316 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v315);
					v318 = (((v316.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v319 = 320u32.wrapping_add(v318);
					v321 = (((v316.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v323 = v319.wrapping_sub(v321).checked_div(4u32).unwrap_or(0);
					v326 = v323;
					break 'b43;
				} else {
					v326 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v328 = clt_r(v91, splat(v326 as u32));
				v329 = and_r(v110, v328);
				v330 = any(&v329);
				if v330 {
					v332 = v77.wrapping_add(36u64);
					v333 = (((v332 as u64)) as *const u32).read_unaligned();
					v334 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v329, v63, v333);
					v335 = (((v332 as u64)) as *const u32).read_unaligned();
					v336 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v329, v63, v335);
					v338 = (((v336.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v340 = add_r(splat(v338 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v340); stj_u32(v329, splat(0u32 as u32), |j| ((0u64.wrapping_add((v334 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v346 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v346.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v352 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v353 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v352);
					v355 = (((v353.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v356 = 320u32.wrapping_add(v355);
					v358 = (((v353.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v360 = v356.wrapping_sub(v358).checked_div(4u32).unwrap_or(0);
					v363 = v360;
					break 'b49;
				} else {
					v363 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v365 = clt_r(v91, splat(v363 as u32));
				v366 = and_r(v110, v365);
				v367 = any(&v366);
				if v367 {
					v369 = v77.wrapping_add(40u64);
					v370 = (((v369 as u64)) as *const u32).read_unaligned();
					v371 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v366, v63, v370);
					v372 = (((v369 as u64)) as *const u32).read_unaligned();
					v373 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v366, v63, v372);
					v375 = (((v373.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v377 = add_r(splat(v375 as u32), mul_r(splat(4u32 as u32), v91));
					{ let i = words1(v377); stj_u32(v366, splat(0u32 as u32), |j| ((0u64.wrapping_add((v371 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v383 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v383.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v389 = (((v77.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v390 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v63, v389);
					v392 = (((v390.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v393 = 320u32.wrapping_add(v392);
					v395 = (((v390.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v397 = v393.wrapping_sub(v395).checked_div(4u32).unwrap_or(0);
					v400 = v397;
					break 'b55;
				} else {
					v400 = 0u32;
					break 'b55;
				}
			}
			v402 = clt_r(v91, splat(v400 as u32));
			v403 = and_r(v110, v402);
			v404 = any(&v403);
			if v404 {
				v406 = v77.wrapping_add(44u64);
				v407 = (((v406 as u64)) as *const u32).read_unaligned();
				v408 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v403, v63, v407);
				v409 = (((v406 as u64)) as *const u32).read_unaligned();
				v410 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v403, v63, v409);
				v412 = (((v410.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v414 = add_r(splat(v412 as u32), mul_r(splat(4u32 as u32), v91));
				{ let i = words1(v414); stj_u32(v403, splat(0u32 as u32), |j| ((0u64.wrapping_add((v408 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a220ff8a797725d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v5 as u32), splat(v5 as u32), splat(v5 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = idc19905bfd340039(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v5);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i42fc00e0725d1982(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = idc19905bfd340039(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i42fc00e0725d1982(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = ic14d165c17e16799(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

