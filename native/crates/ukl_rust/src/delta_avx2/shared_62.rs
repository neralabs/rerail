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
pub(super) unsafe fn id86009a0e02e102b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
										v305 = i65402ad81c864bd6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, bsl_r(v303, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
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
							v370 = i66fd6799a904be20(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v369, a30, a31, a27);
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
													i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v435, a30, a31, a27);
													v438 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v232, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v232, 8);
													v441 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v442 = fla((cx.fp as u64).wrapping_add(27392), 8);
													i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v232, v428, a30, a31, a27);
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
															v509 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v505.0[r], v502.0[r])));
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

/// `po_added`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8ae96e5d06482a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v2 = k;
		v10 = lda_u64(a0, v2);
		v11 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v10, 65536u64);
		v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v2);
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = lda_u64(add64(a0, splat64(32u64 as u64)), v2);
	v47 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8bde582a3fc7046(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8c7105bfda05391(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v66: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v68: R<1>;
	let mut v93: u32;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, 0u32, v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
						v75 = clt_r(splat(v62 as u32), v73);
						v76 = and_r(v61, v75);
						v77 = any(&v76);
						if v77 {
							v80 = i9e0bb447c87cf313(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2, a3, a4, a5, a6, a7, a8, v62);
							v81 = v80;
							v85 = bsl_r(v76, mul_r(eor_r(v63, (lo::<1, 2>(v81))), splat(2246822519u32 as u32)), v63);
							v90 = bsl_r(v76, mul_r(eor_r(v85, (lo::<1, 2>(shr64(v81, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v77 {
								v93 = v62.wrapping_add(1u32);
								(v61, v62, v63) = (v76, v93, v90);
								continue 'l3;
							} else {
								v66 = v90;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i2eedd4600b996e85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9178aa60f948b4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = ib14e5df9c96c8408(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id966a05d34ff2ff2(cx: Cx) {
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
	i6be12497e021f021(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `tr_spec`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id96895c0de72612a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: bool;
	let mut v36: u32;
	let mut v49: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v112: u32;
	let mut v91: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v129: bool;
	let mut v145: u32;
	let mut v506: u32;
	let mut v516: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v527: u32;
	let mut v152: u32;
	let mut v216: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v159: u32;
	let mut v160: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v537: u32;
	let mut v545: u32;
	let mut v197: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v171: u32;
	let mut v229: u32;
	let mut v169: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v230: bool;
	let mut v176: u32;
	let mut v227: u32;
	let mut v257: bool;
	let mut v254: bool;
	let mut v238: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v247: u32;
	let mut v248: u32;
	let mut v249: bool;
	let mut v308: bool;
	let mut v302: u8;
	let mut v303: u32;
	let mut v305: bool;
	let mut v267: bool;
	let mut v268: u32;
	let mut v274: u8;
	let mut v276: bool;
	let mut v277: u32;
	let mut v322: bool;
	let mut v320: bool;
	let mut v326: bool;
	let mut v329: bool;
	let mut v279: u32;
	let mut v283: bool;
	let mut v310: u32;
	let mut v311: bool;
	let mut v286: bool;
	let mut v289: bool;
	let mut v313: u32;
	let mut v316: u32;
	let mut v318: bool;
	let mut v336: u32;
	let mut v338: bool;
	let mut v341: bool;
	let mut v429: bool;
	let mut v353: bool;
	let mut v350: bool;
	let mut v437: u32;
	let mut v445: u32;
	let mut v356: bool;
	let mut v359: bool;
	let mut v392: bool;
	let mut v455: u32;
	let mut v456: u32;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: bool;
	let mut v402: u8;
	let mut v403: u32;
	let mut v405: bool;
	let mut v408: u32;
	let mut v468: u32;
	let mut v495: u64;
	let mut v363: bool;
	let mut v364: u32;
	let mut v371: u8;
	let mut v373: bool;
	let mut v374: u32;
	let mut v411: bool;
	let mut v474: u64;
	let mut v477: u32;
	let mut v502: u32;
	let mut v415: bool;
	let mut v418: bool;
	let mut v480: u32;
	let mut v376: u32;
	let mut v380: bool;
	let mut v383: bool;
	let mut v386: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v26 = 0u32;
	'l1: loop {
		'b6: {
			v27 = (v26 as u64);
			v28 = a3.wrapping_add(v27);
			v30 = (((a0.wrapping_add(v27) as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v30);
			v32 = any(&v6);
			if v32 {
				v36 = v26.wrapping_add(4u32);
				if v32 {
					if ((v36 < 128u32)) {
						v26 = v36;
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
		'b11: {
			if ((a2 == 0u32)) {
				v49 = true;
				break 'b11;
			} else {
				'b15: {
					v46 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v46)) {
						(v51, v52) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v54 = 64u32.wrapping_add(v51.wrapping_mul(16u32));
								v57 = (((a0.wrapping_add(((v54 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v57 & 1u32)) != 0u32)) {
									v65 = v52;
									break 'b20;
								} else {
									v69 = 0u32;
									'l21: loop {
										'b33: {
											v74 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v69) as u64)));
											v78 = (((a0.wrapping_add(((v54.wrapping_add(v69) as u64))) as u64)) as *const u32).read_unaligned();
											(((v74 as u64)) as *mut u32).write_unaligned(v78);
											if v32 {
												v83 = v69.wrapping_add(4u32);
												if v32 {
													if ((v83 < 16u32)) {
														v69 = v83;
														continue 'l21;
													} else {
														break 'b33;
													}
												} else {
													break 'b33;
												}
											} else {
												break 'b33;
											}
										}
										v81 = v52.wrapping_add(1u32);
										v65 = v81;
										break 'b20;
									}
								}
							}
							if v32 {
								v91 = v51.wrapping_add(1u32);
								if v32 {
									if ((v91 < v46)) {
										(v51, v52) = (v91, v65);
										continue 'l14;
									} else {
										v61 = v65;
										break 'b15;
									}
								} else {
									v61 = v65;
									break 'b15;
								}
							} else {
								v61 = v65;
								break 'b15;
							}
						}
					} else {
						v61 = 0u32;
						break 'b15;
					}
				}
				if v32 {
					'b28: {
						v100 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v102 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v104 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v106 != 0u32)) {
							v112 = 1u32;
							break 'b28;
						} else {
							v112 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v32 {
							(v114, v115, v116) = (16u32, v61, true);
							'l40: loop {
								'b47: {
									if v32 {
										(v123, v124, v125, v126, v127, v128) = (v6, v12, 0u32, 0u32, v115, v116);
										'l46: loop {
											'b59: {
												v129 = any(&v123);
												if v129 {
													if ((0u32 < v102)) {
														(v136, v137) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v139 = v100.wrapping_add(8u32.wrapping_mul(v136));
																v142 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v142 != a2)) {
																	v152 = v137;
																	break 'b77;
																} else {
																	if v129 {
																		'b101: {
																			v159 = (((a1.wrapping_add(((v139.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v160 = v159.wrapping_shr(16u32 as u32);
																			if v129 {
																				(v165, v166) = (0u32, 0u32);
																				'l100: loop {
																					v169 = v166.wrapping_add(((v160.wrapping_shr(v165 as u32) & 1u32)));
																					if v129 {
																						v176 = v165.wrapping_add(1u32);
																						if v129 {
																							if ((v176 < 32u32)) {
																								(v165, v166) = (v176, v169);
																								continue 'l100;
																							} else {
																								v171 = v169;
																								break 'b101;
																							}
																						} else {
																							v171 = v169;
																							break 'b101;
																						}
																					} else {
																						v171 = v169;
																						break 'b101;
																					}
																				}
																			} else {
																				v171 = 0u32;
																				break 'b101;
																			}
																		}
																		if ((v171 == v114)) {
																			'b129: {
																				if ((v125 == 0u32)) {
																					break 'b129;
																				} else {
																					if ((v160 > v126)) {
																						break 'b129;
																					} else {
																						v152 = v137;
																						break 'b77;
																					}
																				}
																			}
																			if ((v137 == 4294967295u32)) {
																				v152 = v160;
																				break 'b77;
																			} else {
																				if ((v160 < v137)) {
																					v152 = v160;
																					break 'b77;
																				} else {
																					v152 = v137;
																					break 'b77;
																				}
																			}
																		} else {
																			v152 = v137;
																			break 'b77;
																		}
																	} else {
																		v152 = v137;
																		break 'b77;
																	}
																}
															}
															if v129 {
																v197 = v136.wrapping_add(1u32);
																if v129 {
																	if ((v197 < v102)) {
																		(v136, v137) = (v197, v152);
																		continue 'l63;
																	} else {
																		v145 = v152;
																		break 'b59;
																	}
																} else {
																	v145 = v152;
																	break 'b59;
																}
															} else {
																v145 = v152;
																break 'b59;
															}
														}
													} else {
														v145 = 4294967295u32;
														break 'b59;
													}
												} else {
													v145 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v129 {
													if ((v145 == 4294967295u32)) {
														v216 = orr_r(v124, v123);
														(v208, v209, v210, v211, v212) = (v216, v125, v126, v127, v128);
														break 'b74;
													} else {
														if v129 {
															'b104: {
																v219 = if any(&v123) { 1u32 } else { v125 };
																v220 = if any(&v123) { v145 } else { v126 };
																if v129 {
																	if ((0u32.wrapping_add(v112) < v104)) {
																		(v223, v224) = (0u32, v112);
																		'l115: loop {
																			v227 = v224.wrapping_add(((v145.wrapping_shr(v223 as u32) & 1u32)));
																			if v129 {
																				v238 = v223.wrapping_add(1u32);
																				if v129 {
																					if ((v238.wrapping_add(v112) < v104)) {
																						(v223, v224) = (v238, v227);
																						continue 'l115;
																					} else {
																						v229 = v227;
																						break 'b104;
																					}
																				} else {
																					v229 = v227;
																					break 'b104;
																				}
																			} else {
																				v229 = v227;
																				break 'b104;
																			}
																		}
																	} else {
																		v229 = v112;
																		break 'b104;
																	}
																} else {
																	v229 = v112;
																	break 'b104;
																}
															}
															'b126: {
																v230 = (v229 <= v104);
																if v129 {
																	'b134: {
																		v257 = (0u32.wrapping_add(v112) < v104);
																		if v257 {
																			v260 = if any(&v123) { v230 } else { v257 };
																			v263 = v260;
																			break 'b134;
																		} else {
																			v263 = v257;
																			break 'b134;
																		}
																	}
																	if v263 {
																		(v247, v248, v249) = (0u32, 0u32, v230);
																		'l147: loop {
																			'b155: {
																				if ((((v145.wrapping_shr(v247 as u32) & 1u32)) == 0u32)) {
																					(v267, v268) = (v249, v248);
																					break 'b155;
																				} else {
																					v274 = (((a3.wrapping_add(((48u32.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
																					v276 = (((v274 as u32)) == v247);
																					v277 = v248.wrapping_add(1u32);
																					(v267, v268) = (v276, v277);
																					break 'b155;
																				}
																			}
																			if v129 {
																				v279 = v247.wrapping_add(1u32);
																				if v129 {
																					'b175: {
																						v283 = (v279.wrapping_add(v112) < v104);
																						if v283 {
																							v286 = if any(&v123) { v267 } else { v283 };
																							v289 = v286;
																							break 'b175;
																						} else {
																							v289 = v283;
																							break 'b175;
																						}
																					}
																					if v289 {
																						(v247, v248, v249) = (v279, v268, v267);
																						continue 'l147;
																					} else {
																						v254 = v267;
																						break 'b126;
																					}
																				} else {
																					v254 = v267;
																					break 'b126;
																				}
																			} else {
																				v254 = v267;
																				break 'b126;
																			}
																		}
																	} else {
																		v254 = v230;
																		break 'b126;
																	}
																} else {
																	v254 = v230;
																	break 'b126;
																}
															}
															if v129 {
																'b150: {
																	if v254 {
																		if ((v112 != 0u32)) {
																			v302 = (((a3.wrapping_add(((48u32.wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v303 = (v302 as u32);
																			v305 = (v303 == v104.wrapping_sub(1u32));
																			v308 = v305;
																			break 'b150;
																		} else {
																			v308 = v254;
																			break 'b150;
																		}
																	} else {
																		v308 = v254;
																		break 'b150;
																	}
																}
																'b158: {
																	if v129 {
																		'b161: {
																			v322 = (0u32 < v127);
																			if v322 {
																				v326 = if any(&v123) { ((!v308)) } else { v322 };
																				v329 = v326;
																				break 'b161;
																			} else {
																				v329 = v322;
																				break 'b161;
																			}
																		}
																		if v329 {
																			(v310, v311) = (0u32, v308);
																			'l172: loop {
																				'b182: {
																					v313 = 64u32.wrapping_add(v310.wrapping_mul(16u32));
																					v316 = (((a3.wrapping_add(((v313 as u64))) as u64)) as *const u32).read_unaligned();
																					v318 = (((v316 & 1u32)) != 0u32);
																					if v318 {
																						v336 = (((a3.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v338 = if any(&v123) { ((v336 >= v229)) } else { v318 };
																						v341 = v338;
																						break 'b182;
																					} else {
																						v341 = v318;
																						break 'b182;
																					}
																				}
																				'b192: {
																					if v129 {
																						'b195: {
																							v353 = (0u32.wrapping_add(v112) < v104);
																							if v353 {
																								v356 = if any(&v123) { v341 } else { v353 };
																								v359 = v356;
																								break 'b195;
																							} else {
																								v359 = v353;
																								break 'b195;
																							}
																						}
																						if v359 {
																							(v343, v344, v345) = (0u32, 0u32, v341);
																							'l209: loop {
																								'b226: {
																									if ((((v145.wrapping_shr(v343 as u32) & 1u32)) == 0u32)) {
																										(v363, v364) = (v345, v344);
																										break 'b226;
																									} else {
																										v371 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v344) as u64))) as u64)) as *const u8).read_unaligned();
																										v373 = (((v371 as u32)) == v343);
																										v374 = v344.wrapping_add(1u32);
																										(v363, v364) = (v373, v374);
																										break 'b226;
																									}
																								}
																								if v129 {
																									v376 = v343.wrapping_add(1u32);
																									if v129 {
																										'b244: {
																											v380 = (v376.wrapping_add(v112) < v104);
																											if v380 {
																												v383 = if any(&v123) { v363 } else { v380 };
																												v386 = v383;
																												break 'b244;
																											} else {
																												v386 = v380;
																												break 'b244;
																											}
																										}
																										if v386 {
																											(v343, v344, v345) = (v376, v364, v363);
																											continue 'l209;
																										} else {
																											v350 = v363;
																											break 'b192;
																										}
																									} else {
																										v350 = v363;
																										break 'b192;
																									}
																								} else {
																									v350 = v363;
																									break 'b192;
																								}
																							}
																						} else {
																							v350 = v341;
																							break 'b192;
																						}
																					} else {
																						v350 = v341;
																						break 'b192;
																					}
																				}
																				'b205: {
																					if v129 {
																						if v350 {
																							if ((v112 != 0u32)) {
																								v402 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v403 = (v402 as u32);
																								v405 = (v403 == v104.wrapping_sub(1u32));
																								v392 = v405;
																								break 'b205;
																							} else {
																								v392 = v350;
																								break 'b205;
																							}
																						} else {
																							v392 = v350;
																							break 'b205;
																						}
																					} else {
																						v392 = v311;
																						break 'b205;
																					}
																				}
																				if v129 {
																					v408 = v310.wrapping_add(1u32);
																					if v129 {
																						'b233: {
																							v411 = (v408 < v127);
																							if v411 {
																								v415 = if any(&v123) { ((!v392)) } else { v411 };
																								v418 = v415;
																								break 'b233;
																							} else {
																								v418 = v411;
																								break 'b233;
																							}
																						}
																						if v418 {
																							(v310, v311) = (v408, v392);
																							continue 'l172;
																						} else {
																							v320 = v392;
																							break 'b158;
																						}
																					} else {
																						v320 = v392;
																						break 'b158;
																					}
																				} else {
																					v320 = v392;
																					break 'b158;
																				}
																			}
																		} else {
																			v320 = v308;
																			break 'b158;
																		}
																	} else {
																		v320 = v308;
																		break 'b158;
																	}
																}
																if v129 {
																	if v320 {
																		(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																		break 'b74;
																	} else {
																		if v129 {
																			'b183: {
																				if ((v127 == 4u32)) {
																					break 'b183;
																				} else {
																					if ((v229 > 8u32)) {
																						break 'b183;
																					} else {
																						if v129 {
																							'b200: {
																								v437 = 64u32.wrapping_add(v127.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v437 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v437.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v229);
																								v445 = v437.wrapping_add(8u32);
																								(((a3.wrapping_add(((v445 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v437.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v129 {
																									if ((0u32.wrapping_add(v112) < v104)) {
																										(v455, v456) = (0u32, 0u32);
																										'l206: loop {
																											'b222: {
																												if ((((v145.wrapping_shr(v455 as u32) & 1u32)) == 0u32)) {
																													v468 = v456;
																													break 'b222;
																												} else {
																													if v129 {
																														v474 = a3.wrapping_add(((v445.wrapping_add(v456) as u64)));
																														(((v474 as u64)) as *mut u8).write_unaligned(((v455 as u8)));
																														v477 = v456.wrapping_add(1u32);
																														v468 = v477;
																														break 'b222;
																													} else {
																														v468 = v456;
																														break 'b222;
																													}
																												}
																											}
																											if v129 {
																												v480 = v455.wrapping_add(1u32);
																												if v129 {
																													if ((v480.wrapping_add(v112) < v104)) {
																														(v455, v456) = (v480, v468);
																														continue 'l206;
																													} else {
																														break 'b200;
																													}
																												} else {
																													break 'b200;
																												}
																											} else {
																												break 'b200;
																											}
																										}
																									} else {
																										break 'b200;
																									}
																								} else {
																									break 'b200;
																								}
																							}
																							if v129 {
																								'b225: {
																									if ((v112 != 0u32)) {
																										v495 = a3.wrapping_add(((v445.wrapping_add(v229).wrapping_sub(1u32) as u64)));
																										(((v495 as u64)) as *mut u8).write_unaligned(((v104.wrapping_sub(1u32) as u8)));
																										break 'b225;
																									} else {
																										break 'b225;
																									}
																								}
																								v502 = if any(&v123) { v127.wrapping_add(1u32) } else { v127 };
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v502, v128);
																								break 'b74;
																							} else {
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																								break 'b74;
																							}
																						} else {
																							(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																							break 'b74;
																						}
																					}
																				}
																			}
																			v429 = if any(&v123) { false } else { v128 };
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v429);
																			break 'b74;
																		} else {
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																			break 'b74;
																		}
																	}
																} else {
																	(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																	break 'b74;
																}
															} else {
																(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																break 'b74;
															}
														} else {
															(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
															break 'b74;
														}
													}
												} else {
													(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
													break 'b74;
												}
											}
											v213 = bic_r(v123, v208);
											v214 = any(&v213);
											if v214 {
												(v123, v124, v125, v126, v127, v128) = (v213, v208, v209, v210, v211, v212);
												continue 'l46;
											} else {
												(v131, v132) = (v211, v212);
												break 'b47;
											}
										}
									} else {
										(v131, v132) = (v115, v116);
										break 'b47;
									}
								}
								if v32 {
									v506 = v114.wrapping_sub(1u32);
									if v32 {
										if ((v506 >= 1u32)) {
											(v114, v115, v116) = (v506, v131, v132);
											continue 'l40;
										} else {
											(v118, v119) = (v131, v132);
											break 'b41;
										}
									} else {
										(v118, v119) = (v131, v132);
										break 'b41;
									}
								} else {
									(v118, v119) = (v131, v132);
									break 'b41;
								}
							}
						} else {
							(v118, v119) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b56: {
							if v32 {
								if ((v118 < 4u32)) {
									v516 = v118;
									'l62: loop {
										'b76: {
											if v32 {
												v527 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v516.wrapping_mul(16u32)).wrapping_add(v527) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v537 = v527.wrapping_add(4u32);
														if v32 {
															if ((v537 < 16u32)) {
																v527 = v537;
																continue 'l75;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
											} else {
												break 'b76;
											}
										}
										if v32 {
											v545 = v516.wrapping_add(1u32);
											if v32 {
												if ((v545 < 4u32)) {
													v516 = v545;
													continue 'l62;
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
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v118);
						v49 = v119;
						break 'b11;
					} else {
						v49 = v23;
						break 'b11;
					}
				} else {
					v49 = v23;
					break 'b11;
				}
			}
		}
		return v49;
	}
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id97c161b2936e8f5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v12 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = lda_u32(add64(a0, cat_w(v13, R([vdupq_n_u32(0); 1]))), v1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = ia2f634df7ffb922d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id97fe964dedbe2ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					v143 = splat(if v139 { u32::MAX } else { 0 });
					v144 = bic_r(v121, v143);
					v146 = (words1(bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32)))[first(&v121) & 7] as u32);
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					v150 = splat(if ((!v139)) { u32::MAX } else { 0 });
					v151 = and_r(v121, v150);
					v152 = any(&v151);
					if v152 {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9cf0f361e21ea3f(cx: Cx) {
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
	ia4d98ea20b5cf00a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e00a36d1ab61b1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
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
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (cx.fp as u64).wrapping_add(25600);
				ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v12);
				v56 = (cx.fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (cx.fp as u64).wrapping_add(32512);
				ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e56809911db72b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida04b910a3fe404a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v8: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<1>;
	let mut v132: R<2>;
	let mut v134: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words1(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((cx.fp as u64).wrapping_add(22016), 36);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					{ let i = words1(iota(0)); stj_u32(v8, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22016).wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								if412816308463c02(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v161, v120, (lo::<1, 2>(v169)), v132);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v181 = ld_u32(((cx.fp as u64).wrapping_add(22016).wrapping_add((v179 as u64))) as *const u8, iota(0), 36);
							v182 = i65402ad81c864bd6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
									continue 'l30;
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
			}
		}
	}
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida0a737b3dd82391(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida216bef1fc59db5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i1a0a0d277da17bd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida6b550754b4eaf4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((cx.fp as u64).wrapping_add(13568), 24);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i594a332655507a79(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a4);
			v25 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			icd8e55e5d077a4f5(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v18, a4);
			v29 = fla((cx.fp as u64).wrapping_add(19968), 24);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v37 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v43 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v44 = fla((cx.fp as u64).wrapping_add(14336), 48);
	zrob((cx.fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ic4bc3750899c7868(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a0, a1, v33);
	{ let i = words1(iota(0)); stj_u64(v1, v46, |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v48 = fla((cx.fp as u64).wrapping_add(14344), 48);
	v49 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v35);
	v50 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, a1, a2, v33);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v49, v50), |j| (((cx.fp as u64).wrapping_add(14344)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v54 = fla((cx.fp as u64).wrapping_add(14352), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14352)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(14360), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v41, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14360)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v60 = fla((cx.fp as u64).wrapping_add(14368), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v37, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14368)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v63 = fla((cx.fp as u64).wrapping_add(14376), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v43, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14376)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<1, 2>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v74 = ld_u64(((cx.fp as u64).wrapping_add(14336).wrapping_add((v72 as u64))) as *const u8, iota(0), 48);
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = i6c3a6102de66210b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a3, v75, a4, v67, v74);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida8224e1767e802b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v161: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: R<1>;
	let mut v185: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(29696)) as *mut u32).add(8 * r), v.0[r], v104.0[r]); } }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v119 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v120 = ie8addb8832ae3020(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(36864);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(31232), 152);
				zrob((cx.fp as u64).wrapping_add(31232), &v104, 152);
				zro(at((cx.fp as u64).wrapping_add(31232), iota(0), 152), &v104, 36);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(31268), 152);
				zro(at((cx.fp as u64).wrapping_add(31268), iota(0), 152), &v104, 36);
				{ let i = words1(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31268)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(31304), 152);
				zro(at((cx.fp as u64).wrapping_add(31304), iota(0), 152), &v104, 72);
				{ let i = words1(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(31304)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(31376), 152);
				{ let i = words1(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(31376)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(31380), 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(31380)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = 436u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32)));
						v165 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words1(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v177);
						{ let i = words1(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v105 {
							v185 = v154.wrapping_add(1u32);
							if v105 {
								if ((v185 < 9u32)) {
									v154 = v185;
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v181 = i152896d3d438c801(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

