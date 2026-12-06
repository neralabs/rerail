//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1e480a07933a9484(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v225: u32;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v198: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v236: u32;
	let mut v231: u32;
	let mut v232: u64;
	let mut v234: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: bool;
	let mut v221: u32;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v241: u32;
	let mut v242: u32;
	let mut v247: u64;
	let mut v248: bool;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v217: u32;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v257: u64;
	let mut v258: bool;
	let mut v219: R<2>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u32;
	let mut v278: u64;
	let mut v279: bool;
	let mut v288: u64;
	let mut v289: bool;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v307: u64;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v325: u64;
	let mut v326: u64;
	let mut v327: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: u32;
	let mut v404: bool;
	let mut v391: u32;
	let mut v350: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v352: R<2>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v356: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v423: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v363: u32;
	let mut v360: R<2>;
	let mut v361: u32;
	let mut v433: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v367: u32;
	let mut v369: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v441: u32;
	let mut v447: u64;
	let mut v453: R<2>;
	let mut v455: u32;
	let mut v461: u64;
	let mut v467: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v387: u32;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v469: u32;
	let mut v389: R<2>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(27136), v13);
	v70 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = ia215259217eebe44(cx, fp.wrapping_add(27136), v13, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v13, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v13, v114);
			v116 = bic_r(v13, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v128);
					v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v136 = (((v129.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v137 = 4u32.wrapping_add(v136);
					v138 = (((v84 as u64)) as *const u32).read_unaligned();
					v139 = fla((fp as u64).wrapping_add(22272), 4);
					{ let p = ((fp as u64).wrapping_add(22272)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v123.0[r], v.0[r], o)); } }
					v141 = fla((fp as u64).wrapping_add(22528), 4);
					{ let p = ((fp as u64).wrapping_add(22528)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v123.0[r], v.0[r], o)); } }
					(v145, v146, v147, v148, v149, v150) = (v123, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v151 = any(&v145);
							if v151 {
								v159 = splat(if ((v146 < v134)) { u32::MAX } else { 0 });
								v160 = and_r(v145, v159);
								v161 = any(&v160);
								if v161 {
									'b24: {
										v165 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v172 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v146).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v175 = splat(if ((v172.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
										v176 = and_r(v160, v175);
										v177 = bic_r(v160, v176);
										v178 = bic_r(v177, v122);
										v179 = any(&v178);
										if v179 {
											'b27: {
												v182 = i919c6eb12be9d486(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138);
												if v182 {
													v194 = bsl_r(v178, add_r(v147, splat(((v172 & 268435455u32)) as u32)), v147);
													(v200, v201) = (v194, v148);
													break 'b27;
												} else {
													v198 = bsl_r(v178, add_r(v148, splat(((v172 & 268435455u32)) as u32)), v148);
													(v200, v201) = (v147, v198);
													break 'b27;
												}
											}
											v202 = (l64(v139)[first(&v178) & 7] as u64);
											v203 = (l64(v141)[first(&v178) & 7] as u64);
											v204 = i02e38e5bde19f935(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138, v202, v203);
											if v204 {
												'b39: {
													v207 = bsl_r(v178, add_r(v149, splat(1u32 as u32)), v149);
													v208 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v209 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v178) as u64 * 4)) as *const u32).read_unaligned();
													if ((v209 == 4294967295u32)) {
														v217 = 0u32;
														break 'b39;
													} else {
														v214 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v215 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v178) as u64 * 4)) as *const u32).read_unaligned();
														v217 = v215;
														break 'b39;
													}
												}
												v219 = bsl_r(v178, add_r(v150, splat(v217 as u32)), v150);
												(v185, v186, v187, v188) = (v200, v201, v207, v219);
												break 'b24;
											} else {
												(v185, v186, v187, v188) = (v200, v201, v149, v150);
												break 'b24;
											}
										} else {
											(v185, v186, v187, v188) = (v147, v148, v149, v150);
											break 'b24;
										}
									}
									v189 = bic_r(v160, v122);
									v190 = any(&v189);
									if v190 {
										v221 = v146.wrapping_add(1u32);
										(v145, v146, v147, v148, v149, v150) = (v189, v221, v185, v186, v187, v188);
										continue 'l12;
									} else {
										(v153, v154, v155, v156) = (v186, v185, v187, v188);
										break 'b17;
									}
								} else {
									(v153, v154, v155, v156) = (v148, v147, v149, v150);
									break 'b17;
								}
							} else {
								(v153, v154, v155, v156) = (v148, v147, v149, v150);
								break 'b17;
							}
						}
						if v124 {
							'b30: {
								v225 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v225 != 0u32)) {
									v236 = 0u32;
									break 'b30;
								} else {
									v231 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v232 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v231);
									v234 = (((v232.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v236 = v234;
									break 'b30;
								}
							}
							v237 = v81.wrapping_add(28u64);
							v238 = (((v237 as u64)) as *const u32).read_unaligned();
							v239 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v238);
							v241 = (((v239.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v242 = 4u32.wrapping_mul(v137);
							v247 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v242 as u32), add_r(splat(v236 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
							v248 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 4u32, v247);
							if ((!v248)) {
								return ;
							} else {
								if v124 {
									v257 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v242 as u32), add_r(splat(v241 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
									v258 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 7u32, v257);
									if ((!v258)) {
										return ;
									} else {
										if v124 {
											v264 = v81.wrapping_add(72u64);
											v265 = (((v264 as u64)) as *const u32).read_unaligned();
											v266 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v265);
											v268 = (((v266.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v269 = v81.wrapping_add(76u64);
											v270 = (((v269 as u64)) as *const u32).read_unaligned();
											v271 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v270);
											v273 = (((v271.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v278 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v268 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
											v279 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 18u32, v278);
											if ((!v279)) {
												return ;
											} else {
												if v124 {
													v288 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v273) as u32), v156), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
													v289 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 19u32, v288);
													if ((!v289)) {
														return ;
													} else {
														if v124 {
															v296 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
															v297 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v296);
															i55575303f6515ff0(cx, fp.wrapping_add(27136), v123, v129, v132, v297, v134, v138, 9u32);
															v299 = (((v264 as u64)) as *const u32).read_unaligned();
															v300 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v299);
															v301 = (((v269 as u64)) as *const u32).read_unaligned();
															v302 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v301);
															v304 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
															v305 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v304);
															v306 = (((v237 as u64)) as *const u32).read_unaligned();
															v307 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v306);
															(v310, v311, v312, v313) = (v123, 0u32, splat(v268 as u32), splat(v273 as u32));
															'l52: loop {
																'b57: {
																	v314 = any(&v310);
																	if v314 {
																		v320 = splat(if ((v311 < v134)) { u32::MAX } else { 0 });
																		v321 = and_r(v310, v320);
																		v322 = any(&v321);
																		if v322 {
																			'b62: {
																				v325 = (l64(v139)[first(&v321) & 7] as u64);
																				v326 = (l64(v141)[first(&v321) & 7] as u64);
																				v327 = i02e38e5bde19f935(cx, fp.wrapping_add(27136), v321, v129, v132, v311, v138, v325, v326);
																				if ((!v327)) {
																					(v333, v334) = (v312, v313);
																					break 'b62;
																				} else {
																					if v322 {
																						'b72: {
																							v339 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v312));
																							v340 = add_r(v339, splat(8u32 as u32));
																							v342 = add64(splat64(v300 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
																							v343 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v344 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v321) as u64 * 4)) as *const u32).read_unaligned();
																							if ((v344 == 4294967295u32)) {
																								v350 = splat(4294967295u32 as u32);
																								break 'b72;
																							} else {
																								v350 = v313;
																								break 'b72;
																							}
																						}
																						'b82: {
																							{ let i = words2(v340); stj_u32(v321, v350, |j| ((0u64.wrapping_add((v300 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v352 = add_r(v339, splat(12u32 as u32));
																							v354 = add64(splat64(v300 as u64), cat_w(v352, R([vdupq_n_u32(0); 2])));
																							v355 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v356 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v321) as u64 * 4)) as *const u32).read_unaligned();
																							if ((v356 == 4294967295u32)) {
																								v363 = 0u32;
																								break 'b82;
																							} else {
																								v360 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v361 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v321) as u64 * 4)) as *const u32).read_unaligned();
																								v363 = v361;
																								break 'b82;
																							}
																						}
																						'b90: {
																							{ let i = words2(v352); stj_u32(v321, splat(v363 as u32), |j| ((0u64.wrapping_add((v300 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v365 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22272)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v366 = (((fp as u64).wrapping_add(22272).wrapping_add(first(&v321) as u64 * 4)) as *const u32).read_unaligned();
																							v367 = 4u32.wrapping_add(v366);
																							v369 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							(((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v369.wrapping_mul(v311).wrapping_add(v367))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v312)[last(&v321)] as u32));
																							v378 = bsl_r(v321, add_r(v312, splat(1u32 as u32)), v312);
																							v379 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v380 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v321) as u64 * 4)) as *const u32).read_unaligned();
																							if ((v380 == 4294967295u32)) {
																								v387 = 0u32;
																								break 'b90;
																							} else {
																								v384 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22528)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v385 = (((fp as u64).wrapping_add(22528).wrapping_add(first(&v321) as u64 * 4)) as *const u32).read_unaligned();
																								v387 = v385;
																								break 'b90;
																							}
																						}
																						v389 = bsl_r(v321, add_r(v313, splat(v387 as u32)), v313);
																						(v333, v334) = (v378, v389);
																						break 'b62;
																					} else {
																						(v333, v334) = (v312, v313);
																						break 'b62;
																					}
																				}
																			}
																			v335 = bic_r(v321, v122);
																			v336 = any(&v335);
																			if v336 {
																				v391 = v311.wrapping_add(1u32);
																				(v310, v311, v312, v313) = (v335, v391, v333, v334);
																				continue 'l52;
																			} else {
																				(v316, v317) = (v333, v334);
																				break 'b57;
																			}
																		} else {
																			(v316, v317) = (v312, v313);
																			break 'b57;
																		}
																	} else {
																		(v316, v317) = (v312, v313);
																		break 'b57;
																	}
																}
																if v124 {
																	(((v300.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v316)[last(&v123)] as u32));
																	(((v302.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v317)[last(&v123)] as u32));
																	(v400, v401, v402, v403) = (v123, 0u32, splat(v241 as u32), splat(v236 as u32));
																	'l65: loop {
																		'b75: {
																			v404 = any(&v400);
																			if v404 {
																				v410 = splat(if ((v401 < v134)) { u32::MAX } else { 0 });
																				v411 = and_r(v400, v410);
																				v412 = any(&v411);
																				if v412 {
																					'b85: {
																						v415 = v132.wrapping_add(324u64);
																						v416 = (((v415 as u64)) as *const u32).read_unaligned();
																						v423 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v416.wrapping_mul(v401).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v426 = splat(if ((v423.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																						v427 = and_r(v411, v426);
																						v428 = bic_r(v411, v427);
																						v429 = bic_r(v428, v122);
																						v430 = any(&v429);
																						if v430 {
																							v433 = i919c6eb12be9d486(cx, fp.wrapping_add(27136), v429, v129, v132, v401, v138);
																							if v433 {
																								v441 = (((v415 as u64)) as *const u32).read_unaligned();
																								v447 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v441.wrapping_mul(v401).wrapping_add(3u32))) as u64)));
																								(((v447 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v402))[last(&v429)] as u32));
																								v453 = bsl_r(v429, add_r(v402, splat(((v423 & 268435455u32)) as u32)), v402);
																								(v436, v437) = (v453, v403);
																								break 'b85;
																							} else {
																								v455 = (((v415 as u64)) as *const u32).read_unaligned();
																								v461 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v455.wrapping_mul(v401).wrapping_add(3u32))) as u64)));
																								(((v461 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v403))[last(&v429)] as u32));
																								v467 = bsl_r(v429, add_r(v403, splat(((v423 & 268435455u32)) as u32)), v403);
																								(v436, v437) = (v402, v467);
																								break 'b85;
																							}
																						} else {
																							(v436, v437) = (v402, v403);
																							break 'b85;
																						}
																					}
																					v438 = bic_r(v411, v122);
																					v439 = any(&v438);
																					if v439 {
																						v469 = v401.wrapping_add(1u32);
																						(v400, v401, v402, v403) = (v438, v469, v436, v437);
																						continue 'l65;
																					} else {
																						(v406, v407) = (v437, v436);
																						break 'b75;
																					}
																				} else {
																					(v406, v407) = (v403, v402);
																					break 'b75;
																				}
																			} else {
																				(v406, v407) = (v403, v402);
																				break 'b75;
																			}
																		}
																		if v124 {
																			(((v305.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v406)[last(&v123)] as u32));
																			(((v305.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			(((v307.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v407)[last(&v123)] as u32));
																			(((v307.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			return ;
																		} else {
																			return ;
																		}
																	}
																} else {
																	return ;
																}
															}
														} else {
															return ;
														}
													}
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
							}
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
		}
	}
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ee5008599b7f50a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v33: R<2>;
	let mut v42: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<4>;
	let mut v178: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v180: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v181: R<2>;
	let mut v203: R<2>;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v199: R<2>;
	let mut v206: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v208: R<2>;
	let mut v315: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v285: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a6, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = i4affa985f4d68392(cx, fp.wrapping_add(37376), v60, v65, a3, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 2]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = icc55f4cbcd20704f(cx, fp.wrapping_add(37376), v91, a0, v104, a3, a4, a5, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 2]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 368);
						v144 = fla((fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							i86b2e97bcd0a1571(cx, fp.wrapping_add(37376), v28, a0, a6);
							v153 = fla((fp as u64).wrapping_add(55296), 368);
							cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						} else {
							i132e64be3254b9d7(cx, fp.wrapping_add(37376), v28, v145, a6);
							v157 = fla((fp as u64).wrapping_add(55296), 368);
							cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v28, 368);
					v161 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v163 = fla((fp as u64).wrapping_add(12056), 368);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 2]));
					stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v169 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v173 = i3d6b1032ff353a66(cx, fp.wrapping_add(37376), v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 2]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = icc55f4cbcd20704f(cx, fp.wrapping_add(37376), v236, a0, v242, a3, a6, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v236);
																	v252 = icc55f4cbcd20704f(cx, fp.wrapping_add(37376), v236, a0, v244, a3, a6, v176, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = icc55f4cbcd20704f(cx, fp.wrapping_add(37376), v264, a0, v274, a3, a6, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 2]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = icc55f4cbcd20704f(cx, fp.wrapping_add(37376), v299, a0, v304, a3, a6, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = icc55f4cbcd20704f(cx, fp.wrapping_add(37376), v299, a0, v306, a3, a4, a5, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = i3d6b1032ff353a66(cx, fp.wrapping_add(37376), v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `phase_freeze`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ef3a793db30804e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	ibe55576298da7a80(cx, fp.wrapping_add(22528), v4, a0);
	v20 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	i827bbcdaa8554d4e(cx, fp.wrapping_add(22528), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(14080);
	i179d596bd248c2d8(cx, fp.wrapping_add(22528), v4, a0, a1);
	v31 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 248);
	v33 = i26138d0e7ea47327(cx, fp.wrapping_add(22528), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	i827bbcdaa8554d4e(cx, fp.wrapping_add(22528), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	i827bbcdaa8554d4e(cx, fp.wrapping_add(22528), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `enc_slope`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1efb8584205d3c67(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	'b3: {
		v6 = k;
		v17 = clt_r(a2, splat(2u32 as u32));
		v18 = and_r(v6, v17);
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			v22 = fla((fp as u64).wrapping_add(768), 4);
			v23 = fla((fp as u64).wrapping_add(7424), 4);
			{ let v: R<4> = a1; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = fla((fp as u64).wrapping_add(7680), 4);
			{ let v: R<4> = sar64(a1, ((63i64 as i64) as u32) % 64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v29 = fla((fp as u64).wrapping_add(8192), 4);
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v31 = fla((fp as u64).wrapping_add(1792), 4);
			cpyw((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v19, 16);
			{ let v: R<4> = a0; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = sar64(a0, ((63i64 as i64) as u32) % 64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v38 = fla((fp as u64).wrapping_add(2304), 4);
			cpyw((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v19, 16);
			v40 = fla((fp as u64).wrapping_add(7168), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(1792), &v19, 16);
			v42 = fla((fp as u64).wrapping_add(7680), 4);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(2304), &v19, 16);
			v44 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v45 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v46 = sub64(v44, v45);
			v47 = fla((fp as u64).wrapping_add(7424), 4);
			v48 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v49 = v48;
			v50 = fla((fp as u64).wrapping_add(7936), 4);
			v51 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v53 = sub64(v49, v51);
			v54 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v55 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v57 = lt64(v54, v55);
			v58 = bic_r(v19, v57);
			v62 = sub64(v53, cat_w(bsl_r(v58, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
			v63 = fla((fp as u64).wrapping_add(8704), 4);
			v64 = add64(v63, splat64(0u64 as u64));
			{ let v: R<4> = v46; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v66 = add64(v63, splat64(256u64 as u64));
			{ let v: R<4> = v62; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v68 = fla((fp as u64).wrapping_add(1280), 4);
			cpyw((fp as u64).wrapping_add(1280), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(8704), &v19, 16);
			v72 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v73 = lt64s(v72, splat64((0i64 as i64) as u64));
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v77 = fla((fp as u64).wrapping_add(4096), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(7424), &v19, 16);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(768), &v19, 16);
			v81 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v82 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v83 = sub64(v81, v82);
			v84 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v85 = v84;
			v86 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v88 = sub64(v85, v86);
			v89 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v90 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v92 = lt64(v89, v90);
			v93 = bic_r(v19, v92);
			v97 = sub64(v88, cat_w(bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
			{ let v: R<4> = v83; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = v97; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v100 = fla((fp as u64).wrapping_add(3584), 4);
			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(8704), &v19, 16);
			v103 = fla((fp as u64).wrapping_add(7936), 4);
			cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v19, 16);
			v105 = v73;
			v106 = and_r(v19, v105);
			v107 = bic_r(v19, v105);
			v108 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v109 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v111 = bsl_w(v107, v109, v108);
			v112 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v113 = fla((fp as u64).wrapping_add(8192), 4);
			v114 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v115 = bsl_w(v107, v114, v112);
			v116 = fla((fp as u64).wrapping_add(9216), 4);
			v117 = v111;
			{ let v: R<4> = v117; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = v115; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v122 = fla((fp as u64).wrapping_add(3072), 4);
			cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v19, 16);
			v126 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v128 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v129 = shl64(v126, (16u64 as u32) % 64);
			v130 = shr64(v126, (48u64 as u32) % 64);
			v132 = shl64(bsl_w(v19, { let w0 = l64(v130); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v134 = orr_r(v132, shr64(v129, (32u64 as u32) % 64));
			v135 = bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
			v137 = shl64(bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v140 = orr_r(v137, and_r(v129, splat64(((4294967295u32 as u64)) as u64)));
			v141 = shl64(v135, (32u64 as u32) % 64);
			v143 = orr_r(v141, bsl_w(v19, { let w0 = l64(v140); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
			v145 = sub64(splat64(0u64 as u64), v143);
			v148 = bsl_w(v19, bsl_w(v107, v143, v145), splat64((0i64 as i64) as u64));
			v151 = v148;
			break 'b3;
		} else {
			v151 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v151;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1f11682e4adc824d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i57f281e47682fd2d(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib4f0323084cb74e7(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ff3806a70fe506e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i11d6295dc5d77c10(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = i11d6295dc5d77c10(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2092fa7ad8d81558(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v101: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v118: R<2>;
	'b5: {
		v8 = k;
		v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v24 = idd88509ad8022f9c(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i1863b1d16f01345d(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = i9b18d0e95bd12272(cx, fp.wrapping_add(3584), v37, a0, a1, a2, 2u32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v46 = icb81523e1dbb6364(cx, fp.wrapping_add(5632), v37, a0, v44, and_r(v25, splat(1023u32 as u32)), 8u32);
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<2, 4>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = i0f49d8220197715b(cx, fp.wrapping_add(3584), v107, a0, a1, a2, 1u32, v97);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<2, 4>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `text_hex`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i209dd23451b4ade3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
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

/// `clif_col_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i20ba4e2f622be348(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i5b7ad6d9cc2dd407(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `desc_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i20da52abc35fd108(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `work_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21153c6e1143428c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((fp as u64).wrapping_add(3072), 64);
	stj_u64(v1, splat64(v26 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v29, |j| (((fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v33, |j| (((fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v36, |j| (((fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v39, |j| (((fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v44, |j| (((fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v47, |j| (((fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v50, |j| (((fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v53, |j| (((fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v61, |j| (((fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v64, |j| (((fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v67, |j| (((fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `phase_seal`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21172accf3233578(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (fp as u64).wrapping_add(10240);
				i179d596bd248c2d8(cx, fp.wrapping_add(18944), v15, a0, a2);
				v38 = (fp as u64).wrapping_add(36352);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 248);
				v40 = i26138d0e7ea47327(cx, fp.wrapping_add(18944), v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = if4d177b29973b08b(cx, fp.wrapping_add(18944), v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = i386d30c04c5d850a(cx, fp.wrapping_add(18944), v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i215e3f464d461f1f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v31: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u64;
	v1 = k;
	v16 = (fp as u64).wrapping_add(6656);
	v17 = 8u32.wrapping_mul(a2);
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v1, a0, ((v57 as u32)));
	v60 = (fp as u64).wrapping_add(25344);
	(((v60 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(((v31 as u64))));
	v64 = (fp as u64).wrapping_add(25352);
	(((v64 as u64)) as *mut u64).write_unaligned(v39.wrapping_add(((v45 as u64))));
	v68 = (fp as u64).wrapping_add(25360);
	(((v68 as u64)) as *mut u64).write_unaligned(v59);
	v70 = (fp as u64).wrapping_add(25368);
	(((v70 as u64)) as *mut u64).write_unaligned(a3);
	v72 = (fp as u64).wrapping_add(25376);
	(((v72 as u64)) as *mut u64).write_unaligned(0u64);
	v74 = (((v64 as u64)) as *const u64).read_unaligned();
	ie9c0ea6dceb6574a(cx, fp.wrapping_add(36864), v1, v74, v51, v60.wrapping_add(40u64));
	v77 = (fp as u64).wrapping_add(31232);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v60 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	v82 = (fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (fp as u64).wrapping_add(17920);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	return ;
}

/// `src_place_pass`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i217234a587d65065(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i4c4c6ba2c458a1df(cx, fp.wrapping_add(9728), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21f9759e2a690a97(cx: Cx) {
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
	i81361d4deed694b3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2204c4615ee00890(cx: Cx) {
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
	if2d117c2032da4f3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i228643846e6c837f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i323ff3faab625051(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22a84a9807f90ae0(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				ibe8b6f02b109bb1b(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 4);
				i21153c6e1143428c(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(59904), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 4);
				i99e211817eeed7d0(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				id1433abf39a768d1(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i38457d9ea661710b(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_index`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22ad5fb368a82ba8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = i01c932f42b49f5f8(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i6cc778e81e460250(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i9ce2b68443406aae(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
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

