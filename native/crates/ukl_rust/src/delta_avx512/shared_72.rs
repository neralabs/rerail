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
pub(super) unsafe fn ie5464951a269315f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v16: R<1>;
	let mut v50: R<1>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: bool;
	let mut v127: R<1>;
	let mut v124: u32;
	let mut v125: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: u32;
	let mut v140: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v141: R<1>;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v168: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v221: bool;
	let mut v177: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v223: R<1>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v257: u32;
	let mut v262: u32;
	let mut v265: u32;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v270: u32;
	let mut v215: R<1>;
	let mut v271: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v273: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v293: R<1>;
	let mut v296: R<2>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: u32;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v322: u32;
	let mut v315: u32;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: u32;
	let mut v376: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v418: R<1>;
	let mut v421: R<2>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v616: u64;
	let mut v617: u64;
	let mut v439: R<1>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v484: u64;
	let mut v485: u64;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v495: u32;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v547: bool;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v503: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v613: u32;
	let mut v568: R<2>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v558: bool;
	let mut v578: R<1>;
	let mut v581: u32;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v601: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(8704);
	v76 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v101 = a29.wrapping_sub(v85);
			v103 = ceq_r(a30, splat(0u32 as u32));
			v104 = and_r(v16, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v107 = a27.wrapping_add(0u64);
					v112 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v113 = (v101 >= v112);
					if v113 {
						v127 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v124 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v125 = (v124 != 0u32);
							if v125 {
								v140 = splat(if v125 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v136 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v138 = bsl_r(v104, splat(if ((v136 != 0u32)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
								v140 = v138;
								break 'b13;
							}
						}
						v141 = bsl_r(v104, v140, splat(if v113 { u32::MAX } else { 0 }));
						v127 = v141;
						break 'b8;
					}
				}
				v128 = v127;
				v129 = bic_r(v104, v128);
				v131 = (words1(bsl_r(v129, splat(0u32 as u32), splat(1u32 as u32)))[first(&v104) & 15] as u32);
				(((v107 as u64)) as *mut u32).write_unaligned(v131);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = a27.wrapping_add(0u64);
		v118 = (((v117 as u64)) as *const u32).read_unaligned();
		v119 = (v118 != 0u32);
		if v119 {
			return ;
		} else {
			v145 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v148 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v153 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v153);
					v156 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v156);
					if v105 {
						(v163, v164) = (v104, splat(0u32 as u32));
						'l18: loop {
							v165 = any(&v163);
							if v165 {
								v168 = (((v157.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v171 = clt_r(v164, splat(((v168 as u32)) as u32));
								v172 = and_r(v163, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v164));
										v180 = ld_u64((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v172, v177), 1);
										v181 = lo::<1, 2>(v180);
										v182 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v172, 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v187 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v189 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v191 = i5441e29ef1e10a95(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v172, v154, v181, 0u32, v182);
										v193 = ceq_r(v191, splat(4294967295u32 as u32));
										v194 = and_r(v172, v193);
										v195 = bic_r(v172, v194);
										v196 = any(&v195);
										if v196 {
											{ let i = words1(v191); stj_u32(v195, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v202 = add_r(v191, splat(8u32 as u32));
											v204 = add64(splat64(v154 as u64), cat_w(v202, R([vdupq_n_u32(0); 1])));
											v205 = v154.wrapping_add(376u64);
											v206 = (((v205 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v202); stj_u32(v195, splat(((v206 as u32)) as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v205 as u64)) as *mut u64).write_unaligned((l64(cat_w(v191, R([vdupq_n_u32(0); 1])))[last(&v195)] as u64));
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v173 {
										v215 = bsl_r(v172, add_r(v164, splat(1u32 as u32)), v164);
										(v163, v164) = (v172, v215);
										continue 'l18;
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
				}
				(v218, v219, v220) = (v16, 0u32, v50);
				'l22: loop {
					'b31: {
						v221 = any(&v218);
						if v221 {
							v228 = splat(if ((v219 < 9u32)) { u32::MAX } else { 0 });
							v229 = and_r(v218, v228);
							v230 = any(&v229);
							if v230 {
								v237 = (((v146.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v219)) as u64))) as u64)) as *const u32).read_unaligned();
								v239 = splat(if ((v237 == 4294967295u32)) { u32::MAX } else { 0 });
								v240 = and_r(v229, v239);
								v241 = orr_r(v220, v240);
								v242 = bic_r(v229, v241);
								v243 = any(&v242);
								if v243 {
									v247 = if any(&v242) { v219.wrapping_add(1u32) } else { v219 };
									(v218, v219, v220) = (v242, v247, v241);
									continue 'l22;
								} else {
									v223 = v241;
									break 'b31;
								}
							} else {
								v223 = v220;
								break 'b31;
							}
						} else {
							v223 = v220;
							break 'b31;
						}
					}
					v224 = bic_r(v16, v223);
					v225 = any(&v224);
					if v225 {
						v250 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v75 as u64) as *const u8, (v250 as u64) as *mut u8, 176);
						v252 = (((v92 as u64)) as *const u64).read_unaligned();
						v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v224, v250, ((v252 as u32)));
						v256 = (((v254.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v257 = (v256 as u32);
						v262 = (((v146.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v257)) as u64))) as u64)) as *const u32).read_unaligned();
						v265 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
						(v268, v269, v270) = (v224, 0u32, 0u32);
						'l39: loop {
							'b44: {
								v271 = any(&v268);
								if v271 {
									v278 = splat(if ((v269 < v257)) { u32::MAX } else { 0 });
									v279 = and_r(v268, v278);
									v280 = any(&v279);
									if v280 {
										'b49: {
											v283 = add_r(splat(v269 as u32), a30);
											v284 = clt_r(v283, splat(v257 as u32));
											v285 = v284;
											v286 = and_r(v279, v285);
											v287 = any(&v286);
											if v287 {
												v293 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v283), splat(0u32 as u32))));
												v296 = ld_u64((0u64.wrapping_add((v254 as u64))) as *const u8, ix_on(v286, v293), 1);
												v299 = i157ca8ef3902bfd9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v286, v154, (lo::<1, 2>(v296)));
												v301 = bsl_r(v286, ceq_r(v299, splat(4294967295u32 as u32)), v284);
												v304 = v301;
												break 'b49;
											} else {
												v304 = v284;
												break 'b49;
											}
										}
										v305 = v304;
										v306 = bic_r(v279, v305);
										v308 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v279, bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v310 = if any(&v279) { v270.wrapping_add(v308) } else { v270 };
										v311 = bic_r(v279, v223);
										v312 = any(&v311);
										if v312 {
											v315 = if any(&v311) { v269.wrapping_add(a31) } else { v269 };
											(v268, v269, v270) = (v311, v315, v310);
											continue 'l39;
										} else {
											v273 = v310;
											break 'b44;
										}
									} else {
										v273 = v270;
										break 'b44;
									}
								} else {
									v273 = v270;
									break 'b44;
								}
							}
							'b50: {
								v274 = and_r(v224, v103);
								v275 = any(&v274);
								if v275 {
									(((v117 as u64)) as *mut u32).write_unaligned(v273);
									break 'b50;
								} else {
									break 'b50;
								}
							}
							'b55: {
								v322 = (((v117 as u64)) as *const u32).read_unaligned();
								if v275 {
									v325 = i5326dccb8bb49240(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v274, v154, v322);
									v326 = bsl_r(v274, splat(v325 as u32), splat(0u32 as u32));
									v329 = v326;
									break 'b55;
								} else {
									v329 = splat(0u32 as u32);
									break 'b55;
								}
							}
							'b58: {
								if v275 {
									(((v117 as u64)) as *mut u32).write_unaligned((words1(v329)[last(&v274)] as u32));
									break 'b58;
								} else {
									break 'b58;
								}
							}
							'b61: {
								v335 = (((v117 as u64)) as *const u32).read_unaligned();
								v337 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, v154, v322);
								v339 = (((v154.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
								v340 = (v339 as u32);
								if ((v340 == 0u32)) {
									v349 = 0u32;
									break 'b61;
								} else {
									v347 = (((v154.wrapping_add(((v340.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
									v349 = v347;
									break 'b61;
								}
							}
							'b64: {
								v351 = splat(if ((v337 != v349)) { u32::MAX } else { 0 });
								v352 = bic_r(v224, v351);
								v355 = if any(&v352) { 0u32 } else { 32u32.wrapping_add(4u32.wrapping_mul(v337)) };
								v356 = v154.wrapping_add(352u64);
								v357 = (((v356 as u64)) as *const u64).read_unaligned();
								v358 = 384u64.wrapping_add(v357);
								v360 = v358.wrapping_add(((v355 as u64)));
								v361 = v322.wrapping_sub(v335);
								v362 = (v361 as u64);
								v366 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, v100, 13u32, splat64(v360.wrapping_add(v362.wrapping_mul(((v265 as u64)))) as u64));
								v367 = v366;
								v368 = bic_r(v224, v367);
								v370 = iddffb64587f4aa6f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, bsl_r(v368, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
								if v275 {
									(((v117 as u64)) as *mut u32).write_unaligned(v370);
									break 'b64;
								} else {
									break 'b64;
								}
							}
							v376 = (((v117 as u64)) as *const u32).read_unaligned();
							if ((v376 == 0u32)) {
								return ;
							} else {
								if v225 {
									'b71: {
										v383 = splat(if ((v355 != 0u32)) { u32::MAX } else { 0 });
										v384 = and_r(v224, v383);
										v385 = any(&v384);
										if v385 {
											id3920f4b940034bd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v384, v154, v337, a30, a31);
											break 'b71;
										} else {
											break 'b71;
										}
									}
									v391 = (((v356 as u64)) as *const u64).read_unaligned();
									v393 = 384u32.wrapping_add(((v391 as u32)));
									(v395, v396, v397, v398) = (v224, 0u32, splat(0u32 as u32), splat(0u32 as u32));
									'l72: loop {
										'b77: {
											v399 = any(&v395);
											if v399 {
												v403 = splat(if ((v396 < v257)) { u32::MAX } else { 0 });
												v404 = and_r(v395, v403);
												v405 = any(&v404);
												if v405 {
													'b82: {
														v408 = add_r(splat(v396 as u32), a30);
														v409 = clt_r(v408, splat(v257 as u32));
														v410 = v409;
														v411 = and_r(v404, v410);
														v412 = any(&v411);
														if v412 {
															v418 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v408), splat(0u32 as u32))));
															v421 = ld_u64((0u64.wrapping_add((v254 as u64))) as *const u8, ix_on(v411, v418), 1);
															v424 = bsl_r(v411, (lo::<1, 2>(v421)), splat(0u32 as u32));
															v425 = i157ca8ef3902bfd9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v411, v154, v424);
															v426 = bsl_r(v411, v425, splat(4294967295u32 as u32));
															v428 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v408));
															v431 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v411, v428), 1);
															v432 = bsl_r(v411, v431, splat(0u32 as u32));
															(v435, v436, v437) = (v426, v432, v424);
															break 'b82;
														} else {
															(v435, v436, v437) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b82;
														}
													}
													'b88: {
														v439 = and_r(v409, ceq_r(v435, splat(4294967295u32 as u32)));
														v440 = fla((cx.fp as u64).wrapping_add(26624), 8);
														v441 = v439;
														v442 = bic_r(v404, v441);
														v443 = bsl_r(v442, splat(0u32 as u32), splat(1u32 as u32));
														v444 = fla((cx.fp as u64).wrapping_add(26880), 8);
														i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v404, v443, a30, a31, a27);
														v446 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v404, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v404, 8);
														v449 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v450 = fla((cx.fp as u64).wrapping_add(27392), 8);
														i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v404, v436, a30, a31, a27);
														cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v404, 8);
														cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v404, 8);
														v455 = clt_r(v397, splat(v335 as u32));
														v456 = and_r(v404, v455);
														v457 = bic_r(v404, v455);
														v458 = sub_r(splat(v335 as u32), v397);
														v459 = fla((cx.fp as u64).wrapping_add(26628), 8);
														v460 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v462 = clt_r(v458, v460);
														v463 = bic_r(v456, v462);
														v464 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v466 = bsl_r(v457, splat(0u32 as u32), bsl_r(v463, v464, v458));
														v467 = and_r(v404, v103);
														v468 = any(&v467);
														if v468 {
															(v474, v475) = (v467, splat(0u32 as u32));
															'l87: loop {
																v476 = any(&v474);
																if v476 {
																	v479 = clt_r(v475, v466);
																	v480 = and_r(v474, v479);
																	v481 = any(&v480);
																	if v481 {
																		v484 = v154.wrapping_add(376u64);
																		v485 = (((v484 as u64)) as *const u64).read_unaligned();
																		v486 = (v485 as u32);
																		v487 = add_r(splat(1u32 as u32), v475);
																		{ let i = words1(v487); stj_u32(v480, splat(v486 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		v495 = (((v154.wrapping_add(((v486.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		(((v484 as u64)) as *mut u64).write_unaligned(((v495 as u64)));
																		v498 = bic_r(v480, v223);
																		v499 = any(&v498);
																		if v499 {
																			v503 = bsl_r(v498, add_r(v475, splat(1u32 as u32)), v475);
																			(v474, v475) = (v498, v503);
																			continue 'l87;
																		} else {
																			break 'b88;
																		}
																	} else {
																		break 'b88;
																	}
																} else {
																	break 'b88;
																}
															}
														} else {
															break 'b88;
														}
													}
													'b96: {
														if v412 {
															v506 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v507 = add_r(v397, v506);
															v509 = cne_r(v435, splat(4294967295u32 as u32));
															v510 = bic_r(v411, v509);
															v512 = clt_r(v507, splat(v335 as u32));
															v513 = and_r(v510, v512);
															v514 = bic_r(v510, v512);
															v515 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v516 = add_r(splat(1u32 as u32), v515);
															v520 = ld_u32(base_on(&v513, 0u64.wrapping_add((a28 as u64))), ix_on(v513, v516), 4);
															v525 = bsl_r(v510, bsl_r(v514, add_r(splat(v393 as u32), mul_r(sub_r(v507, splat(v335 as u32)), splat(v265 as u32))), v520), v435);
															v526 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v527 = add_r(v398, v526);
															v528 = add_r(v525, splat(4u32 as u32));
															{ let i = words1(v528); stj_u32(v411, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v545, v546) = (v411, splat(0u32 as u32));
															'l95: loop {
																'b105: {
																	v547 = any(&v545);
																	if v547 {
																		v561 = clt_r(v546, splat(4u32 as u32));
																		v562 = and_r(v545, v561);
																		v563 = any(&v562);
																		if v563 {
																			v568 = add64(add64(splat64(v154 as u64), cat_w(v525, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																			sta_u16(add64(v568, cat_w(mul_r(splat(2u32 as u32), v546), R([vdupq_n_u32(0); 1]))), v562, splat(0u16 as u32));
																			v573 = bic_r(v562, v223);
																			v574 = any(&v573);
																			if v574 {
																				v578 = bsl_r(v573, add_r(v546, splat(1u32 as u32)), v546);
																				(v545, v546) = (v573, v578);
																				continue 'l95;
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
																'b111: {
																	v549 = bic_r(v411, v223);
																	v550 = add_r(v525, splat(24u32 as u32));
																	{ let i = words1(v550); stj_u32(v549, splat(9u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v554 = add_r(v525, splat(28u32 as u32));
																	{ let i = words1(v554); stj_u32(v549, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v558 = any(&v549);
																	if v558 {
																		v581 = 0u32;
																		'l110: loop {
																			v582 = add_r(v525, splat(32u32 as u32));
																			v583 = 4u32.wrapping_mul(v581);
																			v584 = add_r(v582, splat(v583 as u32));
																			v586 = add64(splat64(v154 as u64), cat_w(v584, R([vdupq_n_u32(0); 1])));
																			v588 = i5925f3d69e210771(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v549, v146, v257, v262, add_r(v527, v436), v581);
																			v589 = i5925f3d69e210771(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v549, v146, v257, v262, v527, v581);
																			{ let i = words1(v584); stj_u32(v549, sub_r(v588, v589), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			if v558 {
																				v601 = v581.wrapping_add(1u32);
																				if v558 {
																					if ((v601 < 9u32)) {
																						v581 = v601;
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
																{ let i = words1(v525); stj_u32(v549, v437, |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v596 = and_r(v549, v441);
																v597 = any(&v596);
																if v597 {
																	id6f157f8aae05165(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v596, v154, v525);
																	break 'b96;
																} else {
																	break 'b96;
																}
															}
														} else {
															break 'b96;
														}
													}
													v534 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v536 = bsl_r(v404, add_r(v397, v534), v397);
													v537 = fla((cx.fp as u64).wrapping_add(27140), 8);
													v538 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
													v540 = bsl_r(v404, add_r(v398, v538), v398);
													v542 = bic_r(v404, v223);
													v543 = any(&v542);
													if v543 {
														v613 = if any(&v542) { v396.wrapping_add(a31) } else { v396 };
														(v395, v396, v397, v398) = (v542, v613, v536, v540);
														continue 'l72;
													} else {
														break 'b77;
													}
												} else {
													break 'b77;
												}
											} else {
												break 'b77;
											}
										}
										if v275 {
											v616 = v154.wrapping_add(368u64);
											v617 = (((v616 as u64)) as *const u64).read_unaligned();
											(((v616 as u64)) as *mut u64).write_unaligned(v617.wrapping_add(((v322 as u64))));
											if ((v322 > v335)) {
												(((v356 as u64)) as *mut u64).write_unaligned(((v393.wrapping_add(v361.wrapping_mul(v265)).wrapping_sub(384u32) as u64)));
												return ;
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
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `enc_cost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie556e1cbada3e71a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie558fc8ab1a0ec42(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = id3fa0617f6062d66(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icefd704256446d0e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5623dfd3ec75608(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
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
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v156: u64;
	let mut v158: u64;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v175: R<1>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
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
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(58880), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(41984), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38912), 64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v134 = lda_u32(add64(v132, splat64(8u64 as u64)), v99);
				v137 = ceq_r(cne_r(v134, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v138 = and_r(v99, v137);
				v139 = any(&v138);
				if v139 {
					i56b3799b5e88c8a9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v138, v111, v129);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				ie1aab73dbca39947(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v111, v117, v129, 0u64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(8u64 as u64)), v99);
				v152 = ceq_r(cne_r(v149, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v153 = and_r(v99, v152);
				v154 = any(&v153);
				if v154 {
					v156 = v77.wrapping_add(372u64);
					v158 = (((v129.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v156 as u64)) as *mut u32).write_unaligned(((v158 as u32)));
					break 'b16;
				} else {
					break 'b16;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v99, 64);
			v164 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
			v166 = lda_u32(add64(v164, splat64(8u64 as u64)), v99);
			v168 = cne_r(v166, splat(0u32 as u32));
			v169 = and_r(v99, v168);
			v170 = any(&v169);
			if v170 {
				v172 = v77.wrapping_add(360u64);
				v173 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(8u64 as u64)), v169);
				(((v172 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v175))[last(&v169)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie563a2ccff61e560(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a2)[first(&v0) & 15] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v34 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v38 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v34)), a4), 1u32);
			v39 = lo::<1, 2>(v38);
			v41 = cne_r(v39, splat(255u32 as u32));
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i7d132eff407e66f6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, a0, a1, a2, a6, a7);
				v50 = bsl_r(v42, v49, v39);
				v47 = v50;
				break 'b5;
			} else {
				v47 = v39;
				break 'b5;
			}
		} else {
			v45 = iab052b3f3eb76406(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, v23, a3, a4, a5, a6, a7);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie564ac4fb69f97a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i8b611fdb6faaf0b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie58d1e1a9c96a681(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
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
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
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
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5ab5214f6242582(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 16], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 16], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5bcb94567375ef2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64565074f0b3fe7(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v83: bool;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v85: R<1>;
	let mut v67: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v242: R<1>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				if ((0u32 < a1)) {
					v32 = 0u32;
					'l6: loop {
						'b11: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 15] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i2decc09ad52d8ebe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b11;
							} else {
								i5cca6d7b1ca35a2c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				(v80, v81, v82) = (v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l10: loop {
					'b18: {
						v83 = any(&v80);
						if v83 {
							v96 = clt_r(v81, splat(a1 as u32));
							v97 = and_r(v80, v96);
							v98 = any(&v97);
							if v98 {
								'b29: {
									v101 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v102 = cat_w(v81, R([vdupq_n_u32(0); 1]));
									v103 = mul64(v102, splat64(4u64 as u64));
									v104 = add64(v101, v103);
									v105 = lda_u32(v104, v97);
									v106 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v108 = lda_u32(add64(v106, v103), v97);
									v109 = clt_r(v105, v108);
									v110 = v109;
									v111 = and_r(v97, v110);
									v112 = any(&v111);
									if v112 {
										'b33: {
											v115 = ceq_r(v82, splat(4294967295u32 as u32));
											v116 = v115;
											v117 = bic_r(v111, v116);
											v118 = any(&v117);
											if v118 {
												v129 = add64(a0, mul64(v102, splat64(80u64 as u64)));
												v130 = lda_u32(v104, v117);
												v131 = cat_w(v82, R([vdupq_n_u32(0); 1]));
												v133 = add64(a0, mul64(v131, splat64(80u64 as u64)));
												v136 = lda_u32(add64(v101, mul64(v131, splat64(4u64 as u64))), v117);
												v137 = iaba1a51d328c658d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v117, v129, v130, v133, v136);
												v138 = bsl_r(v117, v137, v115);
												v141 = v138;
												break 'b33;
											} else {
												v141 = v115;
												break 'b33;
											}
										}
										v142 = bsl_r(v111, v141, v109);
										v121 = v142;
										break 'b29;
									} else {
										v121 = v109;
										break 'b29;
									}
								}
								v122 = v121;
								v123 = and_r(v97, v122);
								v124 = bsl_r(v123, v81, v82);
								v125 = bic_r(v97, v76);
								v126 = any(&v125);
								if v126 {
									v145 = bsl_r(v125, add_r(v81, splat(1u32 as u32)), v81);
									(v80, v81, v82) = (v125, v145, v124);
									continue 'l10;
								} else {
									v85 = v124;
									break 'b18;
								}
							} else {
								v85 = v82;
								break 'b18;
							}
						} else {
							v85 = v82;
							break 'b18;
						}
					}
					'b32: {
						v86 = bic_r(v75, v76);
						v88 = ceq_r(v85, splat(4294967295u32 as u32));
						v89 = and_r(v86, v88);
						v90 = bsl_r(v89, v77, v78);
						v91 = orr_r(v76, v89);
						v92 = bic_r(v86, v91);
						v93 = any(&v92);
						if v93 {
							'b38: {
								v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
								v149 = cat_w(v85, R([vdupq_n_u32(0); 1]));
								v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
								v152 = lda_u32(v151, v92);
								sta_u32(v151, v92, add_r(v152, splat(1u32 as u32)));
								v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
								v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v92), R([vdupq_n_u32(0); 1]));
								v159 = v158;
								v160 = and_r(v92, v159);
								v161 = any(&v160);
								if v161 {
									'b41: {
										v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
										cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
										v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
										v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v173 = ceq_r(v171, splat(4294967295u32 as u32));
										v174 = bic_r(v160, v173);
										v175 = any(&v174);
										if v175 {
											v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
											v186 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
											v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
											v190 = v187;
											break 'b41;
										} else {
											v190 = splat64((0i64 as i64) as u64);
											break 'b41;
										}
									}
									v192 = bsl_r(v160, ne64(v190, a2), v158);
									v178 = v192;
									break 'b38;
								} else {
									v178 = v158;
									break 'b38;
								}
							}
							v179 = v178;
							v180 = and_r(v92, v179);
							v181 = bic_r(v92, v180);
							v182 = bic_r(v181, v91);
							v183 = any(&v182);
							if v183 {
								v194 = i22bdc127ebf27b31(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v85, a2, v152);
								v195 = v194;
								v196 = and_r(v182, v195);
								v197 = orr_r(v180, v196);
								v198 = bic_r(v182, v197);
								v199 = bic_r(v198, v91);
								v200 = any(&v199);
								if v200 {
									'b49: {
										if ((a3 != 0u64)) {
											(v211, v212) = (v199, splat(0u32 as u32));
											'l48: loop {
												'b54: {
													v213 = any(&v211);
													if v213 {
														v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
														v229 = clt_r(v212, v227);
														v230 = and_r(v211, v229);
														v231 = any(&v230);
														if v231 {
															v234 = add_r(a4, v77);
															v235 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, v212);
															i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
															v237 = bic_r(v230, v91);
															v238 = any(&v237);
															if v238 {
																v242 = bsl_r(v237, add_r(v212, splat(1u32 as u32)), v212);
																(v211, v212) = (v237, v242);
																continue 'l48;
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
												v215 = add_r(a4, v77);
												v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
												v218 = mul_r(splat(4u32 as u32), v215);
												{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												i7164eb0c55e8eae1(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
									v164 = v209;
									break 'b32;
								} else {
									v164 = v77;
									break 'b32;
								}
							} else {
								v164 = v77;
								break 'b32;
							}
						} else {
							v164 = v77;
							break 'b32;
						}
					}
					v165 = bic_r(v75, v91);
					v166 = any(&v165);
					if v166 {
						(v75, v76, v77, v78) = (v165, v91, v164, v90);
						continue 'l7;
					} else {
						v30 = v90;
						break 'b5;
					}
				}
			}
		} else {
			v28 = i6d714f006634071d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64704991a1a47bf(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6645973bdc662a9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v87: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v163: R<1>;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = ia91f00a3394b1362(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i60209e486a40856e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, splat(0u32 as u32), splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(v44, v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v44.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, clt_r(v44, splat(2u32 as u32)));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, v44, sub_r(splat(1u32 as u32), v44)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v87 = bsl_r(v83, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45) = (v83, v87, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v90 = and_r(v48, v40);
						v92 = ceq_r(v90, v40);
						v93 = and_r(v54, v92);
						v94 = bsl_r(v93, splat(0u32 as u32), splat(4294967295u32 as u32));
						v95 = orr_r(v53, v93);
						v96 = bic_r(v54, v95);
						v97 = any(&v96);
						if v97 {
							v101 = and_r(v40, mvn_r(v48));
							v104 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v109 = orr_r(v104, cne_r(and_r(v101, sub_r(v101, splat(1u32 as u32))), splat(0u32 as u32)));
							v110 = and_r(v96, v109);
							v111 = bsl_r(v110, splat(4294967295u32 as u32), v94);
							v112 = orr_r(v95, v110);
							v113 = bic_r(v96, v112);
							v114 = any(&v113);
							if v114 {
								(v119, v120, v121, v122) = (v113, splat(1u32 as u32), v111, v112);
								'l23: loop {
									'b28: {
										v123 = any(&v119);
										if v123 {
											v131 = clt_r(v120, splat(3u32 as u32));
											v132 = and_r(v119, v131);
											v133 = any(&v132);
											if v133 {
												v136 = lda_u32(a5, v132);
												v137 = add_r(splat(1u32 as u32), v120);
												v139 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v136));
												v144 = lda_u32(add64(a0, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v137)), R([vdupq_n_u32(0); 1]))), v132);
												v145 = cne_r(v144, splat(0u32 as u32));
												v148 = and_r(v145, ceq_r(and_r(v144, splat(15u32 as u32)), v90));
												v154 = and_r(v148, ceq_r(v101, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
												v155 = and_r(v132, v154);
												v156 = bsl_r(v155, v120, v121);
												v157 = orr_r(v122, v155);
												v158 = bic_r(v132, v157);
												v159 = any(&v158);
												if v159 {
													v163 = bsl_r(v158, add_r(v120, splat(1u32 as u32)), v120);
													(v119, v120, v121, v122) = (v158, v163, v156, v157);
													continue 'l23;
												} else {
													(v125, v126) = (v157, v156);
													break 'b28;
												}
											} else {
												(v125, v126) = (v122, v121);
												break 'b28;
											}
										} else {
											(v125, v126) = (v122, v121);
											break 'b28;
										}
									}
									v127 = bic_r(v113, v125);
									v128 = bsl_r(v127, splat(4294967295u32 as u32), v126);
									v35 = v128;
									break 'b5;
								}
							} else {
								v35 = v111;
								break 'b5;
							}
						} else {
							v35 = v94;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie67e24860a887d5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ic690fbec347eaed6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7235af14790a980(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = cne_r(v78, splat(0u32 as u32));
			v111 = and_r(v97, v110);
			v112 = orr_r(v96, v111);
			v113 = bic_r(v97, v112);
			v114 = any(&v113);
			if v114 {
				v118 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v50, v118);
				v120 = v119.wrapping_add(328u64);
				v121 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v120 as u64)) as *mut u64).write_unaligned(v121);
				(((v119.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie75be8337ef76110(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
		v7 = (l64(a0)[first(&v0) & 15] as u64);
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
								v33 = fla((cx.fp as u64).wrapping_add(6400), 80);
								v34 = fla((cx.fp as u64).wrapping_add(8960), 80);
								v35 = (l64(a0)[first(&v29) & 15] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v19);
									v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v29, 80);
									break 'b12;
								} else {
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v19);
									v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v29, 80);
									break 'b12;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v29, 80);
							v51 = fla((cx.fp as u64).wrapping_add(6444), 80);
							v52 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
							v54 = cge_r(a2, v52);
							v55 = and_r(v29, v54);
							v56 = fla((cx.fp as u64).wrapping_add(6448), 80);
							v57 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
							v59 = clt_r(a2, v57);
							v60 = bic_r(v55, v59);
							v62 = bsl_r(v55, bsl_r(v60, splat(4294967295u32 as u32), v19), v20);
							v63 = orr_r(v21, v55);
							v64 = bic_r(v29, v63);
							v65 = fla((cx.fp as u64).wrapping_add(6452), 80);
							v66 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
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
			v14 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7ae27ee368f393c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: i32, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, splat(a4 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7dde4c9abc96548(cx: Cx) {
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
	i1aa5daeeb32176ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8179c99f549c84d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: bool;
	let mut v61: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v18 = i10f5057578de72d6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = idfa19df9f3b7007f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, a3, a4);
			v22 = fla((cx.fp as u64).wrapping_add(15616), 80);
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, v21);
			v24 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v1, 80);
			v26 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, v22, splat(a4 as u32), splat(v18 as u32));
			v29 = v26;
			break 'b3;
		} else {
			v31 = 0u32;
			'l4: loop {
				'b9: {
					v32 = fla((cx.fp as u64).wrapping_add(7168), 32);
					v34 = ((v31 as u64)).wrapping_mul(8u64);
					v35 = add64(v32, splat64(v34 as u64));
					v36 = 11u32.wrapping_add(v31);
					v37 = idfa19df9f3b7007f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, a3, a4);
					v38 = fla((cx.fp as u64).wrapping_add(15616), 80);
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, v37);
					v40 = fla((cx.fp as u64).wrapping_add(27648), 80);
					cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v1, 80);
					v42 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, v38, splat(a4 as u32), splat(v36 as u32));
					{ let i = words1(iota(0)); stj_u64(v1, v42, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v44 = any(&v1);
					if v44 {
						v61 = v31.wrapping_add(1u32);
						if v44 {
							if ((v61 < 4u32)) {
								v31 = v61;
								continue 'l4;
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
				v52 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v54 = i2da189d061281a6b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, splat64(a0 as u64), splat(v52 as u32), v32, v53);
				v56 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v57 = and_r(v1, v56);
				v58 = bic_r(v1, v57);
				v59 = any(&v58);
				if v59 {
					v69 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v70 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v58, a0, v69);
					v71 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v72 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v76 = lda_u32(add64(v70, cat_w(add_r(v72, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v58);
					v78 = bsl_w(v58, cat_w(v76, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v29 = v78;
					break 'b3;
				} else {
					v29 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie83b575fa755051b(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i1cb9e34412f77df3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8ec5aa74f9064a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v242: R<2>;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v289: R<2>;
	let mut v290: i32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v314: u64;
	let mut v315: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v318: u64;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v331: R<1>;
	let mut v279: R<1>;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	v8 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v8, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v8, v110);
		v112 = bic_r(v8, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v112, v65, v128);
			v131 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = i3c873dd48e3fcda7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v112, v126, v129, v93, v131, v133);
			v135 = mul_r(splat(8u32 as u32), v93);
			v138 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(3u32 as u32))));
			v141 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v138), 1);
			v142 = ceq_r(v134, splat(4294967295u32 as u32));
			v145 = orr_r(v142, ceq_r(v141, splat(268435455u32 as u32)));
			v146 = and_r(v112, v145);
			v147 = orr_r(v111, v146);
			v148 = bic_r(v112, v147);
			v149 = any(&v148);
			if v149 {
				v154 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(5u32 as u32))));
				v156 = add64(splat64(v129 as u64), cat_w(v154, R([vdupq_n_u32(0); 1])));
				v157 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v154), 1);
				v160 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(0u32 as u32))));
				v163 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v160), 1);
				v164 = mul_r(splat(8u32 as u32), v163);
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(2u32 as u32))));
				v170 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v167), 1);
				v173 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(1u32 as u32))));
				v176 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v173), 1);
				v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(1u32 as u32))));
				v182 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v179), 1);
				v183 = cne_r(v157, splat(6u32 as u32));
				v184 = ceq_r(v157, splat(6u32 as u32));
				v185 = ceq_r(v157, splat(7u32 as u32));
				v186 = orr_r(v184, v185);
				v187 = v185;
				v188 = and_r(v148, v187);
				v189 = bic_r(v148, v187);
				v192 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(6u32 as u32))));
				v195 = ld_u32(base_on(&v188, 0u64.wrapping_add((v129 as u64))), ix_on(v188, v192), 1);
				v196 = bsl_r(v189, v141, v195);
				v198 = ceq_r(v196, splat(268435455u32 as u32));
				v199 = and_r(v148, v198);
				v200 = orr_r(v147, v199);
				v201 = bic_r(v148, v200);
				v202 = any(&v201);
				if v202 {
					v205 = add_r(splat(2u32 as u32), v134);
					v209 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v201, v205), 4);
					v210 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v65, v209);
					(v213, v214) = (v201, splat(0u32 as u32));
					'l15: loop {
						'b20: {
							v215 = any(&v213);
							if v215 {
								v222 = clt_r(v214, v182);
								v223 = and_r(v213, v222);
								v224 = any(&v223);
								if v224 {
									'b25: {
										v227 = fla((cx.fp as u64).wrapping_add(32256), 176);
										cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v65 as u64); 16], &v223, 176);
										v229 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v223, v227, v170, v176);
										v230 = fla((cx.fp as u64).wrapping_add(38656), 80);
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v223, v227, v229);
										v232 = fla((cx.fp as u64).wrapping_add(50688), 80);
										cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v223, 80);
										v234 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v223, v230, v176, v214);
										v235 = add_r(v214, splat(1u32 as u32));
										v237 = clt_r(v235, v182);
										v238 = and_r(v223, v237);
										v239 = any(&v238);
										if v239 {
											v242 = fla((cx.fp as u64).wrapping_add(23808), 128);
											sta_u64(add64(v242, mul64(cat_w(v214, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v238, v234);
											break 'b25;
										} else {
											break 'b25;
										}
									}
									'b31: {
										v249 = v183;
										v250 = and_r(v223, v249);
										v251 = any(&v250);
										if v251 {
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v250, v210, v141, v214, v234);
											break 'b31;
										} else {
											break 'b31;
										}
									}
									'b37: {
										v256 = v186;
										v257 = and_r(v223, v256);
										v258 = any(&v257);
										if v258 {
											v261 = ceq_r(v235, v182);
											v262 = and_r(v257, v261);
											v263 = bic_r(v257, v261);
											v266 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(2u32 as u32))));
											v269 = ld_u32(base_on(&v262, 0u64.wrapping_add((v129 as u64))), ix_on(v262, v266), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v257, v210, v196, v214, bsl_w(v263, v234, cat_w(sub_r(splat(4294967295u32 as u32), v269), R([vdupq_n_u32(0); 1]))));
											break 'b37;
										} else {
											break 'b37;
										}
									}
									v276 = bic_r(v223, v200);
									v277 = any(&v276);
									if v277 {
										v279 = bsl_r(v276, v235, v214);
										(v213, v214) = (v276, v279);
										continue 'l15;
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
						'b26: {
							v217 = v183;
							v218 = and_r(v201, v217);
							v219 = any(&v218);
							if v219 {
								v282 = ((-1i64 as i32) as u32);
								v284 = lda_u64(add64(v210, splat64(600u64 as u64)), v218);
								v289 = add64(v210, add64(v284, cat_w(mul_r(splat(4u32 as u32), v141), R([vdupq_n_u32(0); 1]))));
								v290 = (v282 as i32);
								sta_u32(v289, v218, splat(v290 as u32));
								ia506ba1b6d638a13(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v218, v210, v141, splat(v290 as u32));
								break 'b26;
							} else {
								break 'b26;
							}
						}
						'b32: {
							v295 = v186;
							v296 = and_r(v201, v295);
							v297 = any(&v296);
							if v297 {
								v300 = lda_u64(add64(v210, splat64(600u64 as u64)), v296);
								sta_u32(add64(v210, add64(v300, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 1])))), v296, splat((1i64 as i32) as u32));
								ia506ba1b6d638a13(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v296, v210, v196, splat((1i64 as i32) as u32));
								break 'b32;
							} else {
								break 'b32;
							}
						}
						if ((v133 != 4u32)) {
							return ;
						} else {
							if v202 {
								v314 = (cx.fp as u64).wrapping_add(27904);
								v315 = v79.wrapping_add(40u64);
								v316 = (((v315 as u64)) as *const u32).read_unaligned();
								v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v65, v316);
								v318 = (cx.fp as u64).wrapping_add(29696);
								i3380e7ddd8b5b813(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v79, v129, v317, 2u32, v131, v133, 0u64);
								v320 = (cx.fp as u64).wrapping_add(35840);
								core::ptr::copy((v320 as u64) as *const u8, (v318 as u64) as *mut u8, 56);
								core::ptr::copy((v318 as u64) as *const u8, (v314 as u64) as *mut u8, 56);
								v323 = (((v315 as u64)) as *const u32).read_unaligned();
								v324 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v65, v323);
								v325 = fla((cx.fp as u64).wrapping_add(23808), 128);
								v326 = sub_r(v182, splat(1u32 as u32));
								v327 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								i072ffa9335d6eabb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, splat64(v65 as u64), splat64(v126 as u64), splat64(v314 as u64), splat64(v324 as u64), v134, v325, v326, splat(if true { u32::MAX } else { 0 }), orr_r(v327, add_r(v196, splat(1u32 as u32))));
								v331 = bic_r(v201, v295);
								{ let i = words1(v154); stj_u32(v201, bsl_r(v331, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v297 {
									v336 = (((v315 as u64)) as *const u32).read_unaligned();
									v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v296, v65, v336);
									v339 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									ia97c2704ca39e8e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v296, splat64(v337 as u64), splat(v339 as u32), v134, v210, v196);
									return ;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

