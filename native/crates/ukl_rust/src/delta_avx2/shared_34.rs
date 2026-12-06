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

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i697cdf3378735689(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v46 > 1u32)) {
					v60 = v46;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v44.wrapping_mul(v60);
			v56 = v61;
			break 'b3;
		}
	}
	return v56;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6980326f0bbfdfc8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
							(v49, v50, v51, v52) = (v37, 0u32, v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(splat(v50 as u32), v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, splat(4u32.wrapping_mul(v50) as u32));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 1]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 1]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 1]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v122 = v50.wrapping_add(1u32);
												(v49, v50, v51, v52) = (v94, v122, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = i7c3336d4a7e17fb3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69e57724c7cd9d12(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v23 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v27);
			v40 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `blob_find`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a2e0413aec5fe57(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v59: R<1>;
	let mut v73: bool;
	let mut v84: bool;
	let mut v75: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v106: u32;
	let mut v129: R<1>;
	'b3: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = fla((cx.fp as u64).wrapping_add(6400), 368);
		v20 = lda_u64(add64(a2, splat64(0u64 as u64)), v4);
		v21 = fla((cx.fp as u64).wrapping_add(37632), 368);
		v22 = fla((cx.fp as u64).wrapping_add(49408), 368);
		v23 = (l64(a0)[first(&v4) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v4, a0, a1);
			v30 = fla((cx.fp as u64).wrapping_add(91136), 368);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v4, 368);
			break 'b3;
		} else {
			i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v4, v23, a1);
			v34 = fla((cx.fp as u64).wrapping_add(91136), 368);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v4, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v4, 368);
	v38 = fla((cx.fp as u64).wrapping_add(37936), 368);
	{ let i = words1(iota(0)); stj_u32(v4, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(37912), 368);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(37896), 368);
	{ let i = words1(iota(0)); stj_u64(v4, v20, |j| (((cx.fp as u64).wrapping_add(37896)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v44 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v4, 368);
	v46 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v4, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v4, 368);
	v49 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v4, v18);
	(v51, v52, v53, v54) = (v4, v49, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v55 = any(&v51);
			if v55 {
				v63 = cne_r(v52, splat(4294967295u32 as u32));
				v64 = and_r(v51, v63);
				v65 = any(&v64);
				if v65 {
					(v70, v71, v72) = (v64, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l10: loop {
						'b15: {
							v73 = any(&v70);
							if v73 {
								'b16: {
									v84 = (v71 < 4u32);
									if v84 {
										v87 = bsl_r(v70, v72, splat(if v84 { u32::MAX } else { 0 }));
										v90 = v87;
										break 'b16;
									} else {
										v90 = splat(if v84 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v91 = v90;
								v92 = and_r(v70, v91);
								v93 = any(&v92);
								if v93 {
									v95 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v92, a0, a1, v52, splat(v71 as u32));
									v99 = lda_u64(add64(a2, splat64((((v71 as u64)).wrapping_mul(8u64)) as u64)), v92);
									v101 = bsl_r(v92, eq64(v95, v99), v72);
									v102 = bic_r(v92, v53);
									v103 = any(&v102);
									if v103 {
										v106 = v71.wrapping_add(1u32);
										(v70, v71, v72) = (v102, v106, v101);
										continue 'l10;
									} else {
										v75 = v101;
										break 'b15;
									}
								} else {
									v75 = v72;
									break 'b15;
								}
							} else {
								v75 = v72;
								break 'b15;
							}
						}
						'b21: {
							v76 = bic_r(v64, v53);
							v78 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
							v79 = and_r(v76, v78);
							v80 = bic_r(v76, v79);
							v81 = bic_r(v80, v53);
							v82 = any(&v81);
							if v82 {
								v109 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v81, a0, a1, v52, splat(4u32 as u32));
								sta_u32(a3, v81, (lo::<1, 2>(v109)));
								v112 = add64(a3, splat64(4u64 as u64));
								v113 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v81, a0, a1, v52, splat(5u32 as u32));
								sta_u32(v112, v81, (lo::<1, 2>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v81, a0, a1, v52, splat(6u32 as u32));
								sta_u32(v116, v81, (lo::<1, 2>(v117)));
								v120 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v54);
								v121 = orr_r(v53, v81);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v53, v54);
								break 'b21;
							}
						}
						v126 = bic_r(v64, v124);
						v127 = any(&v126);
						if v127 {
							v129 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v126, v18);
							(v51, v52, v53, v54) = (v126, v129, v124, v125);
							continue 'l4;
						} else {
							(v57, v58) = (v124, v125);
							break 'b9;
						}
					}
				} else {
					(v57, v58) = (v53, v54);
					break 'b9;
				}
			} else {
				(v57, v58) = (v53, v54);
				break 'b9;
			}
		}
		v59 = bic_r(v4, v57);
		return bsl_r(v59, splat(if false { u32::MAX } else { 0 }), v58);
	}
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a41da9e0e089904(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<1>;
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
		v10 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a8760dbbd14004e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i95b46e2a3a61deff(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aa8135b45d5cabe(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6abcb4e8029b0821(cx: Cx) {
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
	i330cd695d68228bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sketch`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b2a09d692110a52(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	ia135c289e1a7dd6b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `po_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b36764e953ef471(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: u64;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v178: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v305: bool;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v307: R<1>;
	let mut v223: u32;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v224: bool;
	let mut v344: u32;
	let mut v347: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v352: R<1>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
		v32 = 0u32;
		v43 = lda_u32(add64(a1, splat64(488u64 as u64)), v8);
		v48 = lda_u32(add64(a1, cat_w(add_r(v43, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v8);
		v50 = add_r(splat(336u32 as u32), mul_r(splat(3240u32 as u32), a5));
		v54 = lda_u32(add64(a1, cat_w(add_r(v48, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
		v58 = lda_u32(add64(a1, cat_w(add_r(v48, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
		v62 = lda_u32(add64(a1, cat_w(add_r(v48, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
		v66 = lda_u32(add64(a1, cat_w(add_r(v48, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
		v69 = add64(a2, cat_w(add_r(v50, splat(416u32 as u32)), R([vdupq_n_u32(0); 1])));
		v70 = lda_u32(v69, v8);
		sta_u32(v69, v8, splat(0u32 as u32));
		v72 = ceq_r(v58, splat(0u32 as u32));
		v73 = v72;
		v74 = bic_r(v8, v73);
		v80 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v62)), splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
		v83 = orr_r(v72, cne_r(v80, splat(0u32 as u32)));
		v84 = and_r(v8, v83);
		v85 = any(&v84);
		if v85 {
			sta_u32(add64(a2, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v84, splat(0u32 as u32));
			v93 = v84;
			break 'b3;
		} else {
			v93 = v25;
			break 'b3;
		}
	}
	v94 = bic_r(v8, v93);
	v95 = any(&v94);
	if v95 {
		'b8: {
			v97 = fla((cx.fp as u64).wrapping_add(10240), 64);
			v98 = fla((cx.fp as u64).wrapping_add(12288), 64);
			v99 = (l64(a0)[first(&v94) & 7] as u64);
			v101 = eq64(a0, splat64(v99 as u64));
			v102 = bic_r(v94, v101);
			v103 = (l64(a1)[first(&v94) & 7] as u64);
			v105 = eq64(a1, splat64(v103 as u64));
			v106 = bic_r(v94, v105);
			v107 = orr_r(v102, v106);
			v108 = (l64(a3)[first(&v94) & 7] as u64);
			v110 = eq64(a3, splat64(v108 as u64));
			v111 = bic_r(v94, v110);
			v112 = orr_r(v107, v111);
			v113 = (l64(a2)[first(&v94) & 7] as u64);
			v115 = eq64(a2, splat64(v113 as u64));
			v116 = bic_r(v94, v115);
			v117 = orr_r(v112, v116);
			v118 = any(&v117);
			if v118 {
				ife37001d810caf67(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a0, a1, a3, a2, a5, v48);
				v122 = fla((cx.fp as u64).wrapping_add(33280), 64);
				cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(33280), &v94, 64);
				break 'b8;
			} else {
				i14180c907d3df474(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, splat64(v99 as u64), v103, v108, v113, a5, v48);
				v126 = fla((cx.fp as u64).wrapping_add(33280), 64);
				cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(33280), &v94, 64);
				break 'b8;
			}
		}
		'b11: {
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v94, 64);
			v131 = ceq_r(v54, splat(4294967295u32 as u32));
			v132 = bic_r(v94, v131);
			v135 = bsl_w(v132, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v54, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v139 = lda_u32(add64(a2, cat_w(add_r(v50, splat(420u32 as u32)), R([vdupq_n_u32(0); 1]))), v94);
			v140 = cat_w(v139, R([vdupq_n_u32(0); 1]));
			v142 = eq64(v140, splat64(0u64 as u64));
			v143 = and_r(v94, v142);
			v144 = bsl_w(v143, splat64(1u64 as u64), v140);
			v145 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words1(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v147 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words1(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v149 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words1(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v151 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words1(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v153 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v155 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v157 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v159 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v161 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v163 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v165 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v167 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let i = words1(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				i2fde8f3200ba4c33(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a2, v50, a6, a5);
				v178 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v173 = i177c7c1283ec6ceb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a0, v97, v135, splat(0u32 as u32), v147, v161, a2, false, v155);
					v174 = v173;
					v175 = and_r(v94, v174);
					v176 = any(&v175);
					if v176 {
						v206 = i177c7c1283ec6ceb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v175, a0, v97, v135, splat(1u32 as u32), v149, v163, a2, false, v157);
						v207 = bsl_r(v175, v206, v173);
						v210 = v207;
						break 'b15;
					} else {
						v210 = v173;
						break 'b15;
					}
				}
				'b23: {
					v211 = ceq_r(v173, R([vdupq_n_u32(0); 1]));
					v214 = orr_r(v211, ceq_r(v210, R([vdupq_n_u32(0); 1])));
					v215 = and_r(v94, v214);
					v216 = bic_r(v94, v214);
					v217 = any(&v215);
					if v217 {
						i2b07ebcb94c5ea80(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v215, a2, v50);
						{ let i = words1(iota(0)); stj_u64(v215, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v223 = 3u32;
						break 'b23;
					} else {
						v223 = v32;
						break 'b23;
					}
				}
				v224 = any(&v216);
				if v224 {
					'b33: {
						v226 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(8 * r))));
						v227 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v228 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(8 * r))));
						v229 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v230 = clt_r(v226, v228);
						v231 = ceq_r(v226, v228);
						v235 = orr_r(v230, and_r(v231, lt64(v227, v229)));
						v236 = bic_r(v216, v235);
						v237 = bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32));
						v238 = and_r(v216, v235);
						v239 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v240 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v241 = bsl_w(v236, v240, v239);
						v242 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(8 * r))));
						v243 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(8 * r))));
						v244 = bsl_r(v236, v243, v242);
						v246 = bsl_r(v216, bsl_r(v236, splat(1u32 as u32), splat(2u32 as u32)), splat(v223 as u32));
						v247 = ceq_r(v70, splat(2u32 as u32));
						v248 = v247;
						v249 = bic_r(v216, v248);
						v250 = any(&v249);
						if v250 {
							v253 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v255 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v249, shr64(v253, (16u64 as u32) % 64), v144);
							v257 = bsl_r(v249, ge64(v255, splat64(250u64 as u64)), v247);
							v260 = v257;
							break 'b33;
						} else {
							v260 = v247;
							break 'b33;
						}
					}
					'b36: {
						v261 = v260;
						v262 = and_r(v216, v261);
						v263 = any(&v262);
						if v263 {
							v267 = i666f6d17f12975bd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v262, a0, v97, v135, a4, add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), a2);
							v268 = bsl_r(v262, v267, v260);
							v271 = v268;
							break 'b36;
						} else {
							v271 = v260;
							break 'b36;
						}
					}
					'b39: {
						v272 = v271;
						v273 = and_r(v216, v272);
						v274 = any(&v273);
						if v274 {
							v276 = i177c7c1283ec6ceb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v273, a0, v97, v135, splat(2u32 as u32), v151, v165, a2, false, v159);
							v277 = bsl_r(v273, v276, v271);
							v280 = v277;
							break 'b39;
						} else {
							v280 = v271;
							break 'b39;
						}
					}
					'b42: {
						v281 = v280;
						v282 = and_r(v216, v281);
						v283 = any(&v282);
						if v283 {
							v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(8 * r))));
							v286 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
							v287 = clt_r(v285, v244);
							v288 = ceq_r(v285, v244);
							v292 = bsl_r(v282, orr_r(v287, and_r(v288, lt64(v286, v241))), v280);
							v295 = v292;
							break 'b42;
						} else {
							v295 = v280;
							break 'b42;
						}
					}
					v296 = v295;
					v297 = and_r(v216, v296);
					v298 = bsl_r(v297, splat(2u32 as u32), v237);
					v299 = bsl_r(v297, splat(5u32 as u32), v246);
					v300 = i177c7c1283ec6ceb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v216, a0, v97, v135, v298, v145, v167, a2, true, v153);
					v178 = v299;
					break 'b11;
				} else {
					v178 = splat(v223 as u32);
					break 'b11;
				}
			}
		}
		v181 = add64(a2, cat_w(add_r(v50, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
		v182 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		sta_u64(v181, v94, shr64(v182, (16u64 as u32) % 64));
		v187 = add64(a2, cat_w(add_r(v50, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v188 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		sta_u64(v187, v94, shr64(v188, (16u64 as u32) % 64));
		v193 = add64(a2, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v193, v94, v178);
		v197 = add64(a2, cat_w(add_r(v50, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
		v198 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(8 * r))));
		sta_u32(v197, v94, v198);
		v202 = add64(a1, cat_w(add_r(v48, splat(44u32 as u32)), R([vdupq_n_u32(0); 1])));
		v203 = lda_u32(v202, v94);
		v204 = add_r(v48, splat(48u32 as u32));
		(v302, v303, v304) = (v94, 0u32, v204);
		'l14: loop {
			'b22: {
				v305 = any(&v302);
				if v305 {
					v324 = lda_u32(add64(a1, cat_w(add_r(v48, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v302);
					v326 = clt_r(splat(v303 as u32), v324);
					v327 = and_r(v302, v326);
					v328 = any(&v327);
					if v328 {
						v334 = lda_u32(add64(a1, cat_w(add_r(v304, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v327);
						v339 = bsl_r(v327, add_r(v304, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v334)))), v304);
						v340 = bic_r(v327, v93);
						v341 = any(&v340);
						if v341 {
							v344 = v303.wrapping_add(1u32);
							(v302, v303, v304) = (v340, v344, v339);
							continue 'l14;
						} else {
							v307 = v339;
							break 'b22;
						}
					} else {
						v307 = v304;
						break 'b22;
					}
				} else {
					v307 = v304;
					break 'b22;
				}
			}
			'b30: {
				v310 = add64(a1, cat_w(add_r(v307, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
				v311 = lda_u32(v310, v94);
				v312 = and_r(v311, splat(16777216u32 as u32));
				v313 = add_r(v50, splat(24u32 as u32));
				v314 = add_r(v50, splat(1704u32 as u32));
				v315 = i5902ac3cbc4ae818(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a0, a1, v62, v66, v48, a2, v313, v314, true);
				v317 = cne_r(v315, splat(0u32 as u32));
				v318 = and_r(v94, v317);
				v319 = any(&v318);
				if v319 {
					v347 = i5902ac3cbc4ae818(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v318, a0, a1, v62, v66, v48, a2, v313, v314, false);
					sta_u32(v193, v318, splat(3u32 as u32));
					break 'b30;
				} else {
					break 'b30;
				}
			}
			sta_u32(v202, v94, v203);
			v352 = lda_u32(v310, v94);
			sta_u32(v310, v94, orr_r(v352, v312));
			return ;
		}
	} else {
		return ;
	}
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5a004c2a0ca7d2(cx: Cx) {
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
	id50b849180f38af0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7275070fe00267(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = if29691db99f53473(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b8eb1bbec1e9472(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be12497e021f021(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ic86963c1a38c1215(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be49fed2c986336(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (cx.fp as u64).wrapping_add(7424);
	v13 = (cx.fp as u64).wrapping_add(14336);
	i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
	v15 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v24);
	v26 = (cx.fp as u64).wrapping_add(23296);
	i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v25, v21);
	v28 = (cx.fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v31);
	v33 = if5cd148277cb0246(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v35);
	v38 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v40 = id96895c0de72612a(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c10375c1052d331(cx: Cx) {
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
	ia2a352aa61a95401(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1ccd8afc557e80(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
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
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1e89099c46e580(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(268u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 1]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(284u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c3a6102de66210b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = id97c161b2936e8f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

