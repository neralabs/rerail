//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8142065d1f826b8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v51: R<1>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<1>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v139: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v140: R<1>;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v160: bool;
	let mut v162: u32;
	let mut v167: i64;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v230: R<1>;
	let mut v227: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u64;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v251: u64;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v263: u32;
	let mut v207: u32;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v274: u32;
	let mut v210: u64;
	let mut v243: u32;
	let mut v266: u32;
	let mut v267: u32;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v286: R<1>;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v316: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: u32;
	let mut v302: u32;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v304: u32;
	let mut v329: u32;
	let mut v331: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v343: u32;
	let mut v341: u32;
	let mut v347: u32;
	let mut v350: u32;
	let mut v351: u64;
	let mut v352: u64;
	let mut v353: u64;
	let mut v355: u64;
	let mut v356: u32;
	let mut v360: bool;
	let mut v364: u32;
	let mut v365: u32;
	let mut v371: u32;
	let mut v383: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v597: u64;
	let mut v598: u64;
	let mut v405: R<1>;
	let mut v408: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v461: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v469: u64;
	let mut v470: u64;
	let mut v471: u32;
	let mut v480: u32;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v487: u32;
	let mut v529: R<2>;
	let mut v531: u64;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v542: R<1>;
	let mut v546: bool;
	let mut v589: u32;
	let mut v550: u32;
	let mut v558: u32;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v561: R<1>;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v578: u32;
	v17 = k;
	v51 = R([vdupq_n_u32(0); 1]);
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v17, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words1(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 15] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = a27.wrapping_add(0u64);
		v117 = (((v116 as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			v144 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v74, v144);
			v147 = (((v145.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v147 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v152 = (((v88.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v74, v152);
					v155 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v74, v155);
					if v104 {
						if v104 {
							v182 = v156.wrapping_add(328u64);
							v183 = (((v182 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v183 as u32)))) {
								v162 = 0u32;
								'l25: loop {
									'b32: {
										v167 = (((v156.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v162)) as u64))) as u64)) as *const i64).read_unaligned();
										v168 = (v167 as u32);
										v169 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v103, 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v172 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v174 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v176 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v178 = (l64(v169)[first(&v103) & 15] as u64);
										v179 = if39463800ce6d195(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, v153, v168, 0u32, v178);
										if ((v179 == 4294967295u32)) {
											break 'b32;
										} else {
											if v104 {
												(((v153.wrapping_add(((v179 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v198 = v153.wrapping_add(((v179.wrapping_add(8u32) as u64)));
												v199 = v153.wrapping_add(376u64);
												v200 = (((v199 as u64)) as *const u64).read_unaligned();
												(((v198 as u64)) as *mut u32).write_unaligned(((v200 as u32)));
												(((v199 as u64)) as *mut u64).write_unaligned(((v179 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v104 {
										v207 = v162.wrapping_add(1u32);
										if v104 {
											v210 = (((v182 as u64)) as *const u64).read_unaligned();
											if ((v207 < ((v210 as u32)))) {
												v162 = v207;
												continue 'l25;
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
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v160 = any(&v17);
				if v160 {
					'b31: {
						if v160 {
							(v220, v221, v222) = (v17, 0u32, v51);
							'l30: loop {
								'b41: {
									v227 = (((base_on(&v220, (v145.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v221)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v227 == 4294967295u32)) {
										v236 = orr_r(v222, v220);
										v239 = v236;
										break 'b41;
									} else {
										v239 = v222;
										break 'b41;
									}
								}
								v240 = bic_r(v220, v239);
								v241 = any(&v240);
								if v241 {
									v243 = v221.wrapping_add(1u32);
									if v241 {
										if ((v243 < 8u32)) {
											(v220, v221, v222) = (v240, v243, v239);
											continue 'l30;
										} else {
											v230 = v239;
											break 'b31;
										}
									} else {
										v230 = v239;
										break 'b31;
									}
								} else {
									v230 = v239;
									break 'b31;
								}
							}
						} else {
							v230 = v51;
							break 'b31;
						}
					}
					v231 = bic_r(v17, v230);
					v232 = any(&v231);
					if v232 {
						'b50: {
							v251 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v74 as u64) as *const u8, (v251 as u64) as *mut u8, 176);
							v253 = (((v91 as u64)) as *const u64).read_unaligned();
							v255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v231, v251, ((v253 as u32)));
							v257 = (((v255.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v258 = (v257 as u32);
							v263 = (((v145.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v258)) as u64))) as u64)) as *const u32).read_unaligned();
							if v232 {
								if ((0u32 < v258)) {
									(v266, v267) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v268 = add_r(splat(v266 as u32), a30);
											v269 = clt_r(v268, splat(v258 as u32));
											v270 = v269;
											v271 = and_r(v231, v270);
											v272 = any(&v271);
											if v272 {
												v286 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v268), splat(0u32 as u32))));
												v289 = ld_u64((0u64.wrapping_add((v255 as u64))) as *const u8, ix_on(v271, v286), 1);
												v292 = i5a9131d679136806(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v271, v153, (lo::<1, 2>(v289)));
												v294 = bsl_r(v271, ceq_r(v292, splat(4294967295u32 as u32)), v269);
												v297 = v294;
												break 'b63;
											} else {
												v297 = v269;
												break 'b63;
											}
										}
										v298 = v297;
										v299 = bic_r(v231, v298);
										v301 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v302 = v267.wrapping_add(v301);
										if v232 {
											v304 = v266.wrapping_add(a31);
											if v232 {
												if ((v304 < v258)) {
													(v266, v267) = (v304, v302);
													continue 'l55;
												} else {
													v274 = v302;
													break 'b50;
												}
											} else {
												v274 = v302;
												break 'b50;
											}
										} else {
											v274 = v302;
											break 'b50;
										}
									}
								} else {
									v274 = 0u32;
									break 'b50;
								}
							} else {
								v274 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v275 = and_r(v231, v102);
							v276 = any(&v275);
							if v276 {
								(((v116 as u64)) as *mut u32).write_unaligned(v274);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v316 = (((v116 as u64)) as *const u32).read_unaligned();
							if v276 {
								v319 = i43897a8d6c32ca87(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v275, v153, v316);
								v320 = bsl_r(v275, splat(v319 as u32), splat(0u32 as u32));
								v323 = v320;
								break 'b68;
							} else {
								v323 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v276 {
								(((v116 as u64)) as *mut u32).write_unaligned((words1(v323)[last(&v275)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v329 = (((v116 as u64)) as *const u32).read_unaligned();
							v331 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v153, v316);
							v333 = (((v153.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v334 = (v333 as u32);
							if ((v334 == 0u32)) {
								v343 = 0u32;
								break 'b78;
							} else {
								v341 = (((v153.wrapping_add(((v334.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v343 = v341;
								break 'b78;
							}
						}
						'b81: {
							if ((v331 != v343)) {
								v347 = 32u32.wrapping_add(4u32.wrapping_mul(v331));
								v350 = v347;
								break 'b81;
							} else {
								v350 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v351 = v153.wrapping_add(352u64);
							v352 = (((v351 as u64)) as *const u64).read_unaligned();
							v353 = 384u64.wrapping_add(v352);
							v355 = v353.wrapping_add(((v350 as u64)));
							v356 = v316.wrapping_sub(v329);
							v360 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v99, 12u32, v355.wrapping_add((((v356 as u64)).wrapping_mul(64u64))));
							if v360 {
								v364 = 1u32;
								break 'b84;
							} else {
								v364 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v365 = i5db0ece48326c117(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v364, a30, a31, a27);
							if v276 {
								(((v116 as u64)) as *mut u32).write_unaligned(v365);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v371 = (((v116 as u64)) as *const u32).read_unaligned();
						if ((v371 == 0u32)) {
							return ;
						} else {
							if v232 {
								'b94: {
									if ((v350 != 0u32)) {
										i1e5eff75210eab92(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v153, v331, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v383 = (((v351 as u64)) as *const u64).read_unaligned();
									v385 = 384u32.wrapping_add(((v383 as u32)));
									if v232 {
										if ((0u32 < v258)) {
											(v387, v388, v389) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v390 = add_r(splat(v387 as u32), a30);
													v391 = clt_r(v390, splat(v258 as u32));
													v392 = v391;
													v393 = and_r(v231, v392);
													v394 = any(&v393);
													if v394 {
														v405 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v390), splat(0u32 as u32))));
														v408 = ld_u64((0u64.wrapping_add((v255 as u64))) as *const u8, ix_on(v393, v405), 1);
														v411 = bsl_r(v393, (lo::<1, 2>(v408)), splat(0u32 as u32));
														v412 = i5a9131d679136806(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v393, v153, v411);
														v413 = bsl_r(v393, v412, splat(4294967295u32 as u32));
														v415 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v390));
														v418 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v393, v415), 1);
														v419 = bsl_r(v393, v418, splat(0u32 as u32));
														(v422, v423, v424) = (v413, v419, v411);
														break 'b107;
													} else {
														(v422, v423, v424) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v426 = and_r(v391, ceq_r(v422, splat(4294967295u32 as u32)));
													v427 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v428 = v426;
													v429 = bic_r(v231, v428);
													v430 = bsl_r(v429, splat(0u32 as u32), splat(1u32 as u32));
													v431 = fla((cx.fp as u64).wrapping_add(26880), 8);
													i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v430, a30, a31, a27);
													v433 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v231, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v231, 8);
													v436 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v437 = fla((cx.fp as u64).wrapping_add(27392), 8);
													i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v423, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v231, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v231, 8);
													v442 = clt_r(v388, splat(v329 as u32));
													v443 = and_r(v231, v442);
													v444 = bic_r(v231, v442);
													v445 = sub_r(splat(v329 as u32), v388);
													v446 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v447 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v449 = clt_r(v445, v447);
													v450 = bic_r(v443, v449);
													v451 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v453 = bsl_r(v444, splat(0u32 as u32), bsl_r(v450, v451, v445));
													if v276 {
														(v459, v460) = (v275, 0u32);
														'l110: loop {
															v461 = any(&v459);
															if v461 {
																v464 = clt_r(splat(v460 as u32), v453);
																v465 = and_r(v459, v464);
																v466 = any(&v465);
																if v466 {
																	v469 = v153.wrapping_add(376u64);
																	v470 = (((v469 as u64)) as *const u64).read_unaligned();
																	v471 = (v470 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v460) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v471);
																	v480 = (((v153.wrapping_add(((v471.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v469 as u64)) as *mut u64).write_unaligned(((v480 as u64)));
																	v483 = bic_r(v465, v230);
																	v484 = any(&v483);
																	if v484 {
																		v487 = v460.wrapping_add(1u32);
																		(v459, v460) = (v483, v487);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v394 {
														'b124: {
															v490 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v491 = add_r(v388, v490);
															v493 = cne_r(v422, splat(4294967295u32 as u32));
															v494 = bic_r(v393, v493);
															v496 = clt_r(v491, splat(v329 as u32));
															v497 = and_r(v494, v496);
															v498 = bic_r(v494, v496);
															v499 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v500 = add_r(splat(1u32 as u32), v499);
															v504 = ld_u32(base_on(&v497, 0u64.wrapping_add((a28 as u64))), ix_on(v497, v500), 4);
															v509 = bsl_r(v494, bsl_r(v498, add_r(splat(v385 as u32), mul_r(sub_r(v491, splat(v329 as u32)), splat(64u32 as u32))), v504), v422);
															v510 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v511 = add_r(v389, v510);
															v512 = add_r(v509, splat(4u32 as u32));
															{ let i = words1(v512); stj_u32(v393, splat(0u32 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v394 {
																(v525, v526) = (v393, 0u32);
																'l123: loop {
																	v529 = add64(add64(splat64(v153 as u64), cat_w(v509, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v531 = (2u32.wrapping_mul(v526) as u64);
																	{ let i = words1(v509); stj_u16(v525, splat(0u16 as u32), |j| ((0u64.wrapping_add((v153 as u64)).wrapping_add(8u64).wrapping_add((v531 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v534 = bic_r(v525, v230);
																	v535 = any(&v534);
																	if v535 {
																		v550 = v526.wrapping_add(1u32);
																		if v535 {
																			if ((v550 < 4u32)) {
																				(v525, v526) = (v534, v550);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v537 = bic_r(v393, v230);
															v538 = add_r(v509, splat(24u32 as u32));
															{ let i = words1(v538); stj_u32(v537, splat(8u32 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v542 = add_r(v509, splat(28u32 as u32));
															{ let i = words1(v542); stj_u32(v537, splat(0u32 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v546 = any(&v537);
															if v546 {
																v558 = 0u32;
																'l135: loop {
																	v559 = add_r(v509, splat(32u32 as u32));
																	v560 = 4u32.wrapping_mul(v558);
																	v561 = add_r(v559, splat(v560 as u32));
																	v563 = add64(splat64(v153 as u64), cat_w(v561, R([vdupq_n_u32(0); 1])));
																	v565 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v537, v145, v258, v263, add_r(v511, v423), v558);
																	v566 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v537, v145, v258, v263, v511, v558);
																	{ let i = words1(v561); stj_u32(v537, sub_r(v565, v566), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v546 {
																		v578 = v558.wrapping_add(1u32);
																		if v546 {
																			if ((v578 < 8u32)) {
																				v558 = v578;
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														{ let i = words1(v509); stj_u32(v537, v424, |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v573 = and_r(v537, v428);
														v574 = any(&v573);
														if v574 {
															i9736e7c95a9acfa0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v573, v153, v509);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v518 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v519 = add_r(v388, v518);
												v520 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v521 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v522 = add_r(v389, v521);
												if v232 {
													v589 = v387.wrapping_add(a31);
													if v232 {
														if ((v589 < v258)) {
															(v387, v388, v389) = (v589, v519, v522);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v276 {
									v597 = v153.wrapping_add(368u64);
									v598 = (((v597 as u64)) as *const u64).read_unaligned();
									(((v597 as u64)) as *mut u64).write_unaligned(v598.wrapping_add(((v316 as u64))));
									if ((v316 > v329)) {
										(((v351 as u64)) as *mut u64).write_unaligned(((v385.wrapping_add(v356.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id86c1eb2fe08d2be(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b5: {
		v1 = k;
		v6 = (cx.fp as u64).wrapping_add(3072);
		v7 = (cx.fp as u64).wrapping_add(11008);
		i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v9 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 248);
		v12 = i466b70883b9bd74a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
		if ((v12 >= 2u64)) {
			if ((((a1 as u64)) <= v12)) {
				v19 = (cx.fp as u64).wrapping_add(19200);
				v20 = (cx.fp as u64).wrapping_add(21248);
				i1755e7fe17d6c244(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6, a1);
				v22 = (cx.fp as u64).wrapping_add(38912);
				core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
				v25 = (((v19 as u64)) as *const u32).read_unaligned();
				if ((v25 == 5u32)) {
					v36 = (cx.fp as u64).wrapping_add(23552);
					core::ptr::copy((v19 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v29 = (cx.fp as u64).wrapping_add(19200);
	ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
	v31 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
	v33 = (cx.fp as u64).wrapping_add(23552);
	core::ptr::copy((v29 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
	return ;
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id86e13662ca9a18a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v17: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v61: u32;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v78: R<1>;
	let mut v84: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: u64;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: u64;
	let mut v194: i64;
	let mut v195: i64;
	let mut v196: i64;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v286: u64;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v310: i64;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v321: bool;
	let mut v498: u64;
	let mut v499: u64;
	let mut v500: R<1>;
	let mut v501: u64;
	let mut v502: u64;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v346: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v359: u64;
	let mut v360: u64;
	let mut v361: u64;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v412: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v387: i64;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v425: i64;
	let mut v426: R<2>;
	let mut v427: i64;
	let mut v429: i64;
	let mut v431: u64;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v451: u32;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v468: i64;
	let mut v469: i64;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v485: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v50 = a0.wrapping_add(24u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v52 = a0.wrapping_add(8u64);
		v53 = (((v52 as u64)) as *const u64).read_unaligned();
		v54 = a0.wrapping_add(32u64);
		v55 = (((v52 as u64)) as *const u64).read_unaligned();
		v56 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v1, v53, v54, v55, a2);
		v61 = (((v51.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v56)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((v61 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v68, v69, v70) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v68, v69, v70) = (v1, v6, v17);
			break 'b3;
		}
	}
	'b7: {
		v71 = any(&v68);
		if v71 {
			v73 = (((v52 as u64)) as *const u64).read_unaligned();
			v74 = (((v52 as u64)) as *const u64).read_unaligned();
			v75 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v68, v73, v54, v74, splat(a2 as u32));
			(v80, v81, v82, v83) = (v68, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v84 = any(&v80);
					if v84 {
						v95 = cne_r(v81, splat(4294967295u32 as u32));
						v96 = and_r(v80, v95);
						v97 = any(&v96);
						if v97 {
							v100 = (((v50 as u64)) as *const u64).read_unaligned();
							v101 = (((v52 as u64)) as *const u64).read_unaligned();
							v102 = (((v52 as u64)) as *const u64).read_unaligned();
							v103 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v96, v101, v54, v102, v81);
							v105 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v103));
							v108 = ld_u32((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v96, v105), 1);
							v113 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v108, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
							v114 = and_r(v96, v113);
							v116 = ceq_r(v82, splat(0u32 as u32));
							v117 = bic_r(v114, v116);
							v119 = bsl_r(v114, bsl_r(v117, v83, v81), v83);
							v121 = bsl_r(v114, add_r(v82, splat(1u32 as u32)), v82);
							v122 = bic_r(v96, v69);
							v123 = any(&v122);
							if v123 {
								v126 = (((v52 as u64)) as *const u64).read_unaligned();
								v127 = (((v52 as u64)) as *const u64).read_unaligned();
								v128 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v122, v126, v54, v127, v81);
								v129 = (((v52 as u64)) as *const u64).read_unaligned();
								v130 = (((v52 as u64)) as *const u64).read_unaligned();
								v131 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v122, v129, v54, v130, splat(a2 as u32));
								v133 = clt_r(v128, v131);
								v134 = bic_r(v122, v133);
								v135 = bsl_r(v134, splat(4294967295u32 as u32), v128);
								(v80, v81, v82, v83) = (v122, v135, v121, v119);
								continue 'l6;
							} else {
								(v86, v87) = (v121, v119);
								break 'b12;
							}
						} else {
							(v86, v87) = (v82, v83);
							break 'b12;
						}
					} else {
						(v86, v87) = (v82, v83);
						break 'b12;
					}
				}
				'b17: {
					v88 = bic_r(v68, v69);
					v90 = cne_r(v86, splat(1u32 as u32));
					v91 = and_r(v88, v90);
					v92 = any(&v91);
					if v92 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v139 = bsl_r(v91, splat(5u32 as u32), splat(v70 as u32));
						v140 = orr_r(v69, v91);
						(v143, v144) = (v140, v139);
						break 'b17;
					} else {
						(v143, v144) = (v69, splat(v70 as u32));
						break 'b17;
					}
				}
				v145 = bic_r(v88, v143);
				v146 = any(&v145);
				if v146 {
					'b22: {
						v148 = if859f8413f065421(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v145, a0, v87, 29u32);
						v150 = cne_r(v148, splat(4294967295u32 as u32));
						v151 = and_r(v145, v150);
						v152 = any(&v151);
						if v152 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(v87)[last(&v151)] as u32));
							v156 = bsl_r(v151, splat(6u32 as u32), v144);
							v157 = orr_r(v143, v151);
							(v160, v161) = (v157, v156);
							break 'b22;
						} else {
							(v160, v161) = (v143, v144);
							break 'b22;
						}
					}
					v162 = bic_r(v145, v160);
					v163 = any(&v162);
					if v163 {
						'b27: {
							v165 = if8dd8012e512b8ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v162, a0, a2, 28u32);
							v167 = cne_r(v165, splat(4294967295u32 as u32));
							v168 = and_r(v162, v167);
							v169 = any(&v168);
							if v169 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v173 = bsl_r(v168, splat(7u32 as u32), v161);
								v174 = orr_r(v160, v168);
								(v177, v178) = (v174, v173);
								break 'b27;
							} else {
								(v177, v178) = (v160, v161);
								break 'b27;
							}
						}
						v179 = bic_r(v162, v177);
						v180 = any(&v179);
						if v180 {
							v182 = (cx.fp as u64).wrapping_add(1792);
							v183 = i3ede4692233ea699(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v179, a0, v87, v182, a3);
							v185 = cne_r(v183, splat(4294967295u32 as u32));
							v186 = and_r(v179, v185);
							v187 = bsl_r(v186, v183, v178);
							v188 = orr_r(v177, v186);
							v189 = bic_r(v179, v188);
							v190 = any(&v189);
							if v190 {
								'b34: {
									v193 = a0.wrapping_add(168u64);
									v194 = (((v193 as u64)) as *const i64).read_unaligned();
									v195 = (a2 as i64);
									v196 = (((v182 as u64)) as *const i64).read_unaligned();
									ibd71978346625567(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v189, a1, 0u32, splat64(v194 as u64), splat64(v195 as u64), splat64(v196 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v198 = if859f8413f065421(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v189, a0, v87, 30u32);
									v200 = cne_r(v198, splat(4294967295u32 as u32));
									v201 = and_r(v189, v200);
									v202 = any(&v201);
									if v202 {
										v205 = i2499122fc8248d0c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v201, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v198, a3);
										v207 = cne_r(v205, splat(4294967295u32 as u32));
										v208 = and_r(v201, v207);
										v209 = bsl_r(v208, v205, v187);
										v210 = orr_r(v188, v208);
										(v213, v214) = (v210, v209);
										break 'b34;
									} else {
										(v213, v214) = (v188, v187);
										break 'b34;
									}
								}
								v215 = bic_r(v189, v213);
								v216 = any(&v215);
								if v216 {
									v218 = if8dd8012e512b8ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v215, a0, a2, 27u32);
									v220 = ceq_r(v218, splat(4294967295u32 as u32));
									v221 = and_r(v215, v220);
									v222 = bsl_r(v221, splat(4294967295u32 as u32), v214);
									v223 = orr_r(v213, v221);
									v224 = bic_r(v215, v223);
									v225 = any(&v224);
									if v225 {
										'b41: {
											v228 = (((v50 as u64)) as *const u64).read_unaligned();
											v229 = (((v52 as u64)) as *const u64).read_unaligned();
											v230 = (((v52 as u64)) as *const u64).read_unaligned();
											v231 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v224, v229, v54, v230, v218);
											v233 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v231));
											v236 = ld_u32((0u64.wrapping_add((v228 as u64))) as *const u8, ix_on(v224, v233), 1);
											v239 = cne_r(and_r(v236, splat(65535u32 as u32)), splat(23u32 as u32));
											v240 = and_r(v224, v239);
											v241 = any(&v240);
											if v241 {
												(((a3 as u64)) as *mut u32).write_unaligned((words1(v218)[last(&v240)] as u32));
												v245 = bsl_r(v240, splat(8u32 as u32), v222);
												v246 = orr_r(v223, v240);
												(v249, v250) = (v246, v245);
												break 'b41;
											} else {
												(v249, v250) = (v223, v222);
												break 'b41;
											}
										}
										v251 = bic_r(v224, v249);
										v252 = any(&v251);
										if v252 {
											v254 = (((v52 as u64)) as *const u64).read_unaligned();
											v255 = (((v52 as u64)) as *const u64).read_unaligned();
											v256 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v251, v254, v54, v255, v218);
											(v259, v260, v261, v262, v263) = (v251, v256, v249, splat((0i64 as i32) as u32), v250);
											'l44: loop {
												'b49: {
													v264 = any(&v259);
													if v264 {
														v272 = cne_r(v260, splat(4294967295u32 as u32));
														v273 = and_r(v259, v272);
														v274 = any(&v273);
														if v274 {
															'b54: {
																v277 = i0ee95567bd82a751(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v273, a0, v260);
																v279 = ceq_r(v277, R([vdupq_n_u32(0); 1]));
																v280 = and_r(v273, v279);
																v281 = bic_r(v273, v280);
																v282 = bic_r(v281, v261);
																v283 = any(&v282);
																if v283 {
																	'b55: {
																		v286 = (((v50 as u64)) as *const u64).read_unaligned();
																		v287 = (((v52 as u64)) as *const u64).read_unaligned();
																		v288 = (((v52 as u64)) as *const u64).read_unaligned();
																		v289 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v282, v287, v54, v288, v260);
																		v291 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v289));
																		v294 = ld_u32((0u64.wrapping_add((v286 as u64))) as *const u8, ix_on(v282, v291), 1);
																		v295 = and_r(v294, splat(65535u32 as u32));
																		v297 = ceq_r(v295, splat(25u32 as u32));
																		v298 = and_r(v282, v297);
																		v299 = bic_r(v282, v297);
																		v300 = any(&v298);
																		if v300 {
																			v310 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v311 = i553ae28951571168(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v298, a0, a1, splat(a2 as u32), v262, splat64(v310 as u64), v260, a3);
																			v313 = cne_r(v311, splat(4294967295u32 as u32));
																			v314 = and_r(v298, v313);
																			v315 = bsl_r(v314, v311, v263);
																			v316 = orr_r(v261, v314);
																			(v319, v320) = (v315, v316);
																			break 'b55;
																		} else {
																			(v319, v320) = (v263, v261);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v321 = any(&v299);
																		if v321 {
																			'b65: {
																				v324 = ceq_r(v295, splat(26u32 as u32));
																				v325 = and_r(v299, v324);
																				v326 = bic_r(v299, v324);
																				v327 = any(&v325);
																				if v327 {
																					'b66: {
																						v337 = if859f8413f065421(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v325, a0, v260, 33u32);
																						v339 = ceq_r(v337, splat(4294967295u32 as u32));
																						v340 = and_r(v325, v339);
																						v341 = any(&v340);
																						if v341 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v340)] as u32));
																							v349 = bsl_r(v340, splat(9u32 as u32), v319);
																							v350 = orr_r(v320, v340);
																							(v353, v354) = (v350, v349);
																							break 'b66;
																						} else {
																							(v353, v354) = (v320, v319);
																							break 'b66;
																						}
																					}
																					v355 = bic_r(v325, v280);
																					v356 = bic_r(v355, v353);
																					v357 = any(&v356);
																					if v357 {
																						'b78: {
																							v359 = (((v50 as u64)) as *const u64).read_unaligned();
																							v360 = (((v52 as u64)) as *const u64).read_unaligned();
																							v361 = (((v52 as u64)) as *const u64).read_unaligned();
																							v362 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v356, v360, v54, v361, v337);
																							v364 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v362));
																							v367 = ld_u32((0u64.wrapping_add((v359 as u64))) as *const u8, ix_on(v356, v364), 1);
																							v370 = cne_r(and_r(v367, splat(65535u32 as u32)), splat(25u32 as u32));
																							v371 = and_r(v356, v370);
																							v372 = any(&v371);
																							if v372 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v337)[last(&v371)] as u32));
																								v376 = bsl_r(v371, splat(10u32 as u32), v354);
																								v377 = orr_r(v353, v371);
																								(v380, v381) = (v377, v376);
																								break 'b78;
																							} else {
																								(v380, v381) = (v353, v354);
																								break 'b78;
																							}
																						}
																						v382 = bic_r(v356, v280);
																						v383 = bic_r(v382, v380);
																						v384 = any(&v383);
																						if v384 {
																							v387 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v388 = i553ae28951571168(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v383, a0, a1, splat(a2 as u32), v262, splat64(v387 as u64), v337, a3);
																							v390 = cne_r(v388, splat(4294967295u32 as u32));
																							v391 = and_r(v383, v390);
																							v392 = bsl_r(v391, v388, v381);
																							v393 = orr_r(v380, v391);
																							(v344, v345) = (v392, v393);
																							break 'b65;
																						} else {
																							(v344, v345) = (v381, v380);
																							break 'b65;
																						}
																					} else {
																						(v344, v345) = (v354, v353);
																						break 'b65;
																					}
																				} else {
																					(v344, v345) = (v319, v320);
																					break 'b65;
																				}
																			}
																			v346 = any(&v326);
																			if v346 {
																				'b77: {
																					v397 = ceq_r(v295, splat(27u32 as u32));
																					v398 = and_r(v326, v397);
																					v399 = bic_r(v326, v397);
																					v400 = any(&v398);
																					if v400 {
																						'b79: {
																							v403 = if859f8413f065421(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v398, a0, v260, 35u32);
																							v405 = ceq_r(v403, splat(4294967295u32 as u32));
																							v406 = and_r(v398, v405);
																							v407 = any(&v406);
																							if v407 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v406)] as u32));
																								v415 = bsl_r(v406, splat(11u32 as u32), v344);
																								v416 = orr_r(v345, v406);
																								(v419, v420) = (v416, v415);
																								break 'b79;
																							} else {
																								(v419, v420) = (v345, v344);
																								break 'b79;
																							}
																						}
																						v421 = bic_r(v398, v280);
																						v422 = bic_r(v421, v419);
																						v423 = any(&v422);
																						if v423 {
																							v425 = (((v193 as u64)) as *const i64).read_unaligned();
																							v426 = sx64(v262);
																							v427 = ((-1i64 as i32) as i64);
																							v429 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v431 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																							v433 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v403));
																							v436 = ld_u32((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v422, v433), 1);
																							ibd71978346625567(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v422, a1, 1u32, splat64(v425 as u64), splat64(v195 as u64), v426, v427, splat64(v429 as u64), cat_w(v436, R([vdupq_n_u32(0); 1])));
																							if v423 {
																								(v441, v442, v443, v444) = (v422, 0u32, v420, v419);
																								'l88: loop {
																									'b91: {
																										if ((v442 == 0u32)) {
																											v451 = 34u32;
																											break 'b91;
																										} else {
																											v451 = 36u32;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v452 = if859f8413f065421(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v441, a0, v260, v451);
																										v454 = ceq_r(v452, splat(4294967295u32 as u32));
																										v455 = and_r(v441, v454);
																										v456 = any(&v455);
																										if v456 {
																											(((a3 as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v455)] as u32));
																											v459 = bsl_r(v455, splat(12u32 as u32), v443);
																											v460 = orr_r(v444, v455);
																											(v463, v464) = (v460, v459);
																											break 'b94;
																										} else {
																											(v463, v464) = (v444, v443);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v465 = bic_r(v441, v463);
																										v466 = any(&v465);
																										if v466 {
																											v468 = (((v193 as u64)) as *const i64).read_unaligned();
																											v469 = (v442 as i64);
																											ibd71978346625567(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v465, a1, 2u32, splat64(v468 as u64), splat64(v195 as u64), v426, v427, splat64(v469 as u64), cat_w(v452, R([vdupq_n_u32(0); 1])));
																											v472 = i599e136c0e708088(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v465, a0, a1, v452, a3);
																											v474 = cne_r(v472, splat(4294967295u32 as u32));
																											v475 = and_r(v465, v474);
																											v476 = bsl_r(v475, v472, v464);
																											v477 = orr_r(v463, v475);
																											(v480, v481) = (v477, v476);
																											break 'b97;
																										} else {
																											(v480, v481) = (v463, v464);
																											break 'b97;
																										}
																									}
																									v482 = bic_r(v441, v480);
																									v483 = any(&v482);
																									if v483 {
																										v485 = v442.wrapping_add(1u32);
																										if v483 {
																											if ((v485 < 2u32)) {
																												(v441, v442, v443, v444) = (v482, v485, v481, v480);
																												continue 'l88;
																											} else {
																												(v410, v411) = (v481, v480);
																												break 'b77;
																											}
																										} else {
																											(v410, v411) = (v481, v480);
																											break 'b77;
																										}
																									} else {
																										(v410, v411) = (v481, v480);
																										break 'b77;
																									}
																								}
																							} else {
																								(v410, v411) = (v420, v419);
																								break 'b77;
																							}
																						} else {
																							(v410, v411) = (v420, v419);
																							break 'b77;
																						}
																					} else {
																						(v410, v411) = (v344, v345);
																						break 'b77;
																					}
																				}
																				v412 = any(&v399);
																				if v412 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v399)] as u32));
																					v494 = bsl_r(v399, splat(13u32 as u32), v410);
																					v495 = orr_r(v411, v399);
																					(v330, v331) = (v495, v494);
																					break 'b62;
																				} else {
																					(v330, v331) = (v411, v410);
																					break 'b62;
																				}
																			} else {
																				(v330, v331) = (v345, v344);
																				break 'b62;
																			}
																		} else {
																			(v330, v331) = (v320, v319);
																			break 'b62;
																		}
																	}
																	v332 = bic_r(v282, v280);
																	v333 = bic_r(v332, v330);
																	v335 = bsl_r(v333, add_r(v262, splat((1i64 as i32) as u32)), v262);
																	(v303, v304, v305) = (v330, v335, v331);
																	break 'b54;
																} else {
																	(v303, v304, v305) = (v261, v262, v263);
																	break 'b54;
																}
															}
															v306 = bic_r(v273, v303);
															v307 = any(&v306);
															if v307 {
																v498 = (((v52 as u64)) as *const u64).read_unaligned();
																v499 = (((v52 as u64)) as *const u64).read_unaligned();
																v500 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v306, v498, v54, v499, v260);
																v501 = (((v52 as u64)) as *const u64).read_unaligned();
																v502 = (((v52 as u64)) as *const u64).read_unaligned();
																v503 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v306, v501, v54, v502, v218);
																v505 = clt_r(v500, v503);
																v506 = bic_r(v306, v505);
																v507 = bsl_r(v506, splat(4294967295u32 as u32), v500);
																(v259, v260, v261, v262, v263) = (v306, v507, v303, v304, v305);
																continue 'l44;
															} else {
																(v266, v267) = (v303, v305);
																break 'b49;
															}
														} else {
															(v266, v267) = (v261, v263);
															break 'b49;
														}
													} else {
														(v266, v267) = (v261, v263);
														break 'b49;
													}
												}
												v268 = bic_r(v251, v266);
												v269 = bsl_r(v268, splat(4294967295u32 as u32), v267);
												v78 = v269;
												break 'b7;
											}
										} else {
											v78 = v250;
											break 'b7;
										}
									} else {
										v78 = v222;
										break 'b7;
									}
								} else {
									v78 = v214;
									break 'b7;
								}
							} else {
								v78 = v187;
								break 'b7;
							}
						} else {
							v78 = v178;
							break 'b7;
						}
					} else {
						v78 = v161;
						break 'b7;
					}
				} else {
					v78 = v144;
					break 'b7;
				}
			}
		} else {
			v78 = splat(v70 as u32);
			break 'b7;
		}
	}
	return v78;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id87aea9e24e5afc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i61c705aa082615ae(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i305e3b93b1c4e0e9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i437bb24f87c784bc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i912732583d222215(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id89d31266a2c5596(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibb39d3ac544f20db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib97ba95dbaf8eb94(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id89d7126b4c3199b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v109: R<2>;
	let mut v112: u32;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				v31 = i6681cb856185277a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					'b9: {
						v41 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, a3, a4);
						v42 = fla((cx.fp as u64).wrapping_add(15616), 80);
						v43 = (l64(a0)[first(&v34) & 15] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v41);
							v56 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						} else {
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v43, v41);
							v60 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						}
					}
					v63 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v42, a4, v31);
					(v50, v51) = (v34, v63);
					break 'b8;
				} else {
					(v50, v51) = (v8, splat64(v10 as u64));
					break 'b8;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				'b15: {
					if v53 {
						v67 = 0u32;
						'l14: loop {
							'b20: {
								v68 = fla((cx.fp as u64).wrapping_add(7168), 32);
								v70 = ((v67 as u64)).wrapping_mul(8u64);
								v71 = add64(v68, splat64(v70 as u64));
								v72 = 11u32.wrapping_add(v67);
								v73 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a3, a4);
								v74 = fla((cx.fp as u64).wrapping_add(15616), 80);
								v75 = (l64(a0)[first(&v52) & 15] as u64);
								v77 = eq64(a0, splat64(v75 as u64));
								v78 = bic_r(v52, v77);
								v79 = any(&v78);
								if v79 {
									i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v73);
									v102 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								} else {
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v75, v73);
									v106 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								}
							}
							v109 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v74, a4, splat(v72 as u32));
							{ let i = words1(iota(0)); stj_u64(v52, v109, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v70 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v53 {
								v112 = v67.wrapping_add(1u32);
								if v53 {
									if ((v112 < 4u32)) {
										v67 = v112;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				v87 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v52);
				v88 = fla((cx.fp as u64).wrapping_add(7168), 32);
				v89 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v90 = i5d8bd2bd59f69d39(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a0, v87, v88, v89);
				v92 = ceq_r(v90, R([vdupq_n_u32(0); 1]));
				v93 = and_r(v52, v92);
				v94 = bsl_w(v93, splat64((0i64 as i64) as u64), v51);
				v95 = orr_r(v50, v93);
				v96 = bic_r(v52, v95);
				v97 = any(&v96);
				if v97 {
					v120 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v121 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v96, a0, v120);
					v122 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v127 = lda_u32(add64(v121, cat_w(add_r(v123, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
					v129 = bsl_w(v96, cat_w(v127, R([vdupq_n_u32(0); 1])), v94);
					v39 = v129;
					break 'b5;
				} else {
					v39 = v94;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = if6bc443ad988ee46(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9129144a87983ee(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v63 = ie4f3f3a5372ad597(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ie4f3f3a5372ad597(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id95f822006b66a4e(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id99220fbc38f9398(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v48: R<1>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<1>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: u32;
	let mut v212: R<2>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v221: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v244: u64;
	let mut v245: u64;
	let mut v246: i64;
	let mut v250: R<1>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v198: u32;
	let mut v257: R<2>;
	let mut v259: u64;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: R<1>;
	let mut v277: u32;
	let mut v269: u32;
	let mut v278: bool;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v376: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v302: u32;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v358: u32;
	let mut v368: R<2>;
	let mut v370: u64;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v377: R<1>;
	let mut v378: u64;
	let mut v430: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v395: u32;
	let mut v389: u32;
	let mut v390: u64;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v393: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v323: u32;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v332: u64;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v401: u64;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v409: u32;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v414: u32;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v340: R<2>;
	let mut v342: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v420: u32;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v350: u32;
	let mut v444: u32;
	let mut v448: R<1>;
	let mut v450: R<2>;
	let mut v453: u64;
	let mut v454: u32;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v467: R<1>;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v480: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v472: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words1(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 15] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = icf7e59d117a7c558(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((cx.fp as u64).wrapping_add(29184), 4);
							{ let i = words1(iota(0)); stj_u32(v204, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29184)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v214 = (cx.fp as u64).wrapping_add(22528);
							v215 = (cx.fp as u64).wrapping_add(28928);
							v216 = ie14c34d1554b5062(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v204, v66, v80, v83, v159, v214, v215);
							v217 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::write_bytes((v217 as u64) as *mut u8, 0, 136);
							core::ptr::write_bytes((v217 as u64) as *mut u8, 0, 32);
							(((v217 as u64)) as *mut u32).write_unaligned(0u32);
							v221 = (cx.fp as u64).wrapping_add(29728);
							core::ptr::write_bytes((v221 as u64) as *mut u8, 0, 32);
							(((v221 as u64)) as *mut u32).write_unaligned(0u32);
							v224 = (cx.fp as u64).wrapping_add(29760);
							core::ptr::write_bytes((v224 as u64) as *mut u8, 0, 64);
							(((v224 as u64)) as *mut u64).write_unaligned(0u64);
							v227 = (cx.fp as u64).wrapping_add(29824);
							(((v227 as u64)) as *mut u8).write_unaligned((false as u8));
							v229 = (cx.fp as u64).wrapping_add(29828);
							(((v229 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v212)[first(&v204) & 15] as u64);
							v233 = id86e13662ca9a18a(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v204, v214, v217, v216, v232);
							v234 = (words1(v233)[first(&v204) & 15] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v234);
							v236 = v137.wrapping_add(320u64);
							v237 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(29184)) as *const u32).add(16 * r))));
							v238 = (((cx.fp as u64).wrapping_add(29184).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v236 as u64)) as *mut u64).write_unaligned(((v238 as u64)));
							v241 = v137.wrapping_add(332u64);
							v242 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v241 as u64)) as *mut u32).write_unaligned(v242);
							v244 = v137.wrapping_add(344u64);
							v245 = (cx.fp as u64).wrapping_add(22696);
							v246 = (((v245 as u64)) as *const i64).read_unaligned();
							(((v244 as u64)) as *mut i64).write_unaligned(v246);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v250 = orr_r(v203, v204);
							(v208, v209) = (v48, v250);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v255, v256) = (v208, 0u32);
							'l37: loop {
								v257 = fla((cx.fp as u64).wrapping_add(22528), 32);
								v259 = ((v256 as u64)).wrapping_mul(4u64);
								{ let i = words1(iota(0)); stj_u32(v255, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v262 = bic_r(v255, v209);
								v263 = any(&v262);
								if v263 {
									v269 = v256.wrapping_add(1u32);
									if v263 {
										if ((v269 < 8u32)) {
											(v255, v256) = (v262, v269);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v265 = bic_r(v208, v209);
					v277 = 0u32;
					'l41: loop {
						'b50: {
							v278 = any(&v265);
							if v278 {
								v284 = ((v277 < v153));
								if v284 {
									'b56: {
										v287 = add_r(splat(v277 as u32), a30);
										if v278 {
											v290 = 0u32;
											'l55: loop {
												'b67: {
													v292 = clt_r(v287, splat(v153 as u32));
													v293 = and_r(v265, v292);
													v294 = bic_r(v265, v292);
													v295 = any(&v293);
													if v295 {
														v302 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v306 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v287), splat(v290 as u32))));
														v309 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v293, v306), 1);
														v312 = v309;
														break 'b67;
													} else {
														v312 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v313 = bsl_r(v294, splat(0u32 as u32), v312);
													v314 = fla((cx.fp as u64).wrapping_add(24576), 8);
													v315 = fla((cx.fp as u64).wrapping_add(24832), 8);
													i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v265, v313, a30, a31, a27);
													v317 = fla((cx.fp as u64).wrapping_add(37888), 8);
													cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(37888), &v265, 8);
													cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(24832), &v265, 8);
													if v295 {
														v323 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v327 = add_r(splat(v323 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v287), splat(v290 as u32))));
														v329 = add64(splat64(v137 as u64), cat_w(v327, R([vdupq_n_u32(0); 1])));
														v330 = fla((cx.fp as u64).wrapping_add(22528), 32);
														v332 = ((v290 as u64)).wrapping_mul(4u64);
														v334 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v332 as u64))) as *const u8, iota(0), 32);
														v335 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 8);
														{ let i = words1(v327); stj_u32(v293, add_r(v334, v335), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v340 = fla((cx.fp as u64).wrapping_add(22528), 32);
												v342 = ((v290 as u64)).wrapping_mul(4u64);
												v343 = add64(v340, splat64(v342 as u64));
												v344 = fla((cx.fp as u64).wrapping_add(24580), 8);
												v345 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 8);
												v346 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v342 as u64))) as *const u8, iota(0), 32);
												{ let i = words1(iota(0)); stj_u32(v265, add_r(v346, v345), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v342 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v278 {
													v350 = v290.wrapping_add(1u32);
													if v278 {
														if ((v350 < 8u32)) {
															v290 = v350;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v278 {
										v358 = v277.wrapping_add(a31);
										v277 = v358;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v280 = and_r(v265, v94);
							v281 = any(&v280);
							if v281 {
								'b65: {
									if v281 {
										(v365, v366, v367) = (v280, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v368 = fla((cx.fp as u64).wrapping_add(22528), 32);
												v370 = ((v366 as u64)).wrapping_mul(4u64);
												v371 = add64(v368, splat64(v370 as u64));
												v372 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64))) as *const u8, iota(0), 32);
												v373 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64)).wrapping_add(first(&v365) as u64 * 32)) as *const u32).read_unaligned();
												if ((v373 == 0u32)) {
													v395 = 0u32;
													break 'b74;
												} else {
													v389 = (((base_on(&v365, (v80.wrapping_add((((4u32.wrapping_add(v366) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v390 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v365, v66, v389);
													v391 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64))) as *const u8, iota(0), 32);
													v392 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64)).wrapping_add(first(&v365) as u64 * 32)) as *const u32).read_unaligned();
													v393 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v365, v390, v392);
													v395 = v393;
													break 'b74;
												}
											}
											if any(&v365) { (((a28.wrapping_add(v370) as u64)) as *mut u32).write_unaligned(v395); }
											v401 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v366)) as u64)));
											v403 = splat(if ((v395 == 4294967295u32)) { u32::MAX } else { 0 });
											v404 = bic_r(v365, v403);
											v405 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64))) as *const u8, iota(0), 32);
											v406 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64)).wrapping_add(first(&v404) as u64 * 32)) as *const u32).read_unaligned();
											v409 = (words1(bsl_r(v404, splat(v395.wrapping_add(v406) as u32), splat(4294967295u32 as u32)))[first(&v365) & 15] as u32);
											if any(&v365) { (((v401 as u64)) as *mut u32).write_unaligned(v409); }
											v411 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64))) as *const u8, iota(0), 32);
											v412 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v370 as u64)).wrapping_add(first(&v404) as u64 * 32)) as *const u32).read_unaligned();
											v414 = (words1(bsl_r(v404, splat(v412 as u32), splat(0u32 as u32)))[first(&v365) & 15] as u32);
											v416 = bsl_r(v365, add_r(v367, splat(v414 as u32)), v367);
											v417 = bic_r(v365, v209);
											v418 = any(&v417);
											if v418 {
												v420 = v366.wrapping_add(1u32);
												if v418 {
													if ((v420 < 8u32)) {
														(v365, v366, v367) = (v417, v420, v416);
														continue 'l64;
													} else {
														v376 = v416;
														break 'b65;
													}
												} else {
													v376 = v416;
													break 'b65;
												}
											} else {
												v376 = v416;
												break 'b65;
											}
										}
									} else {
										v376 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v377 = bic_r(v280, v209);
								v378 = v137.wrapping_add(336u64);
								if any(&v377) { (((v378 as u64)) as *mut u64).write_unaligned((l64(cat_w(v376, R([vdupq_n_u32(0); 1])))[last(&v377)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v428, v429) = (v265, a30);
						'l66: loop {
							v430 = any(&v428);
							if v430 {
								v433 = clt_r(v429, splat(v153 as u32));
								v434 = and_r(v428, v433);
								v435 = any(&v434);
								if v435 {
									'b87: {
										if v435 {
											(v440, v441) = (v434, 0u32);
											'l86: loop {
												'b98: {
													v444 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v448 = add_r(splat(v444 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v429), splat(v441 as u32))));
													v450 = add64(splat64(v137 as u64), cat_w(v448, R([vdupq_n_u32(0); 1])));
													v453 = a28.wrapping_add((((v441 as u64)).wrapping_mul(4u64)));
													v454 = (((base_on(&v440, (v453 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v454 == 4294967295u32)) {
														v467 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v463 = (((base_on(&v440, (v453 as u64)) as u64)) as *const u32).read_unaligned();
														v464 = ld_u32(base_on(&v440, 0u64.wrapping_add((v137 as u64))), ix_on(v440, v448), 1);
														v465 = add_r(splat(v463 as u32), v464);
														v467 = v465;
														break 'b98;
													}
												}
												{ let i = words1(v448); stj_u32(v440, v467, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v469 = bic_r(v440, v209);
												v470 = any(&v469);
												if v470 {
													v472 = v441.wrapping_add(1u32);
													if v470 {
														if ((v472 < 8u32)) {
															(v440, v441) = (v469, v472);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v457 = bic_r(v434, v209);
									v458 = any(&v457);
									if v458 {
										v480 = add_r(v429, splat(a31 as u32));
										(v428, v429) = (v457, v480);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9f114768ea574d7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida0d9d663afe4310(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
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

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida231b8a9d13ac85(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: u32;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = ia5102109521d3532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = ia5102109521d3532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = ia5102109521d3532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2431cd9d8b2357(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida5498f74ceb3f2b(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, v8);
			'l3: loop {
				'b7: {
					v14 = v11.wrapping_add(v12).checked_div(2u32).unwrap_or(0);
					v15 = if90c527ef9325c00(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v12);
						break 'b7;
					} else {
						(v25, v26) = (v11, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v11, v12) = (v25, v26);
						continue 'l3;
					} else {
						v18 = v25;
						break 'b4;
					}
				} else {
					v18 = v25;
					break 'b4;
				}
			}
		} else {
			v18 = 0u32;
			break 'b4;
		}
	}
	return v18;
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida550b32cd9009f7(cx: Cx) {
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
	ie02c1068cfeafb87(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida5ec7e2ea8678b8(cx: Cx) {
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
	i2cf81e49b73c710f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

