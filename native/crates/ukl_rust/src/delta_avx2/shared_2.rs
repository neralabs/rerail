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

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08878b28e5aa1b8c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, a2);
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = i50be6082bb1f243c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = ib0cf595a78e69bcf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i49b01dce98aaedee(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, v52, v53);
					v55 = i50be6082bb1f243c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = ib0cf595a78e69bcf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), a2))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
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

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i097db88e27a4b727(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v21: i64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v38: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v77: R<2>;
	let mut v63: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v78: R<1>;
	let mut v80: u64;
	let mut v81: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v94: u32;
	let mut v114: R<1>;
	let mut v121: R<1>;
	v2 = k;
	v21 = 0i64;
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 352);
	v25 = fla((cx.fp as u64).wrapping_add(19456), 352);
	i6da78139717ac019(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v23 as u32), a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(61440), 352);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(61440), &v2, 352);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19456), &v2, 352);
	v30 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v24);
	(v32, v33, v34, v35) = (v2, v30, splat(0u32 as u32), splat64(v21 as u64));
	'l1: loop {
		'b6: {
			v36 = any(&v32);
			if v36 {
				v41 = cne_r(v33, splat(4294967295u32 as u32));
				v42 = and_r(v32, v41);
				v43 = any(&v42);
				if v43 {
					'b11: {
						v46 = i4c6a89118ef0ed2e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a0, a1, v33);
						v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
						v49 = and_r(v42, v48);
						v50 = bic_r(v42, v49);
						v51 = any(&v50);
						if v51 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v51 {
											if ((0u32 < a3)) {
												(v65, v66) = (0u32, v35);
												'l22: loop {
													v67 = add_r(splat(a7 as u32), v34);
													v68 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v23, v33);
													v69 = fla((cx.fp as u64).wrapping_add(38656), 80);
													i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v68);
													v71 = fla((cx.fp as u64).wrapping_add(50688), 80);
													cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v50, 80);
													v73 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, v69, v33, splat(v65 as u32));
													v74 = bsl_w(v50, v73, v66);
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a6, v67, v65, v74);
													if v51 {
														v94 = v65.wrapping_add(1u32);
														if v51 {
															if ((v94 < a3)) {
																(v65, v66) = (v94, v74);
																continue 'l22;
															} else {
																v77 = v74;
																break 'b19;
															}
														} else {
															v77 = v74;
															break 'b19;
														}
													} else {
														v77 = v74;
														break 'b19;
													}
												}
											} else {
												v77 = v35;
												break 'b19;
											}
										} else {
											v77 = v35;
											break 'b19;
										}
									}
									v78 = add_r(splat(a7 as u32), v34);
									v80 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v81 = mul_r(splat(4u32 as u32), v78);
									{ let i = words1(v81); stj_u32(v50, a5, |j| ((0u64.wrapping_add((v80 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ib52df54ba859f0ac(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v50, a6, v78, a5);
									v62 = v77;
									break 'b14;
								} else {
									v62 = v35;
									break 'b14;
								}
							}
							'b23: {
								v63 = (a8 != 0u64);
								if v63 {
									v104 = bsl_r(v50, ceq_r(a5, splat(a10 as u32)), splat(if v63 { u32::MAX } else { 0 }));
									v107 = v104;
									break 'b23;
								} else {
									v107 = splat(if v63 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v108 = v107;
								v109 = and_r(v50, v108);
								v110 = any(&v109);
								if v110 {
									v114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
									{ let i = words1(v114); stj_u64(v109, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v121 = bsl_r(v50, add_r(v34, splat(1u32 as u32)), v34);
							(v57, v58) = (v121, v62);
							break 'b11;
						} else {
							(v57, v58) = (v34, v35);
							break 'b11;
						}
					}
					if v43 {
						v123 = i284ac19fa37a2b94(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, v24);
						v124 = bsl_r(v42, v123, v33);
						(v32, v33, v34, v35) = (v42, v124, v57, v58);
						continue 'l1;
					} else {
						v38 = v57;
						break 'b6;
					}
				} else {
					v38 = v34;
					break 'b6;
				}
			} else {
				v38 = v34;
				break 'b6;
			}
		}
		return v38;
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i098006360dbcb82c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32(add64(v17, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v25 = add64(a0, splat64(44u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(36u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32(add64(v41, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
			v49 = lda_u32(add64(a0, splat64(40u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	v56 = bic_r(v0, v54);
	v57 = lda_u32(v25, v56);
	v59 = ceq_r(v57, splat(4u32 as u32));
	v60 = and_r(v56, v59);
	v62 = bsl_r(v60, ceq_r(v24, splat(3u32 as u32)), v55);
	v63 = orr_r(v54, v60);
	v64 = bic_r(v56, v63);
	return bsl_r(v64, ceq_r(v24, splat(0u32 as u32)), v62);
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0991d41a2f73ff95(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v18: i64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = 0i64;
		v21 = add64(a6, splat64(324u64 as u64));
		v22 = lda_u32(v21, v1);
		v29 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v30 = if1d5944a48cded72(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v1, a1, v29);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = fla((cx.fp as u64).wrapping_add(37376), 256);
			cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 256), l64(a0), &v33, 176);
			v38 = fla((cx.fp as u64).wrapping_add(37552), 256);
			{ let i = words1(iota(0)); stj_u64(v33, a1, |j| (((cx.fp as u64).wrapping_add(37552)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v40 = fla((cx.fp as u64).wrapping_add(37560), 256);
			{ let i = words1(iota(0)); stj_u64(v33, a4, |j| (((cx.fp as u64).wrapping_add(37560)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v42 = fla((cx.fp as u64).wrapping_add(37568), 256);
			{ let i = words1(iota(0)); stj_u64(v33, a6, |j| (((cx.fp as u64).wrapping_add(37568)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v44 = fla((cx.fp as u64).wrapping_add(37576), 256);
			{ let i = words1(iota(0)); stj_u32(v33, a7, |j| (((cx.fp as u64).wrapping_add(37576)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(37376).wrapping_add(208u64), iota(0), 256), l64(a5), &v33, 48);
			v48 = fla((cx.fp as u64).wrapping_add(45568), 256);
			cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(37376), &v33, 256);
			v50 = fla((cx.fp as u64).wrapping_add(9216), 256);
			cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(45568), &v33, 256);
			v56 = if3931e5a3161c246(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v33, v50, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v59, v60) = (v33, v56);
			break 'b3;
		} else {
			(v59, v60) = (v13, splat64(v18 as u64));
			break 'b3;
		}
	}
	'b8: {
		v61 = bic_r(v1, v59);
		v62 = any(&v61);
		if v62 {
			'b9: {
				v64 = lda_u32(v21, v61);
				v71 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v64, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v61);
				v72 = fla((cx.fp as u64).wrapping_add(17664), 168);
				v73 = fla((cx.fp as u64).wrapping_add(23040), 168);
				v74 = (l64(a0)[first(&v61) & 7] as u64);
				v76 = eq64(a0, splat64(v74 as u64));
				v77 = bic_r(v61, v76);
				v78 = (l64(a2)[first(&v61) & 7] as u64);
				v80 = eq64(a2, splat64(v78 as u64));
				v81 = bic_r(v61, v80);
				v82 = orr_r(v77, v81);
				v83 = (l64(a3)[first(&v61) & 7] as u64);
				v85 = eq64(a3, splat64(v83 as u64));
				v86 = bic_r(v61, v85);
				v87 = orr_r(v82, v86);
				v88 = any(&v87);
				if v88 {
					i9f483ec611fc0d00(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v61, a0, a2, v71, a3);
					v94 = fla((cx.fp as u64).wrapping_add(40960), 168);
					cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v61, 168);
					break 'b9;
				} else {
					i08bca339298b47d1(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v61, v74, v78, v71, v83);
					v98 = fla((cx.fp as u64).wrapping_add(40960), 168);
					cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v61, 168);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(23040), &v61, 168);
			v108 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v71), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v61);
			v109 = v108;
			v114 = i9be0cd22ecff3fee(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v61, a1, v72, v109, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v115 = bsl_w(v61, v114, v60);
			v91 = v115;
			break 'b8;
		} else {
			v91 = v60;
			break 'b8;
		}
	}
	return v91;
}

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bc7ec96395bc94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v38: u32;
	let mut v50: i64;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v122: R<1>;
	let mut v143: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v244: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v246: u32;
	let mut v285: R<1>;
	v6 = k;
	v38 = 0u32;
	v50 = 0i64;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			v125 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 40);
			v128 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v56, v128);
			v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = idca6399fa380ca4b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v56, v134);
			(v137, v138, v139, v140, v141, v142) = (v6, splat(0u32 as u32), splat(v38 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v50 as u64));
			'l14: loop {
				'b19: {
					v143 = any(&v137);
					if v143 {
						v154 = clt_r(v138, v135);
						v155 = and_r(v137, v154);
						v156 = any(&v155);
						if v156 {
							'b22: {
								v159 = add_r(v138, a30);
								v160 = fla((cx.fp as u64).wrapping_add(24320), 12);
								zrob((cx.fp as u64).wrapping_add(24320), &v155, 12);
								{ let i = words1(iota(0)); stj_u32(v155, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24320)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v163 = fla((cx.fp as u64).wrapping_add(24324), 12);
								{ let i = words1(iota(0)); stj_u32(v155, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24324)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v165 = fla((cx.fp as u64).wrapping_add(24328), 12);
								{ let i = words1(iota(0)); stj_u32(v155, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24328)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v167 = clt_r(v159, v135);
								v168 = v167;
								v169 = and_r(v155, v168);
								v170 = any(&v169);
								if v170 {
									v173 = ib752f27bd988c27a(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v169, v56, v134, v159);
									v174 = bsl_r(v169, v173, v167);
									v177 = v174;
									break 'b22;
								} else {
									v177 = v167;
									break 'b22;
								}
							}
							'b25: {
								v178 = v177;
								v179 = and_r(v155, v178);
								v180 = any(&v179);
								if v180 {
									v182 = ia1d15b7efc72762d(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v179, v56, v125, v159, v160);
									v183 = bsl_r(v179, v182, splat(0u32 as u32));
									v186 = v183;
									break 'b25;
								} else {
									v186 = splat(0u32 as u32);
									break 'b25;
								}
							}
							'b29: {
								v187 = and_r(v186, splat(1u32 as u32));
								v190 = add_r(v187, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v193 = add_r(v190, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v196 = and_r(v177, cne_r(and_r(v186, splat(3u32 as u32)), splat(3u32 as u32)));
								v197 = fla((cx.fp as u64).wrapping_add(25856), 8);
								v198 = fla((cx.fp as u64).wrapping_add(26112), 8);
								ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v155, v193, a30, a31, a27);
								v200 = fla((cx.fp as u64).wrapping_add(31232), 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31232), &v155, 8);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(26112), &v155, 8);
								v203 = fla((cx.fp as u64).wrapping_add(26368), 8);
								v204 = v196;
								v205 = and_r(v155, v204);
								v206 = bic_r(v155, v204);
								v208 = bsl_r(v206, splat(0u32 as u32), bsl_r(v205, splat(1u32 as u32), v139));
								v209 = fla((cx.fp as u64).wrapping_add(26624), 8);
								ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v155, v208, a30, a31, a27);
								cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(31232), &v155, 8);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(26624), &v155, 8);
								if v156 {
									(v214, v215) = (0u32, splat(0u32 as u32));
									'l28: loop {
										'b34: {
											v219 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((v214 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
											v220 = and_r(v155, v219);
											v221 = any(&v220);
											if v221 {
												v227 = ld_u32(((cx.fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
												v228 = add_r(v140, v227);
												v230 = bsl_r(v220, add_r(v215, splat(1u32 as u32)), v215);
												v231 = add_r(v228, v215);
												v233 = ((v214 as u64)).wrapping_mul(4u64);
												v235 = ld_u32(((cx.fp as u64).wrapping_add(24320).wrapping_add((v233 as u64))) as *const u8, iota(0), 12);
												v236 = cat_w(v235, R([vdupq_n_u32(0); 1]));
												v238 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v231));
												{ let i = words1(v238); stj_u64(v220, v236, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v244 = v230;
												break 'b34;
											} else {
												v244 = v215;
												break 'b34;
											}
										}
										if v156 {
											v246 = v214.wrapping_add(1u32);
											if v156 {
												if ((v246 < 3u32)) {
													(v214, v215) = (v246, v244);
													continue 'l28;
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
								} else {
									break 'b29;
								}
							}
							'b35: {
								v223 = any(&v205);
								if v223 {
									v254 = ld_u32(((cx.fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
									v255 = add_r(v141, v254);
									v256 = (cx.fp as u64).wrapping_add(21012);
									v257 = (((v256 as u64)) as *const u32).read_unaligned();
									v258 = fla((cx.fp as u64).wrapping_add(28160), 176);
									cpy(at((cx.fp as u64).wrapping_add(28160), iota(0), 176), [(v56 as u64); 8], &v205, 176);
									v260 = i9118031b82c5ba40(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v205, v258, v134, v159);
									v261 = fla((cx.fp as u64).wrapping_add(34560), 80);
									id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v205, v258, v260);
									v263 = fla((cx.fp as u64).wrapping_add(46592), 80);
									cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v205, 80);
									v265 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v205, v261, v159, splat(v257 as u32));
									v266 = bsl_w(v205, v265, v142);
									v268 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v255));
									{ let i = words1(v268); stj_u64(v205, v266, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v274 = v266;
									break 'b35;
								} else {
									v274 = v142;
									break 'b35;
								}
							}
							v275 = fla((cx.fp as u64).wrapping_add(25860), 8);
							v276 = ld_u32(((cx.fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
							v278 = bsl_r(v155, add_r(v140, v276), v140);
							v279 = fla((cx.fp as u64).wrapping_add(26372), 8);
							v280 = ld_u32(((cx.fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
							v282 = bsl_r(v155, add_r(v141, v280), v141);
							if v156 {
								v285 = bsl_r(v155, add_r(v138, splat(a31 as u32)), v138);
								(v137, v138, v139, v140, v141, v142) = (v155, v285, v208, v278, v282, v274);
								continue 'l14;
							} else {
								(v145, v146) = (v278, v282);
								break 'b19;
							}
						} else {
							(v145, v146) = (v140, v141);
							break 'b19;
						}
					} else {
						(v145, v146) = (v140, v141);
						break 'b19;
					}
				}
				v148 = (words1(v145)[first(&v6) & 7] as u32);
				v149 = i73dcc3e72a7c663a(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v129, v148, a30, a31, a27);
				v150 = (words1(v146)[first(&v6) & 7] as u32);
				v151 = i73dcc3e72a7c663a(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v132, v150, a30, a31, a27);
				return ;
			}
		}
	}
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a2b3033942656e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i3b23b8233d50ec74(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i34f41e073d7fbb5f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0aac24786409beca(cx: Cx) {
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
	i293c2713baf5665e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0acb5e998608b257(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ada2780332646a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v0);
	v12 = add64(a0, splat64(32u64 as u64));
	v13 = lda_u64(v10, v0);
	v14 = ie45661fc7c7e6d2d(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v19 = lda_u32(add64(v9, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14)), R([vdupq_n_u32(0); 1]))), v0);
	return v19;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b61c03d86004227(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b6ca8ca6c03f402(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v75: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40) = (v29, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
			'l3: loop {
				'b9: {
					v41 = any(&v36);
					if v41 {
						v49 = clt_r(v37, splat(a3 as u32));
						v50 = and_r(v36, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add64(v16, splat64(8u64 as u64));
							v58 = lda_u16(add64(v54, cat_w(mul_r(splat(2u32 as u32), v37), R([vdupq_n_u32(0); 1]))), v50);
							v60 = bsl_r(v50, v58, v38);
							v64 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v50, v37), 4);
							v66 = cne_r(v60, v64);
							v67 = and_r(v50, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v50, v69);
							v71 = any(&v70);
							if v71 {
								v75 = bsl_r(v70, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40) = (v70, v75, v60, v68, v69);
								continue 'l3;
							} else {
								(v43, v44) = (v69, v68);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v29, v43);
				v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v44);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b8fd2230257b473(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v168: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			v116 = (((v70.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v117 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v116);
			v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v119);
			v121 = v70.wrapping_add(20u64);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v122);
			v124 = (((v73 as u64)) as *const u32).read_unaligned();
			v125 = ie8f2ba6bcec6733b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v117, v123, v120, v84, v124, 3u32);
			v127 = ceq_r(v125, splat(4294967295u32 as u32));
			v128 = and_r(v103, v127);
			v129 = orr_r(v102, v128);
			v130 = bic_r(v103, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (cx.fp as u64).wrapping_add(20736);
				v135 = v70.wrapping_add(24u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v136);
				v139 = (((v70.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v139);
				v142 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = (cx.fp as u64).wrapping_add(22272);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, v137, v140, 8u32, v142, v144);
				v147 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 48);
				core::ptr::copy((v145 as u64) as *const u8, (v134 as u64) as *mut u8, 48);
				v151 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v151);
				v154 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v154);
				v156 = (((v121 as u64)) as *const u32).read_unaligned();
				v157 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v156);
				v158 = (((v135 as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v158);
				v160 = i35dfe24b53a189f0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v117, v152, v155, v157, v159, v134, v120, v84, v125, 3u32, 0u64, 0u32);
				v162 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v84), splat(3u32 as u32))));
				v168 = add64(splat64(v120 as u64), cat_w(v166, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v166); stj_u32(v130, orr_r(splat(805306368u32 as u32), v160), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ba95b76384b81ff(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i4faf17b8bef90de7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

