//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i921508c7d002595e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	v75 = (fp as u64).wrapping_add(8704);
	v76 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(29696), v16);
	v78 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = if762121b01fc084b(cx, fp.wrapping_add(29696), v16, a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = id2ad57e00e046617(cx, fp.wrapping_add(29696), v16, v81);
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
			v146 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v148 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v153 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v154 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v153);
					v156 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v157 = icf4e1a1928d3c175(cx, fp.wrapping_add(29696), v16, v75, v156);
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
										v170 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v104, 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v173 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v175 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v177 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v104, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v179 = (l64(v170)[first(&v104) & 15] as u64);
										v180 = i1d65ab002303f956(cx, fp.wrapping_add(31232), v104, v154, v169, 0u32, v179);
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
							v252 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v75 as u64) as *const u8, (v252 as u64) as *mut u8, 176);
							v254 = (((v92 as u64)) as *const u64).read_unaligned();
							v256 = icf4e1a1928d3c175(cx, fp.wrapping_add(36352), v232, v252, ((v254 as u32)));
							v258 = (((v256.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v259 = (v258 as u32);
							v264 = (((v146.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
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
												v296 = i6d30feef41b49391(cx, fp.wrapping_add(29696), v275, v154, (lo::<1, 2>(v293)));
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
										v305 = i761eaf2154378788(cx, fp.wrapping_add(29696), v232, bsl_r(v303, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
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
								v323 = if9ec517055c42799(cx, fp.wrapping_add(29696), v279, v154, v320);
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
							v335 = i4fd51acd4af05c4b(cx, fp.wrapping_add(29696), v232, v154, v320);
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
							v365 = i413b360c1f28e939(cx, fp.wrapping_add(29696), v232, v100, 13u32, v359.wrapping_add(v361.wrapping_mul(((v267 as u64)))));
							if v365 {
								v369 = 1u32;
								break 'b84;
							} else {
								v369 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v370 = i369c4255b66f3e74(cx, fp.wrapping_add(29696), v232, v369, a30, a31, a27);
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
										i4d1cd55cf9408ee5(cx, fp.wrapping_add(29696), v232, v154, v335, a30, a31);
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
														v417 = i6d30feef41b49391(cx, fp.wrapping_add(29696), v398, v154, v416);
														v418 = bsl_r(v398, v417, splat(4294967295u32 as u32));
														v420 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v395));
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
													v432 = fla((fp as u64).wrapping_add(26624), 8);
													v433 = v431;
													v434 = bic_r(v232, v433);
													v435 = bsl_r(v434, splat(0u32 as u32), splat(1u32 as u32));
													v436 = fla((fp as u64).wrapping_add(26880), 8);
													i94594d00166cdb52(cx, fp.wrapping_add(29696), v232, v435, a30, a31, a27);
													v438 = fla((fp as u64).wrapping_add(32768), 8);
													cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(32768), &v232, 8);
													cpyb((fp as u64).wrapping_add(26624), (fp as u64).wrapping_add(26880), &v232, 8);
													v441 = fla((fp as u64).wrapping_add(27136), 8);
													v442 = fla((fp as u64).wrapping_add(27392), 8);
													i94594d00166cdb52(cx, fp.wrapping_add(29696), v232, v428, a30, a31, a27);
													cpyb((fp as u64).wrapping_add(27392), (fp as u64).wrapping_add(32768), &v232, 8);
													cpyb((fp as u64).wrapping_add(27136), (fp as u64).wrapping_add(27392), &v232, 8);
													v447 = clt_r(v393, splat(v333 as u32));
													v448 = and_r(v232, v447);
													v449 = bic_r(v232, v447);
													v450 = sub_r(splat(v333 as u32), v393);
													v451 = fla((fp as u64).wrapping_add(26628), 8);
													v452 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v454 = clt_r(v450, v452);
													v455 = bic_r(v448, v454);
													v456 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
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
															v495 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v496 = add_r(v393, v495);
															v498 = cne_r(v427, splat(4294967295u32 as u32));
															v499 = bic_r(v398, v498);
															v501 = clt_r(v496, splat(v333 as u32));
															v502 = and_r(v499, v501);
															v503 = bic_r(v499, v501);
															v504 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v505 = add_r(splat(1u32 as u32), v504);
															v509 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v505.0[r], v502.0[r]) }]);
															v514 = bsl_r(v499, bsl_r(v503, add_r(splat(v390 as u32), mul_r(sub_r(v496, splat(v333 as u32)), splat(v267 as u32))), v509), v427);
															v515 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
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
																	v570 = i47c2aa9b942a3421(cx, fp.wrapping_add(29696), v542, v146, v259, v264, add_r(v516, v428), v563);
																	v571 = i47c2aa9b942a3421(cx, fp.wrapping_add(29696), v542, v146, v259, v264, v516, v563);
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
															i651d50547d935c90(cx, fp.wrapping_add(29696), v578, v154, v514);
															break 'b120;
														} else {
															break 'b120;
														}
													} else {
														break 'b120;
													}
												}
												v523 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v524 = add_r(v393, v523);
												v525 = fla((fp as u64).wrapping_add(27140), 8);
												v526 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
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

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9224481ae554addf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i922f5364bad5fde4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64_o(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32_o(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16_o(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8_o(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i928f02884445b9c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<1>;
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
	v25 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v1, a0, ((v57 as u32)));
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
	ibe60392ca38555f1(cx, fp.wrapping_add(36864), v1, v74, v51, v60.wrapping_add(40u64));
	v77 = (fp as u64).wrapping_add(31232);
	core::ptr::copy((v60 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	v82 = (fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (fp as u64).wrapping_add(17920);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	return ;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9298f6dff6cc2511(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v152: R<2>;
	let mut v306: R<1>;
	let mut v307: u32;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v308: bool;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: R<1>;
	let mut v206: R<2>;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v329: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v222: bool;
	let mut v210: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v337: u32;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v224: R<1>;
	let mut v303: u32;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v592: u64;
	let mut v242: R<2>;
	let mut v593: u64;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<1>;
	let mut v258: u32;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v266: u32;
	let mut v369: R<2>;
	let mut v594: u64;
	let mut v370: R<2>;
	let mut v595: u64;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v367: bool;
	let mut v270: u32;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v450: R<1>;
	let mut v279: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<2>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v393: bool;
	let mut v452: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v395: R<1>;
	let mut v482: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v504: R<1>;
	let mut v505: u32;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v570: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: u32;
	let mut v581: R<2>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v439: R<1>;
	let mut v587: R<1>;
	v10 = k;
	v50 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v52 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v10);
	v57 = lda_u32_o(add64(a1, cat_w(add_r(v52, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v10);
	v58 = add_r(v50, splat(416u32 as u32));
	v60 = add64(splat64(a3 as u64), cat_w(v58, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v58); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v65 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
	v69 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
	v73 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
	v77 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v10);
	v78 = ceq_r(v69, splat(0u32 as u32));
	v80 = orr_r(v78, ceq_r(v69, splat(5u32 as u32)));
	v82 = orr_r(v80, ceq_r(v69, splat(6u32 as u32)));
	v83 = v82;
	v84 = bic_r(v10, v83);
	v90 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v73)), splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v84);
	v93 = orr_r(v82, cne_r(v90, splat(0u32 as u32)));
	v94 = and_r(v10, v93);
	v95 = bic_r(v10, v94);
	v96 = any(&v95);
	if v96 {
		'b5: {
			v98 = fla((fp as u64).wrapping_add(9472), 128);
			v99 = fla((fp as u64).wrapping_add(13568), 128);
			v100 = (l64(a0)[first(&v95) & 15] as u64);
			v102 = eq64(a0, splat64(v100 as u64));
			v103 = bic_r(v95, v102);
			v104 = (l64(a1)[first(&v95) & 15] as u64);
			v106 = eq64(a1, splat64(v104 as u64));
			v107 = bic_r(v95, v106);
			v108 = orr_r(v103, v107);
			v109 = any(&v108);
			if v109 {
				i2d833d70e7444e98(cx, fp.wrapping_add(22016), v95, a0, a1, splat64(a2 as u64), splat64(a3 as u64), a4, v57);
				v113 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			} else {
				i88e822e4568a95db(cx, fp.wrapping_add(22016), v95, v100, v104, a2, a3, a4, v57);
				v117 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(13568), &v95, 128);
		v122 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 128);
		v124 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v126 = ceq_r(v124, splat(0u32 as u32));
		v127 = and_r(v95, v126);
		v128 = orr_r(v94, v127);
		v129 = bic_r(v95, v128);
		v130 = any(&v129);
		if v130 {
			v132 = add_r(v50, splat(424u32 as u32));
			v133 = add_r(v132, splat(0u32 as u32));
			v136 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v133), 1);
			v138 = ne64(cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
			v139 = add_r(v132, splat(4u32 as u32));
			v142 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v139), 1);
			v143 = add_r(v57, splat(48u32 as u32));
			(v146, v147, v148, v149) = (v129, 0u32, splat64(0u64 as u64), v143);
			'l8: loop {
				'b13: {
					v150 = any(&v146);
					if v150 {
						v154 = clt_r(splat(v147 as u32), v77);
						v155 = (v147 < 64u32);
						v157 = and_r(v154, splat(if v155 { u32::MAX } else { 0 }));
						v158 = and_r(v146, v157);
						v159 = any(&v158);
						if v159 {
							'b17: {
								if v155 {
									v164 = 4u32.wrapping_mul(v147);
									v165 = add_r(v132, splat(v164 as u32));
									v168 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v165), 1);
									v169 = cat_w(v168, R([vdupq_n_u32(0); 1]));
									v172 = v169;
									break 'b17;
								} else {
									v172 = splat64(0u64 as u64);
									break 'b17;
								}
							}
							'b26: {
								v173 = add_r(v50, splat(680u32 as u32));
								v174 = 4u32.wrapping_mul(v147);
								v175 = add_r(v173, splat(v174 as u32));
								v178 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v175), 1);
								v179 = cat_w(v178, R([vdupq_n_u32(0); 1]));
								v181 = lt64(splat64(0u64 as u64), v172);
								v182 = and_r(v158, v181);
								v183 = any(&v182);
								if v183 {
									v186 = add64(v148, add64(v172, v179));
									v188 = lt64(v186, v148);
									v189 = bic_r(v182, v188);
									v191 = bsl_w(v182, bsl_w(v189, v186, splat64(18446744073709551615u64 as u64)), v148);
									v195 = lda_u32(add64(a1, cat_w(add_r(v149, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
									v197 = sx64(v195);
									v201 = lda_u32(add64(a1, cat_w(add_r(v149, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
									v203 = sx64(v201);
									(v219, v220, v221) = (v182, 0u32, splat(4294967295u32 as u32));
									'l25: loop {
										'b38: {
											v222 = any(&v219);
											if v222 {
												v231 = clt_r(splat(v220 as u32), v122);
												v234 = and_r(v231, ceq_r(v221, splat(4294967295u32 as u32)));
												v235 = and_r(v219, v234);
												v236 = any(&v235);
												if v236 {
													v239 = add64(v98, splat64(72u64 as u64));
													v240 = ic4e2afcd610b2320(cx, fp.wrapping_add(22016), v235, a0, a1, v239, splat(v220 as u32));
													v241 = fla((fp as u64).wrapping_add(20480), 4);
													v592 = (fp as u64).wrapping_add(20480);
													v242 = fla((fp as u64).wrapping_add(20736), 4);
													v593 = (fp as u64).wrapping_add(20736);
													ib0ce18a08f88396f(cx, fp.wrapping_add(22016), v235, a0, a1, v239, v240, v592, v593);
													v244 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v245 = eq64(v244, v197);
													v246 = v245;
													v247 = and_r(v235, v246);
													v248 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v251 = and_r(v245, eq64(v248, v203));
													v252 = and_r(v235, v251);
													v253 = bsl_r(v252, splat(v220 as u32), v221);
													v254 = bic_r(v235, v128);
													v255 = any(&v254);
													if v255 {
														v258 = v220.wrapping_add(1u32);
														(v219, v220, v221) = (v254, v258, v253);
														continue 'l25;
													} else {
														v224 = v253;
														break 'b38;
													}
												} else {
													v224 = v221;
													break 'b38;
												}
											} else {
												v224 = v221;
												break 'b38;
											}
										}
										v225 = bic_r(v182, v128);
										v227 = cne_r(v224, splat(4294967295u32 as u32));
										v228 = and_r(v225, v227);
										v229 = any(&v228);
										if v229 {
											'b53: {
												v261 = add_r(v50, splat(936u32 as u32));
												v263 = add_r(v261, mul_r(splat(8u32 as u32), v224));
												v265 = add64(splat64(a3 as u64), cat_w(v263, R([vdupq_n_u32(0); 1])));
												v266 = v147.wrapping_add(1u32);
												if ((v266 < 64u32)) {
													v270 = 4u32.wrapping_mul(v266);
													v271 = add_r(v132, splat(v270 as u32));
													v274 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v228, v271), 1);
													v275 = cat_w(v274, R([vdupq_n_u32(0); 1]));
													v278 = v275;
													break 'b53;
												} else {
													v278 = splat64(0u64 as u64);
													break 'b53;
												}
											}
											v279 = i50800e5a39d5359d(cx, fp.wrapping_add(22016), v228, v278, 65536u64);
											{ let i = words1(v263); stj_u64(v228, bsl_w(v228, { let w0 = l64(v279); let w1 = l64(v172); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v282 = add_r(v50, splat(1448u32 as u32));
											v284 = add_r(v282, mul_r(splat(4u32 as u32), v224));
											v286 = add64(splat64(a3 as u64), cat_w(v284, R([vdupq_n_u32(0); 1])));
											v290 = lda_u32(add64(a1, cat_w(add_r(v149, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v228);
											v294 = lda_u32(add64(a1, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v228);
											v297 = cne_r(and_r(v294, splat(234881024u32 as u32)), splat(0u32 as u32));
											v298 = bic_r(v228, v297);
											{ let i = words1(v284); stj_u32(v228, orr_r(v290, bsl_r(v298, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v206 = v191;
											break 'b26;
										} else {
											v206 = v191;
											break 'b26;
										}
									}
								} else {
									v206 = v148;
									break 'b26;
								}
							}
							v210 = lda_u32(add64(a1, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v158);
							v215 = bsl_r(v158, add_r(v149, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v210)))), v149);
							v216 = bic_r(v158, v128);
							v217 = any(&v216);
							if v217 {
								v303 = v147.wrapping_add(1u32);
								(v146, v147, v148, v149) = (v216, v303, v206, v215);
								continue 'l8;
							} else {
								v152 = v206;
								break 'b13;
							}
						} else {
							v152 = v148;
							break 'b13;
						}
					} else {
						v152 = v148;
						break 'b13;
					}
				}
				(v306, v307) = (v129, 0u32);
				'l16: loop {
					'b24: {
						v308 = any(&v306);
						if v308 {
							v315 = clt_r(splat(v307 as u32), add_r(v77, splat(1u32 as u32)));
							v318 = and_r(v315, splat(if ((v307 < 64u32)) { u32::MAX } else { 0 }));
							v319 = and_r(v306, v318);
							v320 = any(&v319);
							if v320 {
								v323 = 4u32.wrapping_mul(v307);
								v324 = add_r(v132, splat(v323 as u32));
								{ let i = words1(v324); stj_u32(v319, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v329 = add_r(add_r(v50, splat(680u32 as u32)), splat(v323 as u32));
								{ let i = words1(v329); stj_u32(v319, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v333 = bic_r(v319, v128);
								v334 = any(&v333);
								if v334 {
									v337 = v307.wrapping_add(1u32);
									(v306, v307) = (v333, v337);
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
					'b35: {
						v310 = v138;
						v311 = and_r(v129, v310);
						v312 = any(&v311);
						if v312 {
							v340 = add_r(v50, splat(420u32 as u32));
							stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v340, 1, v311, v142);
							v344 = add_r(v50, splat(408u32 as u32));
							stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v344, 1, v311, v152);
							break 'b35;
						} else {
							break 'b35;
						}
					}
					'b47: {
						v350 = add_r(v50, splat(16u32 as u32));
						v353 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v350), 1);
						v355 = ceq_r(v353, splat(0u32 as u32));
						v356 = and_r(v129, v355);
						v357 = bic_r(v129, v355);
						v358 = any(&v356);
						if v358 {
							'b50: {
								v361 = cne_r(v65, splat(4294967295u32 as u32));
								v362 = and_r(v356, v361);
								v363 = any(&v362);
								if v363 {
									v369 = fla((fp as u64).wrapping_add(19456), 4);
									v594 = (fp as u64).wrapping_add(19456);
									v370 = fla((fp as u64).wrapping_add(19712), 4);
									v595 = (fp as u64).wrapping_add(19712);
									v371 = ie60f8d4e68d67ac1(cx, fp.wrapping_add(22016), v362, a0, v98, v65, v594, v595);
									v372 = cne_r(v371, splat(4294967295u32 as u32));
									v373 = v372;
									v374 = and_r(v362, v373);
									v375 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v377 = and_r(v372, cne_r(v375, splat(4294967295u32 as u32)));
									v378 = v377;
									v379 = and_r(v362, v378);
									v380 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v381 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v384 = bsl_r(v362, and_r(v377, cne_r(v380, v381)), splat(if false { u32::MAX } else { 0 }));
									v387 = v384;
									break 'b50;
								} else {
									v387 = splat(if false { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v388 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v356, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							(v391, v392) = (v356, v387);
							'l54: loop {
								'b65: {
									v393 = any(&v391);
									if v393 {
										v401 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v402 = clt_r(v401, v122);
										v405 = and_r(v402, ceq_r(v392, R([vdupq_n_u32(0); 1])));
										v406 = and_r(v391, v405);
										v407 = any(&v406);
										if v407 {
											'b73: {
												v410 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v411 = cne_r(v410, v65);
												v412 = v411;
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													v417 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
													v418 = ib6c28412266dc054(cx, fp.wrapping_add(22016), v413, a0, v98, v417);
													v419 = bsl_r(v413, v418, v411);
													v422 = v419;
													break 'b73;
												} else {
													v422 = v411;
													break 'b73;
												}
											}
											'b85: {
												v423 = v422;
												v424 = and_r(v406, v423);
												v425 = any(&v424);
												if v425 {
													v427 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
													v428 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v424) as u64 * 4)) as *const u32).read_unaligned();
													v429 = i7d33a28a399c7699(cx, fp.wrapping_add(22016), v424, a0, v98, v428);
													v431 = bsl_r(v424, lt64(splat64(0u64 as u64), v429), v422);
													v434 = v431;
													break 'b85;
												} else {
													v434 = v422;
													break 'b85;
												}
											}
											v435 = bsl_r(v406, v434, v392);
											v436 = bic_r(v406, v128);
											v437 = any(&v436);
											if v437 {
												v439 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												{ let v = add_r(v439, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v436, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												(v391, v392) = (v436, v435);
												continue 'l54;
											} else {
												v395 = v435;
												break 'b65;
											}
										} else {
											v395 = v392;
											break 'b65;
										}
									} else {
										v395 = v392;
										break 'b65;
									}
								}
								v396 = bic_r(v356, v128);
								v397 = v395;
								v398 = and_r(v396, v397);
								v399 = bsl_r(v398, splat(1u32 as u32), splat(0u32 as u32));
								v366 = v399;
								break 'b47;
							}
						} else {
							v366 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b57: {
						v367 = any(&v357);
						if v367 {
							v445 = cne_r(v353, splat(4u32 as u32));
							v446 = and_r(v357, v445);
							v447 = any(&v446);
							if v447 {
								v452 = add_r(v50, splat(408u32 as u32));
								v455 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v452), 1);
								v456 = add_r(v50, splat(0u32 as u32));
								v459 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v456), 1);
								v460 = v459;
								v461 = add_r(v50, splat(420u32 as u32));
								v464 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v461), 1);
								v465 = cat_w(v464, R([vdupq_n_u32(0); 1]));
								v466 = v460;
								v468 = lt64(splat64(1u64 as u64), v465);
								v469 = bic_r(v446, v468);
								v471 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(22016), v446, v466, bsl_w(v469, splat64(1u64 as u64), v465));
								v473 = lt64(splat64(1u64 as u64), v455);
								v474 = bic_r(v446, v473);
								v475 = bsl_w(v474, splat64(1u64 as u64), v455);
								(v478, v479, v480, v481) = (v446, 0u32, v475, splat(if false { u32::MAX } else { 0 }));
								'l60: loop {
									'b72: {
										v482 = any(&v478);
										if v482 {
											v490 = clt_r(splat(v479 as u32), v122);
											v491 = and_r(v478, v490);
											v492 = any(&v491);
											if v492 {
												'b82: {
													v495 = ib6c28412266dc054(cx, fp.wrapping_add(22016), v491, a0, v98, splat(v479 as u32));
													v497 = ceq_r(v495, R([vdupq_n_u32(0); 1]));
													v498 = and_r(v491, v497);
													v499 = bic_r(v491, v498);
													v500 = bic_r(v499, v128);
													v501 = any(&v500);
													if v501 {
														'b86: {
															v504 = add_r(v50, splat(152u32 as u32));
															v505 = 4u32.wrapping_mul(v479);
															v506 = add_r(v504, splat(v505 as u32));
															v509 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v500, v506), 1);
															v510 = cat_w(v509, R([vdupq_n_u32(0); 1]));
															v511 = i7d33a28a399c7699(cx, fp.wrapping_add(22016), v500, a0, v98, v479);
															v512 = lt64(splat64(0u64 as u64), v510);
															v515 = and_r(v512, lt64(v510, v511));
															v516 = and_r(v500, v515);
															v517 = any(&v516);
															if v517 {
																v525 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(22016), v516, v480, v511);
																v527 = bsl_w(v516, bsl_w(v516, { let w0 = l64(v525); let w1 = l64(v510); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v480);
																v530 = v527;
																break 'b86;
															} else {
																v530 = v480;
																break 'b86;
															}
														}
														v531 = eq64(v455, splat64(0u64 as u64));
														v532 = v531;
														v533 = and_r(v500, v532);
														v535 = add_r(add_r(v50, splat(88u32 as u32)), splat(v479 as u32));
														v538 = ld_u8(base_on(&v533, 0u64.wrapping_add((a3 as u64))), ix_on(v533, v535), 1);
														v541 = and_r(v531, cne_r(v538, splat(0u32 as u32)));
														v542 = v541;
														v543 = and_r(v500, v542);
														v545 = lt64(splat64(1u64 as u64), v510);
														v546 = bic_r(v543, v545);
														v551 = and_r(v541, ge64(v511, mul64(splat64(2u64 as u64), bsl_w(v546, splat64(1u64 as u64), v510))));
														v552 = and_r(v500, v551);
														v553 = bsl_r(v552, splat(if true { u32::MAX } else { 0 }), v481);
														(v520, v521) = (v530, v553);
														break 'b82;
													} else {
														(v520, v521) = (v480, v481);
														break 'b82;
													}
												}
												v522 = bic_r(v491, v128);
												v523 = any(&v522);
												if v523 {
													v555 = v479.wrapping_add(1u32);
													(v478, v479, v480, v481) = (v522, v555, v520, v521);
													continue 'l60;
												} else {
													(v484, v485) = (v520, v521);
													break 'b72;
												}
											} else {
												(v484, v485) = (v480, v481);
												break 'b72;
											}
										} else {
											(v484, v485) = (v480, v481);
											break 'b72;
										}
									}
									v486 = bic_r(v446, v128);
									v487 = any(&v486);
									if v487 {
										'b91: {
											v558 = and_r(v486, v310);
											v559 = any(&v558);
											if v559 {
												'b94: {
													v562 = lt64(v471, splat64(250u64 as u64));
													v564 = and_r(v562, ge64(v455, splat64(250u64 as u64)));
													v565 = v564;
													v566 = bic_r(v558, v565);
													v567 = any(&v566);
													if v567 {
														v581 = ie4dbd04d72b851c2(cx, fp.wrapping_add(22016), v566, 8u64, v471);
														v583 = bsl_r(v566, lt64(v581, v455), v564);
														v586 = v583;
														break 'b94;
													} else {
														v586 = v564;
														break 'b94;
													}
												}
												v587 = bsl_r(v558, v586, v138);
												v570 = v587;
												break 'b91;
											} else {
												v570 = v138;
												break 'b91;
											}
										}
										v571 = v570;
										v572 = and_r(v486, v571);
										v573 = bic_r(v486, v571);
										v574 = bsl_r(v572, splat(2u32 as u32), v366);
										v577 = orr_r(ge64(v484, splat64(250u64 as u64)), v485);
										v578 = and_r(v573, v577);
										v579 = bsl_r(v578, splat(1u32 as u32), v574);
										v450 = v579;
										break 'b57;
									} else {
										v450 = v366;
										break 'b57;
									}
								}
							} else {
								v450 = v366;
								break 'b57;
							}
						} else {
							v450 = v366;
							break 'b57;
						}
					}
					if v130 {
						{ let i = words1(v58); stj_u32(v129, v450, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						return ;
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
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92b1badd96f3ef05(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i9b3deef7356d4200(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92c8d303d33791fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v14: R<1>;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v95: u64;
	let mut v97: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v110: u64;
	let mut v112: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v157: u32;
	v14 = k;
	v44 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = icf4e1a1928d3c175(cx, fp.wrapping_add(14336), v14, a0, v44);
	v46 = (((a2 as u64)) as *const u64).read_unaligned();
	v48 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v14, a0, ((v46 as u32)));
	v50 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v51 = icf4e1a1928d3c175(cx, fp.wrapping_add(14336), v14, a0, v50);
	v53 = (((v48.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v54 = (v53 as u32);
	v57 = 428u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_add(1u32)));
	v61 = v45.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v54)) as u64)));
	v62 = (((v61 as u64)) as *const u32).read_unaligned();
	v64 = v57.wrapping_add(36u32.wrapping_mul(v62));
	v65 = 2u32.wrapping_mul(a3);
	v71 = (((v45.wrapping_add(((v64.wrapping_add(4u32.wrapping_mul(v65.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v71);
	v73 = (((a5 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	ie139368f43c07ee5(cx, fp.wrapping_add(14336), v14, a0, v48, v51, v73);
	v76 = (fp as u64).wrapping_add(26624);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v79 = a4.wrapping_add(176u64);
	v80 = (((a5 as u64)) as *const u32).read_unaligned();
	v87 = (((v48.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(((v87 as i64)));
	v90 = a4.wrapping_add(184u64);
	v92 = (((v45.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v90 as u64)) as *mut i64).write_unaligned(((v92 as i64)));
	v95 = a4.wrapping_add(192u64);
	v97 = (((v45.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v95 as u64)) as *mut i64).write_unaligned(((v97 as i64)));
	v100 = a4.wrapping_add(200u64);
	v102 = (((v45.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v100 as u64)) as *mut i64).write_unaligned(((v102 as i64)));
	v105 = a4.wrapping_add(208u64);
	v107 = (((v45.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v105 as u64)) as *mut i64).write_unaligned(((v107 as i64)));
	v110 = a4.wrapping_add(216u64);
	v112 = (((v45.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v110 as u64)) as *mut i64).write_unaligned(((v112 as i64)));
	v115 = a4.wrapping_add(224u64);
	v117 = (((v45.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v115 as u64)) as *mut i64).write_unaligned(((v117 as i64)));
	v120 = a4.wrapping_add(232u64);
	v122 = (((v45.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v120 as u64)) as *mut i64).write_unaligned(((v122 as i64)));
	v125 = a4.wrapping_add(240u64);
	v127 = (((v45.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v125 as u64)) as *mut i64).write_unaligned(((v127 as i64)));
	v130 = a4.wrapping_add(248u64);
	v132 = (((v45.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v130 as u64)) as *mut i64).write_unaligned(((v132 as i64)));
	v135 = a4.wrapping_add(256u64);
	v137 = (((v45.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v135 as u64)) as *mut i64).write_unaligned(((v137 as i64)));
	(((a4.wrapping_add(264u64) as u64)) as *mut u64).write_unaligned(v45);
	(((a4.wrapping_add(272u64) as u64)) as *mut u32).write_unaligned(v54);
	(((a4.wrapping_add(276u64) as u64)) as *mut u32).write_unaligned(a3);
	v146 = a4.wrapping_add(280u64);
	v147 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v146 as u64)) as *mut u32).write_unaligned(v147);
	v149 = (((v61 as u64)) as *const u32).read_unaligned();
	v151 = v57.wrapping_add(36u32.wrapping_mul(v149));
	v157 = (((v45.wrapping_add(((v151.wrapping_add(4u32.wrapping_mul(v65.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v157;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92fb7283ebae96bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = id8b1a8ca46ccb34e(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i394f35d1ca0542d5(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92fc093fff743a8f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = if762121b01fc084b(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					ieb7b9a293100fd50(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v102, v121, v125);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937d433d5544006a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = id09134336c6f74c9(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93a75d25f3a565a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32))));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R([{ let r = 0usize; vshlq_u32(v31.0[r], vdupq_n_s32(-3)) }]), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ldg_u32_o(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93e426b4536b0edd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v7 = a3.wrapping_add(a4);
		v8 = a3.wrapping_add(1u32);
		if ((v7 < v8)) {
			v13 = v8;
			break 'b3;
		} else {
			v13 = v7;
			break 'b3;
		}
	}
	'b6: {
		v18 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 < v18)) {
			v23 = v13;
			break 'b6;
		} else {
			v23 = v18;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v8)) {
			v28 = v8;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	return v28;
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i940e0f9145e25bb1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5e5593d8b712dd5c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9415db975e118fa5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i76d88a5097cc5289(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i942c93c5eef43640(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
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
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v54);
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
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = cne_r(v88, splat(0u32 as u32));
				v102 = and_r(v97, v101);
				v103 = orr_r(v96, v102);
				v104 = bic_r(v97, v103);
				v105 = any(&v104);
				if v105 {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					i26449ffee4a15f8c(cx, fp.wrapping_add(56832), v104, v48, v62, v65, true);
					v111 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v116 = (fp as u64).wrapping_add(33792);
					v117 = v62.wrapping_add(4u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v104, v48, v118);
					v120 = (fp as u64).wrapping_add(35840);
					ib6f89b729b1e0310(cx, fp.wrapping_add(56832), v104, v119, v115);
					v122 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v122 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
					core::ptr::copy((v120 as u64) as *const u8, (v116 as u64) as *mut u8, 64);
					v125 = (((v117 as u64)) as *const u32).read_unaligned();
					v126 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v104, v48, v125);
					v127 = (fp as u64).wrapping_add(38144);
					v129 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v104, v48, v129);
					v131 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v116 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v133 = (((v131 as u64)) as *const u64).read_unaligned();
					v135 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = (fp as u64).wrapping_add(41472);
					ibc47fd26fe4b20c9(cx, fp.wrapping_add(56832), v104, v130, v108, v135);
					v138 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v138 as u64) as *const u8, (v136 as u64) as *mut u8, 104);
					core::ptr::copy((v136 as u64) as *const u8, (v127 as u64) as *mut u8, 104);
					v141 = (fp as u64).wrapping_add(44800);
					i4d3e08e167adb076(cx, fp.wrapping_add(56832), v104, v108, v116, v126, v127);
					v143 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 360);
					ide922768563513fb(cx, fp.wrapping_add(56832), v104, v141, v126, v73);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i943a58d48a242b87(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i0d8ff8f8b22d1f8e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

