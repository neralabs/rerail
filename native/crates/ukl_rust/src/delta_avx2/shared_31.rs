//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68d0e068f7272e50(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v183: u64;
	let mut v184: u64;
	let mut v161: bool;
	let mut v163: u32;
	let mut v168: i64;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v231: R<1>;
	let mut v228: u32;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v259: u32;
	let mut v264: u32;
	let mut v267: u32;
	let mut v208: u32;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v278: u32;
	let mut v211: u64;
	let mut v244: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v290: R<1>;
	let mut v293: R<2>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v320: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: u32;
	let mut v306: u32;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v308: u32;
	let mut v333: u32;
	let mut v335: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v347: u32;
	let mut v345: u32;
	let mut v351: u32;
	let mut v354: u32;
	let mut v355: u64;
	let mut v356: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v360: u32;
	let mut v361: u64;
	let mut v365: bool;
	let mut v369: u32;
	let mut v370: u32;
	let mut v376: u32;
	let mut v388: u64;
	let mut v390: u32;
	let mut v392: u32;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v602: u64;
	let mut v603: u64;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v474: u64;
	let mut v475: u64;
	let mut v476: u32;
	let mut v485: u32;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v530: R<1>;
	let mut v531: u32;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v492: u32;
	let mut v534: R<2>;
	let mut v536: u64;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v551: bool;
	let mut v594: u32;
	let mut v555: u32;
	let mut v563: u32;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v566: R<1>;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v583: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(8704);
	v76 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, v81);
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
				v131 = (words1(bsl_r(v129, splat(0u32 as u32), splat(1u32 as u32)))[first(&v104) & 7] as u32);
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
			v146 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v148 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v153 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v154 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v153);
					v156 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v157 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v156);
					if v105 {
						if v105 {
							v183 = v157.wrapping_add(328u64);
							v184 = (((v183 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v184 as u32)))) {
								v163 = 0u32;
								'l25: loop {
									'b32: {
										v168 = (((v157.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v163)) as u64))) as u64)) as *const i64).read_unaligned();
										v169 = (v168 as u32);
										v170 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v104, 16);
										{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v173 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v175 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v177 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v179 = (l64(v170)[first(&v104) & 7] as u64);
										v180 = i0009237b1fe573ee(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v104, v154, v169, 0u32, v179);
										if ((v180 == 4294967295u32)) {
											break 'b32;
										} else {
											if v105 {
												(((v154.wrapping_add(((v180 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v199 = v154.wrapping_add(((v180.wrapping_add(8u32) as u64)));
												v200 = v154.wrapping_add(376u64);
												v201 = (((v200 as u64)) as *const u64).read_unaligned();
												(((v199 as u64)) as *mut u32).write_unaligned(((v201 as u32)));
												(((v200 as u64)) as *mut u64).write_unaligned(((v180 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v105 {
										v208 = v163.wrapping_add(1u32);
										if v105 {
											v211 = (((v183 as u64)) as *const u64).read_unaligned();
											if ((v208 < ((v211 as u32)))) {
												v163 = v208;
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
				v161 = any(&v16);
				if v161 {
					'b31: {
						if v161 {
							(v221, v222, v223) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v228 = (((base_on(&v221, (v146.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v228 == 4294967295u32)) {
										v237 = orr_r(v223, v221);
										v240 = v237;
										break 'b41;
									} else {
										v240 = v223;
										break 'b41;
									}
								}
								v241 = bic_r(v221, v240);
								v242 = any(&v241);
								if v242 {
									v244 = v222.wrapping_add(1u32);
									if v242 {
										if ((v244 < 9u32)) {
											(v221, v222, v223) = (v241, v244, v240);
											continue 'l30;
										} else {
											v231 = v240;
											break 'b31;
										}
									} else {
										v231 = v240;
										break 'b31;
									}
								} else {
									v231 = v240;
									break 'b31;
								}
							}
						} else {
							v231 = v50;
							break 'b31;
						}
					}
					v232 = bic_r(v16, v231);
					v233 = any(&v232);
					if v233 {
						'b50: {
							v252 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v252 as u64) as *mut u8, 176);
							v254 = (((v92 as u64)) as *const u64).read_unaligned();
							v256 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v232, v252, ((v254 as u32)));
							v258 = (((v256.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v259 = (v258 as u32);
							v264 = (((v146.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
							v267 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v233 {
								if ((0u32 < v259)) {
									(v270, v271) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v272 = add_r(splat(v270 as u32), a30);
											v273 = clt_r(v272, splat(v259 as u32));
											v274 = v273;
											v275 = and_r(v232, v274);
											v276 = any(&v275);
											if v276 {
												v290 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v272), splat(0u32 as u32))));
												v293 = ld_u64((0u64.wrapping_add((v256 as u64))) as *const u8, ix_on(v275, v290), 1);
												v296 = i243b97628db866d2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v275, v154, (lo::<1, 2>(v293)));
												v298 = bsl_r(v275, ceq_r(v296, splat(4294967295u32 as u32)), v273);
												v301 = v298;
												break 'b63;
											} else {
												v301 = v273;
												break 'b63;
											}
										}
										v302 = v301;
										v303 = bic_r(v232, v302);
										v305 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, bsl_r(v303, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v306 = v271.wrapping_add(v305);
										if v233 {
											v308 = v270.wrapping_add(a31);
											if v233 {
												if ((v308 < v259)) {
													(v270, v271) = (v308, v306);
													continue 'l55;
												} else {
													v278 = v306;
													break 'b50;
												}
											} else {
												v278 = v306;
												break 'b50;
											}
										} else {
											v278 = v306;
											break 'b50;
										}
									}
								} else {
									v278 = 0u32;
									break 'b50;
								}
							} else {
								v278 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v279 = and_r(v232, v103);
							v280 = any(&v279);
							if v280 {
								(((v117 as u64)) as *mut u32).write_unaligned(v278);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v320 = (((v117 as u64)) as *const u32).read_unaligned();
							if v280 {
								v323 = i8735009c19aee29e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v279, v154, v320);
								v324 = bsl_r(v279, splat(v323 as u32), splat(0u32 as u32));
								v327 = v324;
								break 'b68;
							} else {
								v327 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v280 {
								(((v117 as u64)) as *mut u32).write_unaligned((words1(v327)[last(&v279)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v333 = (((v117 as u64)) as *const u32).read_unaligned();
							v335 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v154, v320);
							v337 = (((v154.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v338 = (v337 as u32);
							if ((v338 == 0u32)) {
								v347 = 0u32;
								break 'b78;
							} else {
								v345 = (((v154.wrapping_add(((v338.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v347 = v345;
								break 'b78;
							}
						}
						'b81: {
							if ((v335 != v347)) {
								v351 = 32u32.wrapping_add(4u32.wrapping_mul(v335));
								v354 = v351;
								break 'b81;
							} else {
								v354 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v355 = v154.wrapping_add(352u64);
							v356 = (((v355 as u64)) as *const u64).read_unaligned();
							v357 = 384u64.wrapping_add(v356);
							v359 = v357.wrapping_add(((v354 as u64)));
							v360 = v320.wrapping_sub(v333);
							v361 = (v360 as u64);
							v365 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v100, 13u32, v359.wrapping_add(v361.wrapping_mul(((v267 as u64)))));
							if v365 {
								v369 = 1u32;
								break 'b84;
							} else {
								v369 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v370 = i943e395fa62b260c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v369, a30, a31, a27);
							if v280 {
								(((v117 as u64)) as *mut u32).write_unaligned(v370);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v376 = (((v117 as u64)) as *const u32).read_unaligned();
						if ((v376 == 0u32)) {
							return ;
						} else {
							if v233 {
								'b94: {
									if ((v354 != 0u32)) {
										i6826a8b390d71c38(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v154, v335, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v388 = (((v355 as u64)) as *const u64).read_unaligned();
									v390 = 384u32.wrapping_add(((v388 as u32)));
									if v233 {
										if ((0u32 < v259)) {
											(v392, v393, v394) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v395 = add_r(splat(v392 as u32), a30);
													v396 = clt_r(v395, splat(v259 as u32));
													v397 = v396;
													v398 = and_r(v232, v397);
													v399 = any(&v398);
													if v399 {
														v410 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v395), splat(0u32 as u32))));
														v413 = ld_u64((0u64.wrapping_add((v256 as u64))) as *const u8, ix_on(v398, v410), 1);
														v416 = bsl_r(v398, (lo::<1, 2>(v413)), splat(0u32 as u32));
														v417 = i243b97628db866d2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v398, v154, v416);
														v418 = bsl_r(v398, v417, splat(4294967295u32 as u32));
														v420 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v395));
														v423 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v398, v420), 1);
														v424 = bsl_r(v398, v423, splat(0u32 as u32));
														(v427, v428, v429) = (v418, v424, v416);
														break 'b107;
													} else {
														(v427, v428, v429) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b111: {
													v431 = and_r(v396, ceq_r(v427, splat(4294967295u32 as u32)));
													v432 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v433 = v431;
													v434 = bic_r(v232, v433);
													v435 = bsl_r(v434, splat(0u32 as u32), splat(1u32 as u32));
													v436 = fla((cx.fp as u64).wrapping_add(26880), 8);
													icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v435, a30, a31, a27);
													v438 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v232, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v232, 8);
													v441 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v442 = fla((cx.fp as u64).wrapping_add(27392), 8);
													icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v428, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v232, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v232, 8);
													v447 = clt_r(v393, splat(v333 as u32));
													v448 = and_r(v232, v447);
													v449 = bic_r(v232, v447);
													v450 = sub_r(splat(v333 as u32), v393);
													v451 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v452 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v454 = clt_r(v450, v452);
													v455 = bic_r(v448, v454);
													v456 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v458 = bsl_r(v449, splat(0u32 as u32), bsl_r(v455, v456, v450));
													if v280 {
														(v464, v465) = (v279, 0u32);
														'l110: loop {
															v466 = any(&v464);
															if v466 {
																v469 = clt_r(splat(v465 as u32), v458);
																v470 = and_r(v464, v469);
																v471 = any(&v470);
																if v471 {
																	v474 = v154.wrapping_add(376u64);
																	v475 = (((v474 as u64)) as *const u64).read_unaligned();
																	v476 = (v475 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v465) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v476);
																	v485 = (((v154.wrapping_add(((v476.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v474 as u64)) as *mut u64).write_unaligned(((v485 as u64)));
																	v488 = bic_r(v470, v231);
																	v489 = any(&v488);
																	if v489 {
																		v492 = v465.wrapping_add(1u32);
																		(v464, v465) = (v488, v492);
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
													if v399 {
														'b124: {
															v495 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v496 = add_r(v393, v495);
															v498 = cne_r(v427, splat(4294967295u32 as u32));
															v499 = bic_r(v398, v498);
															v501 = clt_r(v496, splat(v333 as u32));
															v502 = and_r(v499, v501);
															v503 = bic_r(v499, v501);
															v504 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v505 = add_r(splat(1u32 as u32), v504);
															v509 = ld_u32(base_on(&v502, 0u64.wrapping_add((a28 as u64))), ix_on(v502, v505), 4);
															v514 = bsl_r(v499, bsl_r(v503, add_r(splat(v390 as u32), mul_r(sub_r(v496, splat(v333 as u32)), splat(v267 as u32))), v509), v427);
															v515 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v516 = add_r(v394, v515);
															v517 = add_r(v514, splat(4u32 as u32));
															{ let i = words1(v517); stj_u32(v398, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v399 {
																(v530, v531) = (v398, 0u32);
																'l123: loop {
																	v534 = add64(add64(splat64(v154 as u64), cat_w(v514, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v536 = (2u32.wrapping_mul(v531) as u64);
																	{ let i = words1(v514); stj_u16(v530, splat(0u16 as u32), |j| ((0u64.wrapping_add((v154 as u64)).wrapping_add(8u64).wrapping_add((v536 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v539 = bic_r(v530, v231);
																	v540 = any(&v539);
																	if v540 {
																		v555 = v531.wrapping_add(1u32);
																		if v540 {
																			if ((v555 < 4u32)) {
																				(v530, v531) = (v539, v555);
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
															v542 = bic_r(v398, v231);
															v543 = add_r(v514, splat(24u32 as u32));
															{ let i = words1(v543); stj_u32(v542, splat(9u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v547 = add_r(v514, splat(28u32 as u32));
															{ let i = words1(v547); stj_u32(v542, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v551 = any(&v542);
															if v551 {
																v563 = 0u32;
																'l135: loop {
																	v564 = add_r(v514, splat(32u32 as u32));
																	v565 = 4u32.wrapping_mul(v563);
																	v566 = add_r(v564, splat(v565 as u32));
																	v568 = add64(splat64(v154 as u64), cat_w(v566, R([vdupq_n_u32(0); 1])));
																	v570 = i11369e09ba5622f4(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v542, v146, v259, v264, add_r(v516, v428), v563);
																	v571 = i11369e09ba5622f4(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v542, v146, v259, v264, v516, v563);
																	{ let i = words1(v566); stj_u32(v542, sub_r(v570, v571), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v551 {
																		v583 = v563.wrapping_add(1u32);
																		if v551 {
																			if ((v583 < 9u32)) {
																				v563 = v583;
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
														{ let i = words1(v514); stj_u32(v542, v429, |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v578 = and_r(v542, v433);
														v579 = any(&v578);
														if v579 {
															id19d1a00ae3dbc9c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v578, v154, v514);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v523 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v524 = add_r(v393, v523);
												v525 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v526 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v527 = add_r(v394, v526);
												if v233 {
													v594 = v392.wrapping_add(a31);
													if v233 {
														if ((v594 < v259)) {
															(v392, v393, v394) = (v594, v524, v527);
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
								if v280 {
									v602 = v154.wrapping_add(368u64);
									v603 = (((v602 as u64)) as *const u64).read_unaligned();
									(((v602 as u64)) as *mut u64).write_unaligned(v603.wrapping_add(((v320 as u64))));
									if ((v320 > v333)) {
										(((v355 as u64)) as *mut u64).write_unaligned(((v390.wrapping_add(v360.wrapping_mul(v267)).wrapping_sub(384u32) as u64)));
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

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69302431f34fef36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v42: i64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v82: u32;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v99: bool;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: i64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v167: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v212: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v240: R<1>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v256: R<1>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v274: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v421: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v307: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v398: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v435: bool;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v357: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v395: u32;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v1242: R<1>;
	let mut v1243: bool;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v370: u32;
	let mut v371: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v1247: R<1>;
	let mut v1253: R<1>;
	let mut v1259: R<1>;
	let mut v1265: R<1>;
	let mut v1271: R<1>;
	let mut v1277: R<1>;
	let mut v1283: R<1>;
	let mut v1289: R<1>;
	let mut v1293: R<1>;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v1301: R<1>;
	let mut v1302: bool;
	let mut v475: R<1>;
	let mut v473: R<1>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v1305: R<1>;
	let mut v1311: R<1>;
	let mut v1317: R<1>;
	let mut v1323: R<1>;
	let mut v1329: R<1>;
	let mut v1335: R<1>;
	let mut v1341: R<1>;
	let mut v1347: R<1>;
	let mut v1348: u32;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v626: R<2>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v1352: bool;
	let mut v481: bool;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: bool;
	let mut v1354: R<1>;
	let mut v1355: R<1>;
	let mut v1356: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v483: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v1367: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1371: R<1>;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1374: bool;
	let mut v1357: R<1>;
	let mut v1358: bool;
	let mut v496: u64;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v520: R<1>;
	let mut v521: u32;
	let mut v522: R<1>;
	let mut v659: R<1>;
	let mut v662: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v1377: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<1>;
	let mut v1380: R<1>;
	let mut v1382: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: bool;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1471: R<1>;
	let mut v1475: R<1>;
	let mut v1477: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v523: bool;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v677: R<1>;
	let mut v678: u32;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v1239: u32;
	let mut v1396: R<2>;
	let mut v1397: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: R<1>;
	let mut v1402: R<1>;
	let mut v1403: R<1>;
	let mut v1404: R<1>;
	let mut v1407: R<1>;
	let mut v1410: R<1>;
	let mut v1411: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1417: R<1>;
	let mut v1393: R<1>;
	let mut v1394: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v525: R<1>;
	let mut v684: bool;
	let mut v1419: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1425: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: bool;
	let mut v1466: u32;
	let mut v517: u32;
	let mut v542: u64;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v1434: R<1>;
	let mut v1436: R<1>;
	let mut v1442: R<1>;
	let mut v1448: R<1>;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1456: R<1>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v553: u32;
	let mut v556: R<1>;
	let mut v557: R<2>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v700: R<2>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: bool;
	let mut v691: R<1>;
	let mut v692: bool;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: u32;
	let mut v573: R<1>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v574: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v576: bool;
	let mut v737: R<2>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v752: u32;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v775: R<1>;
	let mut v776: u32;
	let mut v777: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v778: bool;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v799: bool;
	let mut v780: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v600: R<1>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v870: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v605: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v884: R<1>;
	let mut v914: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v623: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v818: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v904: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v821: u32;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v905: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v931: R<1>;
	let mut v937: R<1>;
	let mut v939: R<2>;
	let mut v944: R<1>;
	let mut v950: R<1>;
	let mut v952: R<2>;
	let mut v954: R<1>;
	let mut v960: R<1>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v968: R<1>;
	let mut v970: R<2>;
	let mut v975: R<1>;
	let mut v1094: R<1>;
	let mut v1095: u32;
	let mut v1096: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v912: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v1097: bool;
	let mut v834: u32;
	let mut v1001: R<2>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1010: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v1099: R<1>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1024: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1121: R<2>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1129: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<2>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: bool;
	let mut v1102: R<1>;
	let mut v1109: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v1076: R<1>;
	let mut v1079: R<1>;
	let mut v1141: R<2>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<2>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: bool;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: bool;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1171: R<1>;
	let mut v1175: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1189: R<1>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1197: R<1>;
	let mut v1198: bool;
	let mut v1040: R<1>;
	let mut v1043: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1210: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: bool;
	let mut v1236: u32;
	let mut v1053: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1067: R<1>;
	let mut v1070: R<1>;
	let mut v1219: R<1>;
	let mut v1222: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1223: bool;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1230: R<1>;
	let mut v1233: R<1>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v42 = 0i64;
		v59 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v64 = ia318614f02f3edfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v24, v66);
		v68 = bic_r(v24, v67);
		v69 = any(&v68);
		if v69 {
			v71 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v59, a2, 0u32);
			v72 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v59, a2, 1u32);
			v73 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v59, a2, 2u32);
			v74 = i40082d26b5f17611(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, a1, v71, v72);
			v76 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			v84 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v85 = id607ea762999671f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v71, v72, true, (0i64 as i64), (0i64 as i64));
			{ let i = words1(iota(0)); stj_u32(v68, v85, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v91, v92, v93, v94, v95, v96, v97, v98) = (v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v99 = any(&v91);
					if v99 {
						v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
						v133 = cne_r(v131, splat(4294967295u32 as u32));
						v134 = and_r(v91, v133);
						v135 = any(&v134);
						if v135 {
							v138 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v139 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v134, a0, v61, v138, 2u32);
							v140 = bsl_w(v134, v139, v92);
							v141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v142 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v134, a0, v61, v141, 3u32);
							v143 = bsl_w(v134, v142, v93);
							v144 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v94);
							v145 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v146 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, a0, v61, v145, 4u32);
							v147 = i947ebbcffbaaa3b0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, a1, v146);
							v149 = ceq_r(v147, R([vdupq_n_u32(0); 1]));
							v150 = and_r(v134, v149);
							v152 = bsl_r(v150, add_r(v95, splat(1u32 as u32)), v95);
							v153 = cgt_r(a3, splat(0u32 as u32));
							v156 = and_r(v153, ceq_r(v152, a3));
							v157 = and_r(v150, v156);
							v158 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
							v159 = bsl_r(v157, v158, v96);
							v160 = bsl_r(v157, v97, v98);
							v162 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
							v163 = bic_r(v134, v67);
							v164 = any(&v163);
							if v164 {
								v167 = i177cc3217e80decc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v163, a0, v71, v72, v144, v140, v143);
								{ let i = words1(iota(0)); stj_u32(v163, v167, |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v91, v92, v93, v94, v95, v96, v97, v98) = (v163, v140, v143, v144, v152, v159, v162, v160);
								continue 'l3;
							} else {
								(v101, v102, v103, v104) = (v152, v160, v162, v159);
								break 'b9;
							}
						} else {
							(v101, v102, v103, v104) = (v95, v98, v97, v96);
							break 'b9;
						}
					} else {
						(v101, v102, v103, v104) = (v95, v98, v97, v96);
						break 'b9;
					}
				}
				'b14: {
					v105 = ceq_r(v74, R([vdupq_n_u32(0); 1]));
					v108 = and_r(v105, ceq_r(a3, add_r(v101, splat(1u32 as u32))));
					v109 = ((-1i64 as i32) as i64);
					v110 = i7d34655cd5b7fb0b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v71, v72, v109, v109);
					v111 = add_r(a4, splat(0u32 as u32));
					v113 = add64(splat64(a1 as u64), cat_w(v111, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v111); stj_u32(v68, (lo::<1, 2>(v71)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v116 = add_r(a4, splat(4u32 as u32));
					v118 = add64(splat64(a1 as u64), cat_w(v116, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v116); stj_u32(v68, (lo::<1, 2>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v121 = add_r(a4, splat(8u32 as u32));
					v123 = add64(splat64(a1 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
					v124 = lo::<1, 2>(v73);
					{ let i = words1(v121); stj_u32(v68, v124, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v126 = add_r(a4, splat(12u32 as u32));
					v128 = add64(splat64(a1 as u64), cat_w(v126, R([vdupq_n_u32(0); 1])));
					if ((v63 == 4294967295u32)) {
						v173 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v69 {
							v220 = ie988a5f3f4b5f965(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v68, a0, v63, 0u32, v71);
							v222 = ceq_r(v220, splat(4294967295u32 as u32));
							v223 = bic_r(v68, v222);
							v224 = any(&v223);
							if v224 {
								v227 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v223, a0, v63, v220, 1u32);
								v229 = bsl_r(v223, (lo::<1, 2>(v227)), splat(4294967295u32 as u32));
								v173 = v229;
								break 'b14;
							} else {
								v173 = splat(4294967295u32 as u32);
								break 'b14;
							}
						} else {
							v173 = splat(v36 as u32);
							break 'b14;
						}
					}
				}
				'b22: {
					{ let i = words1(v126); stj_u32(v68, v173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v175 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v175); stj_u32(v68, v102, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v179 = add_r(a4, splat(20u32 as u32));
					v181 = add64(splat64(a1 as u64), cat_w(v179, R([vdupq_n_u32(0); 1])));
					v182 = v74;
					v183 = bic_r(v68, v182);
					v184 = v108;
					v185 = bic_r(v183, v184);
					{ let i = words1(v179); stj_u32(v68, bsl_r(v183, bsl_r(v185, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v189 = add_r(a4, splat(24u32 as u32));
					v191 = add64(splat64(a1 as u64), cat_w(v189, R([vdupq_n_u32(0); 1])));
					v192 = bic_r(v68, v184);
					{ let i = words1(v189); stj_u32(v68, add_r(v103, bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v196 = add_r(a4, splat(28u32 as u32));
					v198 = add64(splat64(a1 as u64), cat_w(v196, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v196); stj_u32(v68, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v200 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v200); stj_u32(v68, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v204 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v204); stj_u32(v68, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v208 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v208); stj_u32(v68, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v212 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v212); stj_u32(v68, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v68, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v217 = and_r(v68, v184);
					v218 = any(&v217);
					if v218 {
						v232 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v232); stj_u32(v217, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v236 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v236); stj_u32(v217, v124, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v240 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v240); stj_u32(v217, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v244 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v244); stj_u32(v217, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v248 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v248); stj_u32(v217, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v252 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v252); stj_u32(v217, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v256 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v256); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v269, v270, v271, v272, v273) = (v217, 0u32, splat(0u32 as u32), v67, splat(0u32 as u32));
						'l21: loop {
							'b29: {
								v274 = any(&v269);
								if v274 {
									v283 = clt_r(splat(v270 as u32), v110);
									v284 = and_r(v269, v283);
									v285 = any(&v284);
									if v285 {
										'b39: {
											v289 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v284, a0, v71, v72, v109, v109, ((v270 as i64)));
											v291 = ceq_r(v289, splat(4294967295u32 as u32));
											v292 = and_r(v284, v291);
											v293 = bsl_r(v292, splat(8u32 as u32), v271);
											v294 = orr_r(v272, v292);
											v295 = bic_r(v284, v294);
											v296 = any(&v295);
											if v296 {
												'b45: {
													v299 = cat_w(v289, R([vdupq_n_u32(0); 1]));
													v300 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v301 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v295, splat64(a0 as u64), v71, v299, v300);
													v303 = 20u32.wrapping_add(4u32.wrapping_mul(v270));
													v304 = 4u32.wrapping_mul(v303);
													v305 = add_r(a4, splat(v304 as u32));
													v307 = add64(splat64(a1 as u64), cat_w(v305, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v305); stj_u32(v295, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v310 = ceq_r(v301, splat(1u32 as u32));
													v311 = and_r(v295, v310);
													v312 = bic_r(v295, v310);
													v313 = any(&v311);
													if v313 {
														v322 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v323 = if123f50f16327a66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v311, a1, a4, v303, v322);
														v325 = cne_r(v323, splat(4294967295u32 as u32));
														v326 = and_r(v311, v325);
														v327 = bic_r(v311, v325);
														v328 = bsl_r(v326, splat(3u32 as u32), v301);
														v331 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v323, splat(1u32 as u32))));
														v334 = ld_u32(base_on(&v326, 0u64.wrapping_add((a1 as u64))), ix_on(v326, v331), 1);
														v335 = bsl_r(v326, v334, splat(0u32 as u32));
														v336 = any(&v327);
														if v336 {
															v357 = bsl_r(v327, splat(((65024u32 | v270.wrapping_shl(16u32 as u32))) as u32), v335);
															(v339, v340) = (v328, v357);
															break 'b45;
														} else {
															(v339, v340) = (v328, v335);
															break 'b45;
														}
													} else {
														(v339, v340) = (v301, splat(0u32 as u32));
														break 'b45;
													}
												}
												v342 = ceq_r(v339, splat(6u32 as u32));
												v343 = and_r(v312, v342);
												v344 = bic_r(v312, v342);
												v345 = bsl_r(v343, splat(6u32 as u32), v293);
												v346 = orr_r(v294, v343);
												v348 = ceq_r(v339, splat(0u32 as u32));
												v349 = and_r(v344, v348);
												v350 = bsl_r(v349, splat(8u32 as u32), v345);
												v351 = orr_r(v346, v349);
												v352 = bic_r(v295, v351);
												v353 = any(&v352);
												if v353 {
													v360 = ceq_r(v339, splat(4u32 as u32));
													v363 = orr_r(v360, ceq_r(v339, splat(5u32 as u32)));
													v364 = and_r(v352, v363);
													v367 = bsl_r(v364, orr_r(v273, splat(1u32.wrapping_shl(v270 as u32) as u32)), v273);
													{ let i = words1(v305); stj_u32(v352, v339, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v370 = 4u32.wrapping_mul(v303.wrapping_add(1u32));
													v371 = add_r(a4, splat(v370 as u32));
													{ let i = words1(v371); stj_u32(v352, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v376 = 4u32.wrapping_mul(v303.wrapping_add(2u32));
													v377 = add_r(a4, splat(v376 as u32));
													v379 = add64(splat64(a1 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
													v380 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v377); stj_u32(v352, (lo::<1, 2>(v380)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v384 = 4u32.wrapping_mul(v303.wrapping_add(3u32));
													v385 = add_r(a4, splat(v384 as u32));
													v387 = add64(splat64(a1 as u64), cat_w(v385, R([vdupq_n_u32(0); 1])));
													v388 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words1(v385); stj_u32(v352, (lo::<1, 2>(shr64(v388, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v316, v317, v318) = (v351, v350, v367);
													break 'b39;
												} else {
													(v316, v317, v318) = (v351, v350, v273);
													break 'b39;
												}
											} else {
												(v316, v317, v318) = (v294, v293, v273);
												break 'b39;
											}
										}
										v319 = bic_r(v284, v316);
										v320 = any(&v319);
										if v320 {
											v395 = v270.wrapping_add(1u32);
											(v269, v270, v271, v272, v273) = (v319, v395, v317, v316, v318);
											continue 'l21;
										} else {
											(v276, v277, v278) = (v316, v318, v317);
											break 'b29;
										}
									} else {
										(v276, v277, v278) = (v272, v273, v271);
										break 'b29;
									}
								} else {
									(v276, v277, v278) = (v272, v273, v271);
									break 'b29;
								}
							}
							v279 = bic_r(v217, v276);
							v280 = any(&v279);
							if v280 {
								v398 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v398); stj_u32(v279, v277, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v405 = bsl_r(v279, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v110))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v279, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v407 = bsl_r(v279, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v262, v263, v264, v265) = (v276, v405, v278, v407);
								break 'b22;
							} else {
								(v262, v263, v264, v265) = (v276, splat(12u32 as u32), v278, splat(if true { u32::MAX } else { 0 }));
								break 'b22;
							}
						}
					} else {
						(v262, v263, v264, v265) = (v67, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b22;
					}
				}
				v266 = bic_r(v68, v262);
				v267 = any(&v266);
				if v267 {
					(v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v266, 0u32, splat64(0u64 as u64), v263, v262, v264, splat(v36 as u32), splat(v36 as u32), v265);
					'l30: loop {
						'b42: {
							v421 = any(&v412);
							if v421 {
								v430 = clt_r(splat(v413 as u32), v103);
								v431 = and_r(v412, v430);
								v432 = any(&v431);
								if v432 {
									'b54: {
										v435 = (v413 == 0u32);
										if v435 {
											v439 = bsl_r(v431, cne_r(v104, splat(4294967295u32 as u32)), splat(if v435 { u32::MAX } else { 0 }));
											v442 = v439;
											break 'b54;
										} else {
											v442 = splat(if v435 { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									'b62: {
										v443 = v442;
										v444 = and_r(v431, v443);
										v445 = bic_r(v431, v443);
										v446 = bsl_r(v444, v102, splat(4294967295u32 as u32));
										v447 = any(&v445);
										if v447 {
											'b65: {
												v449 = (v413 > 0u32);
												if v449 {
													v475 = splat(if v449 { u32::MAX } else { 0 });
													break 'b65;
												} else {
													v473 = bsl_r(v445, cne_r(v104, splat(4294967295u32 as u32)), splat(if v449 { u32::MAX } else { 0 }));
													v475 = v473;
													break 'b65;
												}
											}
											v476 = orr_r(v475, v108);
											(v478, v479, v480) = (v445, 0u32, v446);
											'l69: loop {
												'b82: {
													v481 = any(&v478);
													if v481 {
														v487 = clt_r(splat(v479 as u32), v103);
														v491 = and_r(and_r(v487, ceq_r(v480, splat(4294967295u32 as u32))), v476);
														v492 = and_r(v478, v491);
														v493 = any(&v492);
														if v493 {
															'b99: {
																v496 = (v479 as u64);
																v499 = eq64(and_r(shr64(v414, (v496 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v500 = v499;
																v501 = and_r(v492, v500);
																v502 = any(&v501);
																if v502 {
																	v505 = ieef938b4aeb395ff(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v501, a0, v71, v72, v479);
																	v506 = i9aa5891b039bd5c4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v501, splat64(a0 as u64), splat64(a1 as u64), a4, v415, v71, v72, v505, v74, v108, v73);
																	v507 = bsl_r(v501, v506, v499);
																	v510 = v507;
																	break 'b99;
																} else {
																	v510 = v499;
																	break 'b99;
																}
															}
															v511 = v510;
															v512 = and_r(v492, v511);
															v513 = bsl_r(v512, splat(v479 as u32), v480);
															v514 = bic_r(v492, v416);
															v515 = any(&v514);
															if v515 {
																v517 = v479.wrapping_add(1u32);
																(v478, v479, v480) = (v514, v517, v513);
																continue 'l69;
															} else {
																v483 = v513;
																break 'b82;
															}
														} else {
															v483 = v480;
															break 'b82;
														}
													} else {
														v483 = v480;
														break 'b82;
													}
												}
												v484 = bic_r(v445, v416);
												v485 = cne_r(v483, splat(4294967295u32 as u32));
												(v520, v521, v522) = (v484, 0u32, v483);
												'l92: loop {
													'b110: {
														v523 = any(&v520);
														if v523 {
															v534 = clt_r(splat(v521 as u32), v103);
															v537 = and_r(v534, ceq_r(v522, splat(4294967295u32 as u32)));
															v538 = and_r(v520, v537);
															v539 = any(&v538);
															if v539 {
																v542 = (v521 as u64);
																v546 = eq64(and_r(shr64(v414, (v542 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v547 = and_r(v538, v546);
																v548 = bsl_r(v547, splat(v521 as u32), v522);
																v549 = bic_r(v538, v416);
																v550 = any(&v549);
																if v550 {
																	v553 = v521.wrapping_add(1u32);
																	(v520, v521, v522) = (v549, v553, v548);
																	continue 'l92;
																} else {
																	v525 = v548;
																	break 'b110;
																}
															} else {
																v525 = v522;
																break 'b110;
															}
														} else {
															v525 = v522;
															break 'b110;
														}
													}
													v527 = and_r(cne_r(v525, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v530 = and_r(v527, ceq_r(v485, R([vdupq_n_u32(0); 1])));
													v531 = and_r(v484, v530);
													v532 = any(&v531);
													if v532 {
														v556 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v531, a0, v71, v72, v525);
														v557 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v531, a0, v61, v556, 4u32);
														v558 = ne64(v557, splat64(v77 as u64));
														v560 = and_r(v558, ne64(v557, splat64(v80 as u64)));
														v563 = and_r(v560, ne64(v557, splat64(v83 as u64)));
														v564 = and_r(v531, v563);
														v565 = any(&v564);
														if v565 {
															v568 = bsl_r(v564, splat(4294967295u32 as u32), v525);
															(v571, v572, v573) = (v564, 0u32, v568);
															'l128: loop {
																v574 = any(&v571);
																if v574 {
																	'b146: {
																		v576 = (v572 < 64u32);
																		if v576 {
																			v580 = bsl_r(v571, ceq_r(v573, splat(4294967295u32 as u32)), splat(if v576 { u32::MAX } else { 0 }));
																			v583 = v580;
																			break 'b146;
																		} else {
																			v583 = splat(if v576 { u32::MAX } else { 0 });
																			break 'b146;
																		}
																	}
																	v584 = v583;
																	v585 = and_r(v571, v584);
																	v586 = any(&v585);
																	if v586 {
																		'b163: {
																			v588 = add_r(a6, splat(v572 as u32));
																			v591 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v585, v588), 1);
																			v592 = v591;
																			v593 = clt_r(v592, v103);
																			v594 = v593;
																			v595 = and_r(v585, v594);
																			v596 = bic_r(v585, v594);
																			v597 = any(&v595);
																			if v597 {
																				v600 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v595, a0, v71, v72, v592);
																				v601 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v595, a0, v61, v600, 4u32);
																				v604 = v601;
																				break 'b163;
																			} else {
																				v604 = splat64(v42 as u64);
																				break 'b163;
																			}
																		}
																		v605 = bsl_w(v596, splat64(v77 as u64), v604);
																		v610 = and_r(v593, eq64(and_r(shrv64(v414, and_r(lo::<1, 2>(cat_w(v591, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v612 = and_r(v610, ne64(v605, splat64(v77 as u64)));
																		v614 = and_r(v612, ne64(v605, splat64(v80 as u64)));
																		v617 = and_r(v614, ne64(v605, splat64(v83 as u64)));
																		v618 = and_r(v585, v617);
																		v619 = bsl_r(v618, v592, v573);
																		v620 = bic_r(v585, v416);
																		v621 = any(&v620);
																		if v621 {
																			v623 = v572.wrapping_add(1u32);
																			(v571, v572, v573) = (v620, v623, v619);
																			continue 'l128;
																		} else {
																			v452 = v619;
																			break 'b62;
																		}
																	} else {
																		v452 = v573;
																		break 'b62;
																	}
																} else {
																	v452 = v573;
																	break 'b62;
																}
															}
														} else {
															v452 = v525;
															break 'b62;
														}
													} else {
														v452 = v525;
														break 'b62;
													}
												}
											}
										} else {
											v452 = v446;
											break 'b62;
										}
									}
									'b70: {
										v456 = bsl_w(v431, orr_r(v414, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v452, R([vdupq_n_u32(0); 1]))), splat(63)))), v414);
										v457 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v431, a0, v71, v72, v452);
										v458 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v459 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v431, a0, v61, v457, 2u32);
										{ let i = words1(iota(0)); stj_u64(v431, v459, |j| (((cx.fp as u64).wrapping_add(13824)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v461 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v431, a0, v61, v457, 3u32);
										v462 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v431, a0, v61, v457, 4u32);
										v463 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v431, a0, v61, v457, 5u32);
										v464 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v465 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v431, a0, v71, v72, v464, v461);
										v467 = eq64(v462, splat64(v83 as u64));
										v468 = and_r(v431, v467);
										v469 = any(&v468);
										if v469 {
											v626 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let i = words1(iota(0)); stj_u32(v468, v415, |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v628 = iba6b4fcb787ad91e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v468, splat64(a0 as u64), splat64(a1 as u64), a4, v415, v71, v72, v457, v84, v626);
											v630 = cne_r(v628, splat(0u32 as u32));
											v631 = and_r(v468, v630);
											v632 = bsl_r(v631, v628, v417);
											v633 = orr_r(v416, v631);
											v634 = bic_r(v468, v633);
											v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(8 * r))));
											v636 = bsl_r(v634, v635, v415);
											(v639, v640, v641, v642) = (v634, v633, v636, v632);
											break 'b70;
										} else {
											(v639, v640, v641, v642) = (v34, v416, v415, v417);
											break 'b70;
										}
									}
									'b85: {
										v643 = bic_r(v431, v639);
										v644 = bic_r(v643, v640);
										v645 = any(&v644);
										if v645 {
											'b93: {
												if v435 {
													v659 = bsl_r(v644, cne_r(v104, splat(4294967295u32 as u32)), splat(if v435 { u32::MAX } else { 0 }));
													v662 = v659;
													break 'b93;
												} else {
													v662 = splat(if v435 { u32::MAX } else { 0 });
													break 'b93;
												}
											}
											v663 = ceq_r(v104, splat(4294967295u32 as u32));
											v664 = eq64(v462, splat64(v77 as u64));
											v666 = orr_r(v663, v664);
											v667 = bic_r(v644, v666);
											v668 = v662;
											v669 = bic_r(v667, v668);
											v671 = clt_r(v452, v102);
											v672 = bic_r(v669, v671);
											v675 = bsl_r(v667, bsl_r(v669, bsl_r(v672, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v677, v678, v679, v680, v681, v682, v683) = (v644, 0u32, v642, v640, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v418);
											'l102: loop {
												'b121: {
													v684 = any(&v677);
													if v684 {
														v695 = clt_r(splat(v678 as u32), v465);
														v696 = and_r(v677, v695);
														v697 = any(&v696);
														if v697 {
															'b131: {
																v700 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v702 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v696, a0, v71, v72, v700, v461, ((v678 as i64)));
																v704 = ceq_r(v702, splat(4294967295u32 as u32));
																v705 = and_r(v696, v704);
																v706 = bsl_r(v705, splat(8u32 as u32), v679);
																v707 = orr_r(v680, v705);
																v708 = bic_r(v696, v707);
																v709 = any(&v708);
																if v709 {
																	v712 = cat_w(v702, R([vdupq_n_u32(0); 1]));
																	v713 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v714 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v708, splat64(a0 as u64), v71, v712, v713);
																	v716 = ceq_r(v714, splat(0u32 as u32));
																	v717 = and_r(v708, v716);
																	v718 = bsl_r(v717, splat(8u32 as u32), v706);
																	v719 = orr_r(v707, v717);
																	v720 = bic_r(v708, v719);
																	v721 = any(&v720);
																	if v721 {
																		'b143: {
																			v731 = ceq_r(v714, splat(1u32 as u32));
																			v732 = v731;
																			v733 = and_r(v720, v732);
																			v734 = any(&v733);
																			if v734 {
																				v737 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v738 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v733, splat64(a1 as u64), a4, v641, v737);
																				v740 = bsl_r(v733, ceq_r(v738, splat(4294967295u32 as u32)), v731);
																				v743 = v740;
																				break 'b143;
																			} else {
																				v743 = v731;
																				break 'b143;
																			}
																		}
																		v744 = v743;
																		v745 = and_r(v720, v744);
																		v746 = bsl_r(v745, splat(if true { u32::MAX } else { 0 }), v681);
																		v748 = ceq_r(v714, splat(6u32 as u32));
																		v749 = and_r(v720, v748);
																		v750 = bsl_r(v749, splat(if true { u32::MAX } else { 0 }), v682);
																		(v724, v725, v726, v727) = (v719, v718, v746, v750);
																		break 'b131;
																	} else {
																		(v724, v725, v726, v727) = (v719, v718, v681, v682);
																		break 'b131;
																	}
																} else {
																	(v724, v725, v726, v727) = (v707, v706, v681, v682);
																	break 'b131;
																}
															}
															v728 = bic_r(v696, v724);
															v729 = any(&v728);
															if v729 {
																v752 = v678.wrapping_add(1u32);
																(v677, v678, v679, v680, v681, v682, v683) = (v728, v752, v725, v724, v726, v727, v702);
																continue 'l102;
															} else {
																(v686, v687, v688, v689, v690) = (v724, v725, v726, v727, v702);
																break 'b121;
															}
														} else {
															(v686, v687, v688, v689, v690) = (v680, v679, v681, v682, v683);
															break 'b121;
														}
													} else {
														(v686, v687, v688, v689, v690) = (v680, v679, v681, v682, v683);
														break 'b121;
													}
												}
												v691 = bic_r(v644, v686);
												v692 = any(&v691);
												if v692 {
													'b140: {
														v755 = v664;
														v756 = bic_r(v691, v755);
														v757 = any(&v756);
														if v757 {
															v760 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v756, a1, v463, v465);
															v761 = bsl_r(v756, v760, splat(4294967295u32 as u32));
															v764 = v761;
															break 'b140;
														} else {
															v764 = splat(4294967295u32 as u32);
															break 'b140;
														}
													}
													'b148: {
														v765 = and_r(v691, v755);
														v766 = any(&v765);
														if v766 {
															(v775, v776, v777) = (v765, 0u32, splat(4294967295u32 as u32));
															'l147: loop {
																'b159: {
																	v778 = any(&v775);
																	if v778 {
																		'b164: {
																			v799 = (v776 < 6u32);
																			if v799 {
																				v803 = bsl_r(v775, ceq_r(v777, splat(4294967295u32 as u32)), splat(if v799 { u32::MAX } else { 0 }));
																				v806 = v803;
																				break 'b164;
																			} else {
																				v806 = splat(if v799 { u32::MAX } else { 0 });
																				break 'b164;
																			}
																		}
																		v807 = v806;
																		v808 = and_r(v775, v807);
																		v809 = any(&v808);
																		if v809 {
																			'b186: {
																				v815 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v776))) as u64)));
																				v816 = (((v815 as u64)) as *const u32).read_unaligned();
																				v818 = (((v816 as i64)) != (0i64 as i64));
																				if v818 {
																					v821 = (((v815 as u64)) as *const u32).read_unaligned();
																					v824 = bsl_r(v808, eq64(splat64(((v821 as i64)) as u64), v463), splat(if v818 { u32::MAX } else { 0 }));
																					v827 = v824;
																					break 'b186;
																				} else {
																					v827 = splat(if v818 { u32::MAX } else { 0 });
																					break 'b186;
																				}
																			}
																			v828 = v827;
																			v829 = and_r(v808, v828);
																			v830 = bsl_r(v829, splat(v776 as u32), v777);
																			v831 = bic_r(v808, v686);
																			v832 = any(&v831);
																			if v832 {
																				v834 = v776.wrapping_add(1u32);
																				(v775, v776, v777) = (v831, v834, v830);
																				continue 'l147;
																			} else {
																				v780 = v830;
																				break 'b159;
																			}
																		} else {
																			v780 = v777;
																			break 'b159;
																		}
																	} else {
																		v780 = v777;
																		break 'b159;
																	}
																}
																v781 = bic_r(v765, v686);
																v783 = ceq_r(v780, splat(4294967295u32 as u32));
																v784 = and_r(v781, v783);
																v785 = bsl_r(v784, splat(7u32 as u32), v687);
																v786 = orr_r(v686, v784);
																v787 = bic_r(v781, v639);
																v788 = bic_r(v787, v786);
																v790 = orr_r(v688, v689);
																v791 = and_r(v788, v790);
																v792 = bsl_r(v791, splat(5u32 as u32), v785);
																v793 = orr_r(v786, v791);
																v794 = bic_r(v788, v639);
																v795 = bic_r(v794, v793);
																v796 = bsl_r(v795, splat(5u32 as u32), v690);
																v797 = bsl_r(v795, v780, v419);
																(v770, v771, v772, v773) = (v792, v793, v796, v797);
																break 'b148;
															}
														} else {
															(v770, v771, v772, v773) = (v687, v686, v690, v419);
															break 'b148;
														}
													}
													'b162: {
														if v757 {
															v838 = eq64(v462, splat64(v80 as u64));
															v839 = and_r(v756, v838);
															v840 = bic_r(v756, v838);
															v843 = and_r(ceq_r(v662, R([vdupq_n_u32(0); 1])), v688);
															v844 = and_r(v839, v843);
															v845 = bsl_r(v844, splat(4u32 as u32), v770);
															v846 = orr_r(v771, v844);
															v847 = bic_r(v839, v639);
															v848 = bic_r(v847, v846);
															v849 = bic_r(v848, v668);
															v851 = bsl_r(v848, bsl_r(v849, splat(4u32 as u32), splat(1u32 as u32)), v772);
															v853 = ceq_r(v764, splat(4294967295u32 as u32));
															v854 = bic_r(v848, v853);
															v856 = bsl_r(v848, bsl_r(v854, v764, splat(255u32 as u32)), v773);
															v857 = bsl_r(v848, splat(1u32 as u32), splat(0u32 as u32));
															v858 = any(&v840);
															if v858 {
																'b175: {
																	v870 = and_r(v689, v105);
																	v873 = orr_r(v688, and_r(v870, ceq_r(v108, R([vdupq_n_u32(0); 1]))));
																	v874 = v873;
																	v875 = bic_r(v840, v874);
																	v876 = any(&v875);
																	if v876 {
																		'b182: {
																			v879 = v105;
																			v880 = and_r(v875, v879);
																			v881 = any(&v880);
																			if v881 {
																				'b187: {
																					v898 = eq64(v463, v73);
																					v899 = v898;
																					v900 = bic_r(v880, v899);
																					v901 = any(&v900);
																					if v901 {
																						v907 = i92a36550f8165acc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v900, splat64(a0 as u64), v463);
																						v908 = bsl_r(v900, v907, v898);
																						v911 = v908;
																						break 'b187;
																					} else {
																						v911 = v898;
																						break 'b187;
																					}
																				}
																				v912 = bsl_r(v880, v911, v105);
																				v904 = v912;
																				break 'b182;
																			} else {
																				v904 = v105;
																				break 'b182;
																			}
																		}
																		v905 = bsl_r(v875, v904, v873);
																		v884 = v905;
																		break 'b175;
																	} else {
																		v884 = v873;
																		break 'b175;
																	}
																}
																v887 = orr_r(v662, and_r(v884, v420));
																v888 = bic_r(v840, v887);
																v889 = v884;
																v890 = bic_r(v888, v889);
																v893 = bsl_r(v840, bsl_r(v888, bsl_r(v890, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v851);
																v894 = bic_r(v840, v853);
																v896 = bsl_r(v840, bsl_r(v894, v764, splat(255u32 as u32)), v856);
																(v861, v862, v863, v864, v865) = (v846, v893, v896, v857, v845);
																break 'b162;
															} else {
																(v861, v862, v863, v864, v865) = (v846, v851, v856, v857, v845);
																break 'b162;
															}
														} else {
															(v861, v862, v863, v864, v865) = (v771, v772, v773, splat(0u32 as u32), v770);
															break 'b162;
														}
													}
													v866 = bic_r(v691, v639);
													v867 = bic_r(v866, v861);
													v868 = any(&v867);
													if v868 {
														'b185: {
															v914 = ceq_r(v862, splat(1u32 as u32));
															v917 = orr_r(v914, ceq_r(v862, splat(2u32 as u32)));
															v918 = and_r(v867, v917);
															v919 = any(&v918);
															if v919 {
																'b188: {
																	v923 = ceq_r(v764, splat(4294967295u32 as u32));
																	v924 = bic_r(v918, v923);
																	v925 = any(&v924);
																	if v925 {
																		v981 = ceq_r(v764, splat(2u32 as u32));
																		v982 = bic_r(v924, v981);
																		v984 = ceq_r(v764, splat(3u32 as u32));
																		v985 = bic_r(v982, v984);
																		v987 = ceq_r(v764, splat(6u32 as u32));
																		v988 = bic_r(v985, v987);
																		v992 = bsl_r(v924, bsl_r(v982, bsl_r(v985, bsl_r(v988, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v995 = v992;
																		break 'b188;
																	} else {
																		v995 = splat(4294967295u32 as u32);
																		break 'b188;
																	}
																}
																'b198: {
																	v997 = cne_r(v995, splat(4294967295u32 as u32));
																	v998 = and_r(v918, v997);
																	v999 = any(&v998);
																	if v999 {
																		'b202: {
																			v1001 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1003 = ia50da6b46aac53eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v998, a0, v71, v72, v1001, v461, cat_w(v995, R([vdupq_n_u32(0); 1])));
																			v1004 = cne_r(v1003, splat(4294967295u32 as u32));
																			v1005 = v1004;
																			v1006 = and_r(v998, v1005);
																			v1007 = any(&v1006);
																			if v1007 {
																				v1017 = cat_w(v1003, R([vdupq_n_u32(0); 1]));
																				v1018 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1019 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1006, splat64(a0 as u64), v71, v1017, v1018);
																				v1021 = bsl_r(v1006, ceq_r(v1019, splat(1u32 as u32)), v1004);
																				v1024 = v1021;
																				break 'b202;
																			} else {
																				v1024 = v1004;
																				break 'b202;
																			}
																		}
																		v1025 = v1024;
																		v1026 = and_r(v998, v1025);
																		v1027 = any(&v1026);
																		if v1027 {
																			v1029 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1030 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1031 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1026, splat64(a1 as u64), a4, v641, v1030);
																			v1033 = cne_r(v1031, splat(4294967295u32 as u32));
																			v1034 = and_r(v1026, v1033);
																			v1035 = any(&v1034);
																			if v1035 {
																				'b223: {
																					v1040 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1031, splat(1u32 as u32))));
																					v1043 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1034, v1040), 1);
																					v1045 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1043.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1046 = clt_r(v1045, splat(6u32 as u32));
																					v1047 = v1046;
																					v1048 = and_r(v1034, v1047);
																					v1049 = any(&v1048);
																					if v1049 {
																						v1053 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1043.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1055 = ceq_r(v1045, splat(2u32 as u32));
																						v1056 = bic_r(v1048, v1055);
																						v1058 = ceq_r(v1045, splat(3u32 as u32));
																						v1059 = bic_r(v1056, v1058);
																						v1061 = ceq_r(v1045, splat(6u32 as u32));
																						v1062 = bic_r(v1059, v1061);
																						v1067 = bsl_r(v1048, ceq_r(v1053, bsl_r(v1056, bsl_r(v1059, bsl_r(v1062, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1046);
																						v1070 = v1067;
																						break 'b223;
																					} else {
																						v1070 = v1046;
																						break 'b223;
																					}
																				}
																				v1071 = v1070;
																				v1072 = and_r(v1034, v1071);
																				v1073 = bsl_r(v1072, v1043, splat(4294967295u32 as u32));
																				v1010 = v1073;
																				break 'b198;
																			} else {
																				v1010 = splat(4294967295u32 as u32);
																				break 'b198;
																			}
																		} else {
																			v1010 = splat(4294967295u32 as u32);
																			break 'b198;
																		}
																	} else {
																		v1010 = splat(4294967295u32 as u32);
																		break 'b198;
																	}
																}
																'b209: {
																	v1012 = cne_r(v1010, splat(4294967295u32 as u32));
																	v1013 = and_r(v918, v1012);
																	v1014 = bic_r(v918, v1012);
																	v1015 = any(&v1013);
																	if v1015 {
																		v1076 = bsl_r(v1013, and_r(v1010, splat(255u32 as u32)), splat(255u32 as u32));
																		v1079 = v1076;
																		break 'b209;
																	} else {
																		v1079 = splat(255u32 as u32);
																		break 'b209;
																	}
																}
																v1084 = orr_r(ceq_r(and_r(v74, ceq_r(v764, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v662);
																v1085 = and_r(v1014, v1084);
																v1086 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1087 = bsl_r(v1085, v1086, splat(4294967295u32 as u32));
																v1088 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																v1089 = bsl_r(v1085, v1088, v1079);
																v1090 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v1085, add_r(v1090, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v928, v929) = (v1087, v1089);
																break 'b185;
															} else {
																(v928, v929) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b185;
															}
														}
														v931 = add_r(a4, mul_r(splat(4u32 as u32), v641));
														{ let i = words1(v931); stj_u32(v867, v862, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v937 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(1u32 as u32))));
														v939 = add64(splat64(a1 as u64), cat_w(v937, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v937); stj_u32(v867, (lo::<1, 2>(v463)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v944 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(2u32 as u32))));
														{ let i = words1(v944); stj_u32(v867, v465, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v950 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(3u32 as u32))));
														v952 = add64(splat64(a1 as u64), cat_w(v950, R([vdupq_n_u32(0); 1])));
														v954 = orr_r(v863, R(core::array::from_fn(|r| vshlq_u32(v675.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v950); stj_u32(v867, orr_r(v954, R(core::array::from_fn(|r| vshlq_u32(v864.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(4u32 as u32))));
														v962 = add64(splat64(a1 as u64), cat_w(v960, R([vdupq_n_u32(0); 1])));
														v963 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words1(v960); stj_u32(v867, (lo::<1, 2>(v963)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v968 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(5u32 as u32))));
														v970 = add64(splat64(a1 as u64), cat_w(v968, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v968); stj_u32(v867, (lo::<1, 2>(v461)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v975 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(6u32 as u32))));
														{ let i = words1(v975); stj_u32(v867, v928, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1094, v1095, v1096) = (v867, 0u32, splat(0u32 as u32));
														'l189: loop {
															'b201: {
																v1097 = any(&v1094);
																if v1097 {
																	v1116 = clt_r(splat(v1095 as u32), v465);
																	v1117 = and_r(v1094, v1116);
																	v1118 = any(&v1117);
																	if v1118 {
																		'b212: {
																			v1121 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1123 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, a0, v71, v72, v1121, v461, ((v1095 as i64)));
																			v1124 = cat_w(v1123, R([vdupq_n_u32(0); 1]));
																			v1125 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1126 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, splat64(a0 as u64), v71, v1124, v1125);
																			v1127 = add_r(v641, splat(8u32 as u32));
																			v1129 = add_r(v1127, splat(4u32.wrapping_mul(v1095) as u32));
																			v1131 = add_r(a4, mul_r(splat(4u32 as u32), v1129));
																			v1133 = add64(splat64(a1 as u64), cat_w(v1131, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1131); stj_u32(v1117, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1136 = ceq_r(v1126, splat(1u32 as u32));
																			v1137 = and_r(v1117, v1136);
																			v1138 = any(&v1137);
																			if v1138 {
																				v1141 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1142 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1137, splat64(a1 as u64), a4, v1129, v1141);
																				v1143 = cne_r(v1142, splat(4294967295u32 as u32));
																				v1146 = and_r(v1143, cge_r(v1142, v641));
																				v1147 = and_r(v1137, v1146);
																				v1148 = bic_r(v1137, v1146);
																				v1149 = bsl_r(v1147, splat(3u32 as u32), v1126);
																				v1152 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1142, splat(1u32 as u32))));
																				v1154 = add64(splat64(a1 as u64), cat_w(v1152, R([vdupq_n_u32(0); 1])));
																				v1155 = ld_u32(base_on(&v1147, 0u64.wrapping_add((a1 as u64))), ix_on(v1147, v1152), 1);
																				v1156 = bsl_r(v1147, v1155, splat(0u32 as u32));
																				v1157 = any(&v1148);
																				if v1157 {
																					v1200 = v1143;
																					v1201 = and_r(v1148, v1200);
																					v1202 = bic_r(v1148, v1200);
																					v1203 = bsl_r(v1201, splat(2u32 as u32), v1149);
																					v1204 = ld_u32(base_on(&v1201, 0u64.wrapping_add((a1 as u64))), ix_on(v1201, v1152), 1);
																					v1205 = bsl_r(v1201, v1204, v1156);
																					v1206 = any(&v1202);
																					if v1206 {
																						'b224: {
																							v1210 = and_r(v74, cne_r(v764, splat(4294967295u32 as u32)));
																							v1213 = and_r(v1210, splat(if ((v1095 == 0u32)) { u32::MAX } else { 0 }));
																							v1214 = and_r(v1202, v1213);
																							v1215 = bic_r(v1202, v1213);
																							v1216 = any(&v1214);
																							if v1216 {
																								v1219 = bsl_r(v1214, splat(65535u32 as u32), v1205);
																								v1222 = v1219;
																								break 'b224;
																							} else {
																								v1222 = v1205;
																								break 'b224;
																							}
																						}
																						v1223 = any(&v1215);
																						if v1223 {
																							v1226 = ceq_r(v764, splat(4294967295u32 as u32));
																							v1227 = bic_r(v1215, v1226);
																							v1230 = orr_r(v929, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1227, v764, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1233 = bsl_r(v1215, orr_r(v1230, splat(v1095.wrapping_shl(16u32 as u32) as u32)), v1222);
																							(v1160, v1161) = (v1203, v1233);
																							break 'b212;
																						} else {
																							(v1160, v1161) = (v1203, v1222);
																							break 'b212;
																						}
																					} else {
																						(v1160, v1161) = (v1203, v1205);
																						break 'b212;
																					}
																				} else {
																					(v1160, v1161) = (v1149, v1156);
																					break 'b212;
																				}
																			} else {
																				(v1160, v1161) = (v1126, splat(0u32 as u32));
																				break 'b212;
																			}
																		}
																		v1162 = ceq_r(v1160, splat(2u32 as u32));
																		v1164 = orr_r(v1162, ceq_r(v1160, splat(4u32 as u32)));
																		v1167 = orr_r(v1164, ceq_r(v1160, splat(5u32 as u32)));
																		v1168 = and_r(v1117, v1167);
																		v1171 = bsl_r(v1168, orr_r(v1096, splat(1u32.wrapping_shl(v1095 as u32) as u32)), v1096);
																		{ let i = words1(v1131); stj_u32(v1117, v1160, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1129, splat(1u32 as u32))));
																		{ let i = words1(v1175); stj_u32(v1117, v1161, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1181 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1129, splat(2u32 as u32))));
																		v1183 = add64(splat64(a1 as u64), cat_w(v1181, R([vdupq_n_u32(0); 1])));
																		v1184 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1181); stj_u32(v1117, (lo::<1, 2>(v1184)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1189 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1129, splat(3u32 as u32))));
																		v1191 = add64(splat64(a1 as u64), cat_w(v1189, R([vdupq_n_u32(0); 1])));
																		v1192 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words1(v1189); stj_u32(v1117, (lo::<1, 2>(shr64(v1192, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1197 = bic_r(v1117, v861);
																		v1198 = any(&v1197);
																		if v1198 {
																			v1236 = v1095.wrapping_add(1u32);
																			(v1094, v1095, v1096) = (v1197, v1236, v1171);
																			continue 'l189;
																		} else {
																			v1099 = v1171;
																			break 'b201;
																		}
																	} else {
																		v1099 = v1096;
																		break 'b201;
																	}
																} else {
																	v1099 = v1096;
																	break 'b201;
																}
															}
															v1102 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v641, splat(7u32 as u32))));
															{ let i = words1(v1102); stj_u32(v867, v1099, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1109 = bsl_r(v867, add_r(v641, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v465))), v641);
															v1111 = ne64(v462, splat64(v77 as u64));
															v1112 = and_r(v867, v1111);
															v1113 = bsl_r(v1112, splat(if false { u32::MAX } else { 0 }), v420);
															(v649, v650, v651, v652, v653, v654) = (v861, v1109, v865, v862, v863, v1113);
															break 'b85;
														}
													} else {
														(v649, v650, v651, v652, v653, v654) = (v861, v641, v865, v862, v863, v420);
														break 'b85;
													}
												} else {
													(v649, v650, v651, v652, v653, v654) = (v686, v641, v687, v690, v419, v420);
													break 'b85;
												}
											}
										} else {
											(v649, v650, v651, v652, v653, v654) = (v640, v641, v642, v418, v419, v420);
											break 'b85;
										}
									}
									v655 = bic_r(v431, v649);
									v656 = any(&v655);
									if v656 {
										v1239 = v413.wrapping_add(1u32);
										(v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v655, v1239, v456, v650, v649, v651, v652, v653, v654);
										continue 'l30;
									} else {
										(v423, v424, v425) = (v649, v650, v651);
										break 'b42;
									}
								} else {
									(v423, v424, v425) = (v416, v415, v417);
									break 'b42;
								}
							} else {
								(v423, v424, v425) = (v416, v415, v417);
								break 'b42;
							}
						}
						v426 = bic_r(v266, v423);
						v427 = any(&v426);
						if v427 {
							'b59: {
								v1242 = and_r(v426, v184);
								v1243 = any(&v1242);
								if v1243 {
									v1247 = add_r(a4, mul_r(splat(4u32 as u32), v424));
									{ let i = words1(v1247); stj_u32(v1242, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1253 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(1u32 as u32))));
									{ let i = words1(v1253); stj_u32(v1242, v124, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1259 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(2u32 as u32))));
									{ let i = words1(v1259); stj_u32(v1242, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1265 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(3u32 as u32))));
									{ let i = words1(v1265); stj_u32(v1242, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1271 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(4u32 as u32))));
									{ let i = words1(v1271); stj_u32(v1242, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1277 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(5u32 as u32))));
									{ let i = words1(v1277); stj_u32(v1242, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1283 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(6u32 as u32))));
									{ let i = words1(v1283); stj_u32(v1242, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1289 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(7u32 as u32))));
									{ let i = words1(v1289); stj_u32(v1242, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
									{ let i = words1(v196); stj_u32(v1242, v1293, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1295 = bsl_r(v1242, splat(0u32 as u32), v425);
									v1296 = orr_r(v423, v1242);
									(v1299, v1300) = (v1296, v1295);
									break 'b59;
								} else {
									(v1299, v1300) = (v423, v425);
									break 'b59;
								}
							}
							v1301 = bic_r(v426, v1299);
							v1302 = any(&v1301);
							if v1302 {
								v1305 = add_r(a4, mul_r(splat(4u32 as u32), v424));
								{ let i = words1(v1305); stj_u32(v1301, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1311 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(1u32 as u32))));
								{ let i = words1(v1311); stj_u32(v1301, v124, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1317 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(2u32 as u32))));
								{ let i = words1(v1317); stj_u32(v1301, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1323 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(3u32 as u32))));
								{ let i = words1(v1323); stj_u32(v1301, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1329 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(4u32 as u32))));
								{ let i = words1(v1329); stj_u32(v1301, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1335 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(5u32 as u32))));
								{ let i = words1(v1335); stj_u32(v1301, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1341 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(6u32 as u32))));
								{ let i = words1(v1341); stj_u32(v1301, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1347, v1348, v1349, v1350, v1351) = (v1301, 0u32, v1300, v1299, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1352 = any(&v1347);
										if v1352 {
											v1361 = clt_r(splat(v1348 as u32), v110);
											v1362 = and_r(v1347, v1361);
											v1363 = any(&v1362);
											if v1363 {
												'b98: {
													v1367 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1362, a0, v71, v72, v109, v109, ((v1348 as i64)));
													v1369 = ceq_r(v1367, splat(4294967295u32 as u32));
													v1370 = and_r(v1362, v1369);
													v1371 = bsl_r(v1370, splat(8u32 as u32), v1349);
													v1372 = orr_r(v1350, v1370);
													v1373 = bic_r(v1362, v1372);
													v1374 = any(&v1373);
													if v1374 {
														'b103: {
															v1377 = cat_w(v1367, R([vdupq_n_u32(0); 1]));
															v1378 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1379 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1373, splat64(a0 as u64), v71, v1377, v1378);
															v1380 = add_r(v424, splat(8u32 as u32));
															v1382 = add_r(v1380, splat(4u32.wrapping_mul(v1348) as u32));
															v1384 = ceq_r(v1379, splat(1u32 as u32));
															v1385 = and_r(v1373, v1384);
															v1386 = bic_r(v1373, v1384);
															v1387 = any(&v1385);
															if v1387 {
																v1396 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1397 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1385, splat64(a1 as u64), a4, v424, v1396);
																v1399 = ceq_r(v1397, splat(4294967295u32 as u32));
																v1400 = and_r(v1385, v1399);
																v1401 = bsl_r(v1400, splat(6u32 as u32), v1371);
																v1402 = orr_r(v1372, v1400);
																v1403 = bic_r(v1385, v1402);
																v1404 = bsl_r(v1403, splat(2u32 as u32), v1379);
																v1407 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1397, splat(1u32 as u32))));
																v1410 = ld_u32(base_on(&v1403, 0u64.wrapping_add((a1 as u64))), ix_on(v1403, v1407), 1);
																v1411 = bsl_r(v1403, v1410, splat(0u32 as u32));
																(v1414, v1415, v1416, v1417) = (v1404, v1401, v1402, v1411);
																break 'b103;
															} else {
																(v1414, v1415, v1416, v1417) = (v1379, v1371, v1372, splat(0u32 as u32));
																break 'b103;
															}
														}
														v1419 = ceq_r(v1414, splat(6u32 as u32));
														v1420 = and_r(v1386, v1419);
														v1421 = bic_r(v1386, v1419);
														v1422 = bsl_r(v1420, splat(6u32 as u32), v1415);
														v1423 = orr_r(v1416, v1420);
														v1425 = ceq_r(v1414, splat(0u32 as u32));
														v1426 = and_r(v1421, v1425);
														v1427 = bsl_r(v1426, splat(8u32 as u32), v1422);
														v1428 = orr_r(v1423, v1426);
														v1429 = bic_r(v1373, v1428);
														v1430 = any(&v1429);
														if v1430 {
															v1434 = bsl_r(v1429, orr_r(v1351, splat(1u32.wrapping_shl(v1348 as u32) as u32)), v1351);
															v1436 = add_r(a4, mul_r(splat(4u32 as u32), v1382));
															{ let i = words1(v1436); stj_u32(v1429, v1414, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1442 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1382, splat(1u32 as u32))));
															{ let i = words1(v1442); stj_u32(v1429, v1417, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1448 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1382, splat(2u32 as u32))));
															v1450 = add64(splat64(a1 as u64), cat_w(v1448, R([vdupq_n_u32(0); 1])));
															v1451 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1448); stj_u32(v1429, (lo::<1, 2>(v1451)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1456 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1382, splat(3u32 as u32))));
															v1458 = add64(splat64(a1 as u64), cat_w(v1456, R([vdupq_n_u32(0); 1])));
															v1459 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words1(v1456); stj_u32(v1429, (lo::<1, 2>(shr64(v1459, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1390, v1391, v1392) = (v1428, v1427, v1434);
															break 'b98;
														} else {
															(v1390, v1391, v1392) = (v1428, v1427, v1351);
															break 'b98;
														}
													} else {
														(v1390, v1391, v1392) = (v1372, v1371, v1351);
														break 'b98;
													}
												}
												v1393 = bic_r(v1362, v1390);
												v1394 = any(&v1393);
												if v1394 {
													v1466 = v1348.wrapping_add(1u32);
													(v1347, v1348, v1349, v1350, v1351) = (v1393, v1466, v1391, v1390, v1392);
													continue 'l68;
												} else {
													(v1354, v1355, v1356) = (v1390, v1392, v1391);
													break 'b79;
												}
											} else {
												(v1354, v1355, v1356) = (v1350, v1351, v1349);
												break 'b79;
											}
										} else {
											(v1354, v1355, v1356) = (v1350, v1351, v1349);
											break 'b79;
										}
									}
									v1357 = bic_r(v1301, v1354);
									v1358 = any(&v1357);
									if v1358 {
										v1471 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(7u32 as u32))));
										{ let i = words1(v1471); stj_u32(v1357, v1355, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1475 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
										{ let i = words1(v196); stj_u32(v1357, v1475, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1477 = bsl_r(v1357, splat(0u32 as u32), v1356);
										v89 = v1477;
										break 'b4;
									} else {
										v89 = v1356;
										break 'b4;
									}
								}
							} else {
								v89 = v1300;
								break 'b4;
							}
						} else {
							v89 = v425;
							break 'b4;
						}
					}
				} else {
					v89 = v264;
					break 'b4;
				}
			}
		} else {
			v89 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v89;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i694b1ec482453e3a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = ie878c4913f4a5bed(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ifc2716fe24ff9889(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6951f81a3737cc38(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

