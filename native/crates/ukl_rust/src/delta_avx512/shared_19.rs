//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a945ca845900079(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v239: u64;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v244: u64;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v248: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: i64;
	let mut v255: R<1>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v198: u32;
	let mut v262: R<2>;
	let mut v264: u64;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v270: R<1>;
	let mut v282: u32;
	let mut v274: u32;
	let mut v283: bool;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v295: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v372: R<1>;
	let mut v381: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v307: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v363: u32;
	let mut v373: R<2>;
	let mut v375: u64;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v382: R<1>;
	let mut v383: u64;
	let mut v435: bool;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v400: u32;
	let mut v394: u32;
	let mut v395: u64;
	let mut v396: R<1>;
	let mut v397: u32;
	let mut v398: u32;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v328: u32;
	let mut v332: R<1>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: u64;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v406: u64;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v414: u32;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v419: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v345: R<2>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v425: u32;
	let mut v445: R<1>;
	let mut v446: u32;
	let mut v355: u32;
	let mut v449: u32;
	let mut v453: R<1>;
	let mut v455: R<2>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v472: R<1>;
	let mut v468: u32;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v485: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v477: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	if62cd387a848791b(cx, fp.wrapping_add(38400), v14);
	v69 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = if762121b01fc084b(cx, fp.wrapping_add(38400), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = id2ad57e00e046617(cx, fp.wrapping_add(38400), v14, v72);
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
			v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(38400), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = icf4e1a1928d3c175(cx, fp.wrapping_add(45056), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(38400), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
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
									v175 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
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
								v191 = i4374342fc72ace2b(cx, fp.wrapping_add(38400), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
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
							v212 = fla((fp as u64).wrapping_add(32256), 4);
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v204.0[r], v.0[r], o)); } }
							v214 = fla((fp as u64).wrapping_add(22528), 296);
							v215 = fla((fp as u64).wrapping_add(32000), 4);
							v216 = (l64(v214)[first(&v204) & 15] as u64);
							v217 = (l64(v215)[first(&v204) & 15] as u64);
							v218 = ic776b5cc3ea52d08(cx, fp.wrapping_add(38400), v204, v66, v80, v83, v159, v216, v217);
							v219 = fla((fp as u64).wrapping_add(32768), 152);
							zrob((fp as u64).wrapping_add(32768), &v204, 152);
							zro(at((fp as u64).wrapping_add(32768), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(j as u64 * 152)) as *mut u8);
							v223 = fla((fp as u64).wrapping_add(32804), 152);
							zro(at((fp as u64).wrapping_add(32804), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32804)).wrapping_add(j as u64 * 152)) as *mut u8);
							v226 = fla((fp as u64).wrapping_add(32840), 152);
							zro(at((fp as u64).wrapping_add(32840), iota(0), 152), &v204, 72);
							stj_u64(v204, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32840)).wrapping_add(j as u64 * 152)) as *mut u8);
							v229 = fla((fp as u64).wrapping_add(32912), 152);
							stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32912)).wrapping_add(j as u64 * 152)) as *mut u8);
							v231 = fla((fp as u64).wrapping_add(32916), 152);
							stj_u32(v204, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32916)).wrapping_add(j as u64 * 152)) as *mut u8);
							v233 = v137.wrapping_add(328u64);
							v234 = (l64(v219)[first(&v204) & 15] as u64);
							v235 = (l64(v212)[first(&v204) & 15] as u64);
							v236 = id1a05e1c1622d5c1(cx, fp.wrapping_add(38400), v204, v216, v234, v218, v235);
							v237 = (words1(v236)[first(&v204) & 15] as u32);
							(((v233 as u64)) as *mut u32).write_unaligned(v237);
							v239 = v137.wrapping_add(320u64);
							v240 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(16 * r)) }]);
							v241 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v239 as u64)) as *mut u64).write_unaligned(((v241 as u64)));
							v244 = v137.wrapping_add(332u64);
							v245 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(16 * r)) }]);
							v246 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v244 as u64)) as *mut u32).write_unaligned(v246);
							v248 = v137.wrapping_add(344u64);
							v249 = fla((fp as u64).wrapping_add(22704), 296);
							v250 = ld_u64(((fp as u64).wrapping_add(22704)) as *const u8, iota(0), 296);
							v251 = (((fp as u64).wrapping_add(22704).wrapping_add(first(&v204) as u64 * 296)) as *const i64).read_unaligned();
							(((v248 as u64)) as *mut i64).write_unaligned(v251);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v255 = orr_r(v203, v204);
							(v208, v209) = (v48, v255);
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
							(v260, v261) = (v208, 0u32);
							'l37: loop {
								v262 = fla((fp as u64).wrapping_add(22528), 36);
								v264 = ((v261 as u64)).wrapping_mul(4u64);
								stj_u32(v260, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v264 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v267 = bic_r(v260, v209);
								v268 = any(&v267);
								if v268 {
									v274 = v261.wrapping_add(1u32);
									if v268 {
										if ((v274 < 9u32)) {
											(v260, v261) = (v267, v274);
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
					v270 = bic_r(v208, v209);
					v282 = 0u32;
					'l41: loop {
						'b50: {
							v283 = any(&v270);
							if v283 {
								v289 = ((v282 < v153));
								if v289 {
									'b56: {
										v292 = add_r(splat(v282 as u32), a30);
										if v283 {
											v295 = 0u32;
											'l55: loop {
												'b67: {
													v297 = clt_r(v292, splat(v153 as u32));
													v298 = and_r(v270, v297);
													v299 = bic_r(v270, v297);
													v300 = any(&v298);
													if v300 {
														v307 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v311 = add_r(splat(v307 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v292), splat(v295 as u32))));
														v314 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v298, v311), 1);
														v317 = v314;
														break 'b67;
													} else {
														v317 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v318 = bsl_r(v299, splat(0u32 as u32), v317);
													v319 = fla((fp as u64).wrapping_add(24832), 8);
													v320 = fla((fp as u64).wrapping_add(25088), 8);
													i94594d00166cdb52(cx, fp.wrapping_add(38400), v270, v318, a30, a31, a27);
													v322 = fla((fp as u64).wrapping_add(41472), 8);
													cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(41472), &v270, 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(41472), &v270, 8);
													if v300 {
														v328 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v332 = add_r(splat(v328 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v292), splat(v295 as u32))));
														v334 = add64(splat64(v137 as u64), cat_w(v332, R([vdupq_n_u32(0); 1])));
														v335 = fla((fp as u64).wrapping_add(22528), 36);
														v337 = ((v295 as u64)).wrapping_mul(4u64);
														v339 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v337 as u64))) as *const u8, iota(0), 36);
														v340 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words1(v332); stj_u32(v298, add_r(v339, v340), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v345 = fla((fp as u64).wrapping_add(22528), 36);
												v347 = ((v295 as u64)).wrapping_mul(4u64);
												v348 = add64(v345, splat64(v347 as u64));
												v349 = fla((fp as u64).wrapping_add(24836), 8);
												v350 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v351 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v347 as u64))) as *const u8, iota(0), 36);
												stj_u32(v270, add_r(v351, v350), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v347 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v283 {
													v355 = v295.wrapping_add(1u32);
													if v283 {
														if ((v355 < 9u32)) {
															v295 = v355;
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
									if v283 {
										v363 = v282.wrapping_add(a31);
										v282 = v363;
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
							v285 = and_r(v270, v94);
							v286 = any(&v285);
							if v286 {
								'b65: {
									if v286 {
										(v370, v371, v372) = (v285, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v373 = fla((fp as u64).wrapping_add(22528), 36);
												v375 = ((v371 as u64)).wrapping_mul(4u64);
												v376 = add64(v373, splat64(v375 as u64));
												v377 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
												v378 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v370) as u64 * 36)) as *const u32).read_unaligned();
												if ((v378 == 0u32)) {
													v400 = 0u32;
													break 'b74;
												} else {
													v394 = (((base_on(&v370, (v80.wrapping_add((((4u32.wrapping_add(v371) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v395 = icf4e1a1928d3c175(cx, fp.wrapping_add(38400), v370, v66, v394);
													v396 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
													v397 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v370) as u64 * 36)) as *const u32).read_unaligned();
													v398 = i4c90fc69e944046a(cx, fp.wrapping_add(38400), v370, v395, v397);
													v400 = v398;
													break 'b74;
												}
											}
											if any(&v370) { (((a28.wrapping_add(v375) as u64)) as *mut u32).write_unaligned(v400); }
											v406 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v371)) as u64)));
											v408 = splat(if ((v400 == 4294967295u32)) { u32::MAX } else { 0 });
											v409 = bic_r(v370, v408);
											v410 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
											v411 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v409) as u64 * 36)) as *const u32).read_unaligned();
											v414 = (words1(bsl_r(v409, splat(v400.wrapping_add(v411) as u32), splat(4294967295u32 as u32)))[first(&v370) & 15] as u32);
											if any(&v370) { (((v406 as u64)) as *mut u32).write_unaligned(v414); }
											v416 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
											v417 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v409) as u64 * 36)) as *const u32).read_unaligned();
											v419 = (words1(bsl_r(v409, splat(v417 as u32), splat(0u32 as u32)))[first(&v370) & 15] as u32);
											v421 = bsl_r(v370, add_r(v372, splat(v419 as u32)), v372);
											v422 = bic_r(v370, v209);
											v423 = any(&v422);
											if v423 {
												v425 = v371.wrapping_add(1u32);
												if v423 {
													if ((v425 < 9u32)) {
														(v370, v371, v372) = (v422, v425, v421);
														continue 'l64;
													} else {
														v381 = v421;
														break 'b65;
													}
												} else {
													v381 = v421;
													break 'b65;
												}
											} else {
												v381 = v421;
												break 'b65;
											}
										}
									} else {
										v381 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v382 = bic_r(v285, v209);
								v383 = v137.wrapping_add(336u64);
								if any(&v382) { (((v383 as u64)) as *mut u64).write_unaligned((l64(cat_w(v381, R([vdupq_n_u32(0); 1])))[last(&v382)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v433, v434) = (v270, a30);
						'l66: loop {
							v435 = any(&v433);
							if v435 {
								v438 = clt_r(v434, splat(v153 as u32));
								v439 = and_r(v433, v438);
								v440 = any(&v439);
								if v440 {
									'b87: {
										if v440 {
											(v445, v446) = (v439, 0u32);
											'l86: loop {
												'b98: {
													v449 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v453 = add_r(splat(v449 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v434), splat(v446 as u32))));
													v455 = add64(splat64(v137 as u64), cat_w(v453, R([vdupq_n_u32(0); 1])));
													v458 = a28.wrapping_add((((v446 as u64)).wrapping_mul(4u64)));
													v459 = (((base_on(&v445, (v458 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v459 == 4294967295u32)) {
														v472 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v468 = (((base_on(&v445, (v458 as u64)) as u64)) as *const u32).read_unaligned();
														v469 = ld_u32(base_on(&v445, 0u64.wrapping_add((v137 as u64))), ix_on(v445, v453), 1);
														v470 = add_r(splat(v468 as u32), v469);
														v472 = v470;
														break 'b98;
													}
												}
												{ let i = words1(v453); stj_u32(v445, v472, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v474 = bic_r(v445, v209);
												v475 = any(&v474);
												if v475 {
													v477 = v446.wrapping_add(1u32);
													if v475 {
														if ((v477 < 9u32)) {
															(v445, v446) = (v474, v477);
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
									v462 = bic_r(v439, v209);
									v463 = any(&v462);
									if v463 {
										v485 = add_r(v434, splat(a31 as u32));
										(v433, v434) = (v462, v485);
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

/// `probe_built`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ae1a5bf9063444b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v32: R<2>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v42: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<1>;
	'b3: {
		v2 = k;
		v94 = fla((fp as u64).wrapping_add(0), 4);
		v95 = (fp as u64).wrapping_add(0);
		v96 = a4.wrapping_sub(v95);
		v97 = add64(v94, splat64(v96 as u64));
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v15 = 0u32;
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i7cd660889ce3887e(cx, fp.wrapping_add(12800), v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = fla((fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 15] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i7be600293075a3b6(cx, fp.wrapping_add(12800), v46, a0, v35);
									v60 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i026a0bc39dc77f50(cx, fp.wrapping_add(12800), v46, v52, v35);
									v64 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i2c3dba34df1d87e9(cx, fp.wrapping_add(12800), v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 1]));
									v87 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									{ let v: R<2> = add64(v87, v86); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v82, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v82, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b4c4354b0dcd9ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v58: R<1>;
	'b3: {
		v0 = k;
		v8 = i266485eecdc76870(cx, fp.wrapping_add(6656), v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((fp as u64).wrapping_add(768), 56);
		v11 = fla((fp as u64).wrapping_add(2560), 24);
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			ied90a5270fd18521(cx, fp.wrapping_add(5632), v0, a0, a1);
			v19 = fla((fp as u64).wrapping_add(7168), 24);
			cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v0, 24);
			break 'b3;
		} else {
			i9d408e2924be32a6(cx, fp.wrapping_add(5632), v0, v12, a1);
			v23 = fla((fp as u64).wrapping_add(7168), 24);
			cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v27 = fla((fp as u64).wrapping_add(817), 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(816), 56);
		v33 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i29eba69da6892712(cx, fp.wrapping_add(5632), v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v44, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v46 = fla((fp as u64).wrapping_add(818), 56);
	v48 = ideb35f0adf532109(cx, fp.wrapping_add(5632), v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v48, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v50 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b5bfa4b1f9fef44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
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
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 15] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 15] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 15] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 15] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 15] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = i315b0e7f3c779852(cx, fp.wrapping_add(11776), v1, a1, v64, splat(a11 as u32));
				v66 = i2ead8ee6ec90cba6(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32_o(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v83 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, 0u32, v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
					v99 = and_r(clt_r(splat(v89 as u32), v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = idf5d2e9c40dd6cd4(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v89);
						v105 = idf5d2e9c40dd6cd4(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v89);
						v107 = bsl_r(v100, eq64(v104, v105), v90);
						if v101 {
							v110 = v89.wrapping_add(1u32);
							(v88, v89, v90) = (v100, v110, v107);
							continue 'l6;
						} else {
							v74 = v107;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = i3d125637f3b629fe(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b8e26018a5c6a17(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: u32;
	let mut v178: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84, v85) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(34816);
								i26cf2f84b2f47a66(cx, fp.wrapping_add(46592), v115, v146, v142, v145, true);
								v150 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
								v153 = (((v148.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v115, splat(v153 as u32), v84);
								v155 = v142.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v115, v146, v156);
								v158 = v153;
								v159 = (fp as u64).wrapping_add(43776);
								ib6f89b729b1e0310(cx, fp.wrapping_add(46592), v115, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 64);
								v164 = (((v159.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v165 = bsl_r(v115, splat(v164 as u32), v85);
								v166 = (((v155 as u64)) as *const u32).read_unaligned();
								v167 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v115, v146, v166);
								v168 = v164;
								(v171, v172, v173) = (v168, v154, v165);
								break 'b25;
							} else {
								(v171, v172, v173) = (v45, v84, v85);
								break 'b25;
							}
						}
						v175 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v171 as u32)))[first(&v62) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v62, v92, v175);
						if v63 {
							v178 = v83.wrapping_add(1u32);
							if v63 {
								if ((v178 < v48)) {
									(v83, v84, v85) = (v178, v172, v173);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c267ffb610cb477(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v131: bool;
	let mut v137: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v146: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v163: u64;
	let mut v164: u32;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v209: R<1>;
	let mut v205: bool;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v237: R<1>;
	let mut v238: u64;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v217: u64;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<1>;
	let mut v242: bool;
	let mut v308: R<2>;
	let mut v316: R<1>;
	let mut v317: u64;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v229: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v320: bool;
	let mut v314: bool;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v349: u64;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v426: R<1>;
	let mut v427: u64;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v279: R<2>;
	let mut v282: u64;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v369: R<1>;
	let mut v370: u64;
	let mut v409: u32;
	let mut v431: bool;
	let mut v371: bool;
	let mut v410: u64;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v292: u64;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v418: u32;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: i64;
	let mut v383: u64;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v389: u64;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v464: u64;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v474: u64;
	'b5: {
		v11 = k;
		v37 = fla((fp as u64).wrapping_add(1280), 24);
		zrob((fp as u64).wrapping_add(1280), &v11, 24);
		stj_u64(v11, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v11, splat(a2 as u32), |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v42 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v11, splat(a3 as u32), |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v44 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v46 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v51, v37);
				v55 = v54;
				if4da59fd5760bac9(cx, fp.wrapping_add(4608), v51, a0);
				v57 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words1(v67)[last(&v51)] as u8));
						if v52 {
							v73 = v63.wrapping_add(1u32);
							if v52 {
								if ((v73 < 256u32)) {
									v63 = v73;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v52 {
					v81 = 0u32;
					'l14: loop {
						v82 = a0.wrapping_add(336u64);
						v85 = v82.wrapping_add((((v81 as u64)).wrapping_mul(4u64)));
						v86 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(eor_r(v88, sub64(R([vdupq_n_u32(0); 2]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
						if v52 {
							v107 = v81.wrapping_add(1u32);
							if v52 {
								if ((v107 < 256u32)) {
									v81 = v107;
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
			v96 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v51, v37);
			v97 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
			v100 = and_r(v51, v99);
			v101 = orr_r(v50, v100);
			v102 = bic_r(v51, v101);
			v103 = any(&v102);
			if v103 {
				'b30: {
					v116 = ceq_r(v55, splat(0u32 as u32));
					v117 = and_r(v102, v116);
					v118 = bic_r(v102, v116);
					v119 = any(&v117);
					if v119 {
						v123 = lt64(splat64(64u64 as u64), v96);
						v124 = and_r(v117, v123);
						v125 = orr_r(v101, v124);
						v126 = bic_r(v117, v125);
						v127 = any(&v126);
						if v127 {
							(v135, v136) = (v126, 0u32);
							'l31: loop {
								v137 = any(&v135);
								if v137 {
									v141 = lt64(splat64(((v136 as u64)) as u64), v96);
									v142 = and_r(v135, v141);
									v143 = any(&v142);
									if v143 {
										v146 = a0.wrapping_add(1360u64);
										v149 = v146.wrapping_add((((v136 as u64)).wrapping_mul(16u64)));
										v150 = v149.wrapping_add(0u64);
										v151 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										(((v150 as u64)) as *mut i64).write_unaligned((l64(eor_r(v153, sub64(R([vdupq_n_u32(0); 2]), and_r(v151, splat64(1u64 as u64)))))[last(&v142)] as i64));
										v159 = v149.wrapping_add(8u64);
										v160 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v142, v37);
										(((v159 as u64)) as *mut i64).write_unaligned((l64(v160)[last(&v142)] as i64));
										v163 = a0.wrapping_add(16u64);
										v164 = v136.wrapping_add(1u32);
										(((v163 as u64)) as *mut u64).write_unaligned(((v164 as u64)));
										v167 = bic_r(v142, v125);
										v168 = any(&v167);
										if v168 {
											(v135, v136) = (v167, v164);
											continue 'l31;
										} else {
											v130 = v125;
											break 'b30;
										}
									} else {
										v130 = v125;
										break 'b30;
									}
								} else {
									v130 = v125;
									break 'b30;
								}
							}
						} else {
							v130 = v125;
							break 'b30;
						}
					} else {
						v130 = v101;
						break 'b30;
					}
				}
				'b38: {
					v131 = any(&v118);
					if v131 {
						'b43: {
							v174 = ceq_r(v55, splat(1u32 as u32));
							v175 = and_r(v118, v174);
							v176 = bic_r(v118, v174);
							v177 = any(&v175);
							if v177 {
								'b48: {
									v191 = a0.wrapping_add(24u64);
									v192 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v175, v37);
									v194 = shr64(v192, (1u64 as u32) % 64);
									(((v191 as u64)) as *mut i64).write_unaligned((l64(eor_r(v194, sub64(R([vdupq_n_u32(0); 2]), and_r(v192, splat64(1u64 as u64)))))[last(&v175)] as i64));
									if ((!a4)) {
										'b52: {
											if v177 {
												(v215, v216) = (v175, 0u32);
												'l51: loop {
													v217 = a0.wrapping_add(2384u64);
													if any(&v215) { (((v217.wrapping_add((((v216 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32); }
													v222 = bic_r(v215, v130);
													v223 = any(&v222);
													if v223 {
														v229 = v216.wrapping_add(1u32);
														if v223 {
															if ((v229 < 4096u32)) {
																(v215, v216) = (v222, v229);
																continue 'l51;
															} else {
																break 'b52;
															}
														} else {
															break 'b52;
														}
													} else {
														break 'b52;
													}
												}
											} else {
												break 'b52;
											}
										}
										v225 = bic_r(v175, v130);
										v209 = v225;
										break 'b48;
									} else {
										v209 = v175;
										break 'b48;
									}
								}
								v210 = a0.wrapping_add(32u64);
								v211 = a0.wrapping_add(40u64);
								if any(&v209) { (((v211 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v209) { (((v210 as u64)) as *mut u64).write_unaligned(0u64); }
								(v237, v238, v239, v240, v241) = (v209, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l53: loop {
									'b66: {
										v242 = any(&v237);
										if v242 {
											v250 = lt64(splat64(v238 as u64), v96);
											v251 = and_r(v237, v250);
											v252 = any(&v251);
											if v252 {
												'b82: {
													v255 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v251, v37);
													v257 = bsl_w(v251, add64(v239, v255), v239);
													v258 = (v238 > 0u64);
													if v258 {
														v262 = bsl_r(v251, eq64(v255, splat64(0u64 as u64)), splat(if v258 { u32::MAX } else { 0 }));
														v265 = v262;
														break 'b82;
													} else {
														v265 = splat(if v258 { u32::MAX } else { 0 });
														break 'b82;
													}
												}
												'b97: {
													v268 = orr_r(v265, ge64(v257, splat64(4096u64 as u64)));
													v269 = and_r(v251, v268);
													v270 = bsl_r(v269, splat(if false { u32::MAX } else { 0 }), v240);
													v271 = orr_r(v241, v269);
													v272 = bic_r(v251, v271);
													v273 = any(&v272);
													if v273 {
														v275 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v272, v37);
														v276 = a0.wrapping_add(2384u64);
														v279 = add64(splat64(v276 as u64), mul64(v257, splat64(4u64 as u64)));
														sta_u32(v279, v272, (lo::<1, 2>(v275)));
														v282 = (((v210 as u64)) as *const u64).read_unaligned();
														(((v210 as u64)) as *mut u64).write_unaligned(v282.wrapping_add(1u64));
														v285 = mul64(v275, v275);
														v286 = (((v211 as u64)) as *const u64).read_unaligned();
														(((v211 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v286 as u64), v285))[last(&v272)] as u64));
														break 'b97;
													} else {
														break 'b97;
													}
												}
												if v273 {
													v292 = v238.wrapping_add(1u64);
													(v237, v238, v239, v240, v241) = (v272, v292, v257, v270, v271);
													continue 'l53;
												} else {
													(v244, v245) = (v271, v270);
													break 'b66;
												}
											} else {
												(v244, v245) = (v241, v240);
												break 'b66;
											}
										} else {
											(v244, v245) = (v241, v240);
											break 'b66;
										}
									}
									v246 = bic_r(v209, v244);
									v247 = any(&v246);
									if v247 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v203, v204) = (v245, v244);
										break 'b43;
									} else {
										(v203, v204) = (v245, v244);
										break 'b43;
									}
								}
							} else {
								(v203, v204) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v205 = any(&v176);
						if v205 {
							'b61: {
								v302 = ceq_r(v55, splat(2u32 as u32));
								v303 = and_r(v176, v302);
								v304 = bic_r(v176, v302);
								v305 = any(&v303);
								if v305 {
									v308 = fla((fp as u64).wrapping_add(2560), 24);
									cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(1280), &v303, 24);
									(v316, v317, v318, v319) = (v303, 0u64, v203, v204);
									'l60: loop {
										'b79: {
											v320 = any(&v316);
											if v320 {
												v328 = lt64(splat64(v317 as u64), v96);
												v329 = and_r(v316, v328);
												v330 = any(&v329);
												if v330 {
													v333 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v329, v37);
													v334 = v333;
													v335 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v329, v37);
													v336 = ge64s(v334, splat64((0i64 as i64) as u64));
													v341 = ceq_r(and_r(v336, lt64(v334, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
													v342 = and_r(v329, v341);
													v343 = bsl_r(v342, splat(if false { u32::MAX } else { 0 }), v318);
													v344 = orr_r(v319, v342);
													v345 = bic_r(v329, v344);
													v346 = any(&v345);
													if v346 {
														v349 = v317.wrapping_add(1u64);
														(v316, v317, v318, v319) = (v345, v349, v343, v344);
														continue 'l60;
													} else {
														(v322, v323) = (v344, v343);
														break 'b79;
													}
												} else {
													(v322, v323) = (v319, v318);
													break 'b79;
												}
											} else {
												(v322, v323) = (v319, v318);
												break 'b79;
											}
										}
										v324 = bic_r(v303, v322);
										v325 = any(&v324);
										if v325 {
											v352 = lt64(splat64(1024u64 as u64), v96);
											v353 = v352;
											v354 = bic_r(v324, v353);
											v355 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v358 = orr_r(v352, ceq_r(v355, R([vdupq_n_u32(0); 1])));
											v359 = and_r(v324, v358);
											v360 = bsl_r(v359, splat(if false { u32::MAX } else { 0 }), v323);
											v361 = orr_r(v322, v359);
											v362 = bic_r(v324, v361);
											v363 = any(&v362);
											if v363 {
												ia55b6633c41b03d4(cx, fp.wrapping_add(4608), v362, a0);
												(v369, v370) = (v362, 0u64);
												'l98: loop {
													v371 = any(&v369);
													if v371 {
														v374 = lt64(splat64(v370 as u64), v96);
														v375 = and_r(v369, v374);
														v376 = any(&v375);
														if v376 {
															v379 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v375, v308);
															v380 = v379;
															v381 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v375, v308);
															v382 = (l64(v380)[first(&v375) & 15] as i64);
															v383 = (l64(v381)[first(&v375) & 15] as u64);
															ie9702f4178e61770(cx, fp.wrapping_add(4608), v375, a0, v382, v383);
															v385 = bic_r(v375, v361);
															v386 = any(&v385);
															if v386 {
																v389 = v370.wrapping_add(1u64);
																(v369, v370) = (v385, v389);
																continue 'l98;
															} else {
																(v312, v313) = (v360, v361);
																break 'b61;
															}
														} else {
															(v312, v313) = (v360, v361);
															break 'b61;
														}
													} else {
														(v312, v313) = (v360, v361);
														break 'b61;
													}
												}
											} else {
												(v312, v313) = (v360, v361);
												break 'b61;
											}
										} else {
											(v312, v313) = (v323, v322);
											break 'b61;
										}
									}
								} else {
									(v312, v313) = (v203, v204);
									break 'b61;
								}
							}
							v314 = any(&v304);
							if v314 {
								'b89: {
									v393 = ceq_r(v55, splat(3u32 as u32));
									v394 = and_r(v304, v393);
									v395 = bic_r(v304, v393);
									v396 = any(&v394);
									if v396 {
										'b96: {
											if ((!a4)) {
												if v396 {
													v409 = 0u32;
													'l99: loop {
														v410 = a0.wrapping_add(51536u64);
														(((v410.wrapping_add((((v409 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v396 {
															v418 = v409.wrapping_add(1u32);
															if v396 {
																if ((v418 < 8192u32)) {
																	v409 = v418;
																	continue 'l99;
																} else {
																	(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
																	break 'b96;
																}
															} else {
																(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
																break 'b96;
															}
														} else {
															(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
															break 'b96;
														}
													}
												} else {
													(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
													break 'b96;
												}
											} else {
												(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
												break 'b96;
											}
										}
										'l96: loop {
											'b110: {
												v431 = any(&v426);
												if v431 {
													v439 = lt64(splat64(v427 as u64), v96);
													v440 = and_r(v426, v439);
													v441 = any(&v440);
													if v441 {
														'b123: {
															v444 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v440, v37);
															v446 = bsl_w(v440, add64(v428, v444), v428);
															v447 = (v427 > 0u64);
															if v447 {
																v451 = bsl_r(v440, eq64(v444, splat64(0u64 as u64)), splat(if v447 { u32::MAX } else { 0 }));
																v454 = v451;
																break 'b123;
															} else {
																v454 = splat(if v447 { u32::MAX } else { 0 });
																break 'b123;
															}
														}
														'b126: {
															v457 = orr_r(v454, ge64(v446, splat64(8192u64 as u64)));
															v458 = and_r(v440, v457);
															v459 = bsl_r(v458, splat(if false { u32::MAX } else { 0 }), v429);
															v460 = orr_r(v430, v458);
															v461 = bic_r(v440, v460);
															v462 = any(&v461);
															if v462 {
																v464 = a0.wrapping_add(51536u64);
																v467 = add64(splat64(v464 as u64), mul64(v446, splat64(4u64 as u64)));
																v468 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v461, v37);
																sta_u32(v467, v461, (lo::<1, 2>(v468)));
																break 'b126;
															} else {
																break 'b126;
															}
														}
														if v462 {
															v474 = v427.wrapping_add(1u64);
															(v426, v427, v428, v429, v430) = (v461, v474, v446, v459, v460);
															continue 'l96;
														} else {
															(v433, v434) = (v460, v459);
															break 'b110;
														}
													} else {
														(v433, v434) = (v430, v429);
														break 'b110;
													}
												} else {
													(v433, v434) = (v430, v429);
													break 'b110;
												}
											}
											v435 = bic_r(v394, v433);
											v436 = any(&v435);
											if v436 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v402, v403) = (v434, v433);
												break 'b89;
											} else {
												(v402, v403) = (v434, v433);
												break 'b89;
											}
										}
									} else {
										(v402, v403) = (v312, v313);
										break 'b89;
									}
								}
								v404 = bsl_r(v395, splat(if false { u32::MAX } else { 0 }), v402);
								v405 = orr_r(v403, v395);
								(v180, v181) = (v405, v404);
								break 'b38;
							} else {
								(v180, v181) = (v313, v312);
								break 'b38;
							}
						} else {
							(v180, v181) = (v204, v203);
							break 'b38;
						}
					} else {
						(v180, v181) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v182 = bic_r(v102, v180);
				v183 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v184 = v183;
				v185 = and_r(v182, v184);
				v186 = ld_u32(((fp as u64).wrapping_add(1288)) as *const u8, iota(0), 24);
				v189 = bsl_r(v182, and_r(v183, ceq_r(v186, splat(a3 as u32))), v181);
				v61 = v189;
				break 'b5;
			} else {
				v61 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v61 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v61;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c41a60e622a66bb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v85: u32;
	let mut v89: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v119: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v299: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v444: u32;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v339: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v362: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v318: u32;
	let mut v321: R<2>;
	let mut v370: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v473: u32;
	let mut v474: u64;
	let mut v475: u64;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v494: R<1>;
	let mut v500: R<1>;
	let mut v506: R<1>;
	let mut v512: R<1>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v520: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v392: R<2>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v384: R<1>;
	let mut v407: bool;
	let mut v403: R<1>;
	let mut v541: R<1>;
	let mut v543: R<2>;
	let mut v548: R<1>;
	let mut v554: R<1>;
	let mut v571: R<1>;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v398: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v559: u32;
	let mut v560: u64;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v581: bool;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v409: R<1>;
	let mut v412: R<2>;
	let mut v569: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v433: u32;
	let mut v593: R<2>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v599: u32;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v615: R<2>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v626: u32;
	let mut v627: u64;
	let mut v628: R<2>;
	let mut v629: u64;
	let mut v634: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v652: u32;
	let mut v653: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v657: u32;
	v14 = k;
	v57 = 0u32;
	v75 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3 as u64)) as *const u32).read_unaligned();
	v79 = (fp as u64).wrapping_add(7936);
	v80 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(33280), v14);
	v82 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v82 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	v85 = if762121b01fc084b(cx, fp.wrapping_add(33280), v14, a27);
	if ((v85 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v89 = id2ad57e00e046617(cx, fp.wrapping_add(33280), v14, v85);
			v93 = a1.wrapping_add((((v85.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v96 = a2.wrapping_add(((v85.wrapping_mul(v77) as u64)));
			v102 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v103 = a4.wrapping_add(v102);
			v104 = a5.wrapping_add(v102);
			v106 = (((v104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v107 = (v106 != 0u32);
			if v107 {
				v114 = v107;
				break 'b5;
			} else {
				v111 = (((v104.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v112 = (v111 != 0u32);
				v114 = v112;
				break 'b5;
			}
		}
		if v114 {
			return ;
		} else {
			v119 = add_r(splat(a27.wrapping_sub(v89).wrapping_mul(16u32) as u32), a28);
			v124 = (((v103.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v14, v126);
			v128 = bic_r(v14, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v93.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v128, v79, v132);
				v135 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v136 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v128, v79, v135);
				v138 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v128, v79, v138);
				v141 = (((v93.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v142 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v128, v79, v141);
				v144 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v128, v79, v144);
				v147 = (((v93.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v128, v79, v147);
				v149 = v145.wrapping_add(324u64);
				v150 = (((v149 as u64)) as *const u32).read_unaligned();
				v154 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v150 as u32), v119), splat(3u32 as u32))));
				v157 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v128, v154), 1);
				v160 = cne_r(R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v161 = and_r(v128, v160);
				v162 = orr_r(v127, v161);
				v163 = bic_r(v128, v162);
				v164 = any(&v163);
				if v164 {
					v167 = (((v96 as u64)) as *const u32).read_unaligned();
					v169 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = id4ba4ad76c7e3da9(cx, fp.wrapping_add(33280), v163, v133, v142, v145, v119, v167);
					v171 = ia437266e32228d99(cx, fp.wrapping_add(33280), v163, v133, v142, v145, v119, v167, v169);
					v172 = cne_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v172, cne_r(v171, splat(4294967294u32 as u32)));
					v176 = and_r(v174, cne_r(v171, splat(4294967293u32 as u32)));
					v180 = ceq_r(and_r(v176, cne_r(v171, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v181 = and_r(v163, v180);
					v182 = orr_r(v162, v181);
					v183 = bic_r(v163, v182);
					v184 = any(&v183);
					if v184 {
						'b18: {
							v187 = (((v149 as u64)) as *const u32).read_unaligned();
							v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v187 as u32), v119), splat(0u32 as u32))));
							v194 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v183, v191), 1);
							v195 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(33280), v183, v133, v194, v167);
							v196 = and_r(v157, splat(268435455u32 as u32));
							v197 = add_r(v195, splat(8u32 as u32));
							v200 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v183, v197), 1);
							v201 = (fp as u64).wrapping_add(23552);
							v202 = v93.wrapping_add(56u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v183, v79, v203);
							v205 = v93.wrapping_add(60u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v183, v79, v206);
							v209 = (((v93.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v183, v79, v209);
							v211 = (fp as u64).wrapping_add(25344);
							i22c34b18c1947f56(cx, fp.wrapping_add(33280), v183, v93, v204, v207, 5u32, v169, 2u32, v210);
							v213 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v213 as u64) as *const u8, (v211 as u64) as *mut u8, 56);
							core::ptr::copy((v213 as u64) as *const u8, (v201 as u64) as *mut u8, 56);
							v217 = (((v211.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v219 = add_r(splat(v169.wrapping_mul(8u32) as u32), v171);
							v221 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v224 = add_r(add_r(splat(v221 as u32), mul_r(splat(128u32 as u32), v219)), splat(8u32 as u32));
							v227 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v183, v224), 1);
							v228 = cne_r(v227, splat(0u32 as u32));
							v229 = i860427cd393c593f(cx, fp.wrapping_add(33280), v183, splat64(v133 as u64), v142, v145, v119, v167);
							v231 = cne_r(v229, splat(4294967295u32 as u32));
							v232 = and_r(v183, v231);
							v233 = any(&v232);
							if v233 {
								v236 = i5c1109a5be80a1f0(cx, fp.wrapping_add(33280), v232, v79, v133, v136, v139, v142, v201, v145, v148, v119, v167, v169);
								v238 = ceq_r(v236, splat(4294967295u32 as u32));
								v239 = and_r(v232, v238);
								v240 = orr_r(v182, v239);
								v241 = bic_r(v232, v240);
								v242 = any(&v241);
								if v242 {
									'b24: {
										v249 = mul_r(splat(4u32 as u32), v236);
										v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
										v255 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v241, v252), 1);
										v256 = cat_w(v255, R([vdupq_n_u32(0); 1]));
										v259 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(1u32 as u32))));
										v262 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v241, v259), 1);
										v265 = add64(v256, sx64(v262));
										v266 = cne_r(v196, splat(268435455u32 as u32));
										v269 = and_r(v266, cne_r(v196, splat(268435454u32 as u32)));
										v270 = and_r(v241, v269);
										v271 = any(&v270);
										if v271 {
											v274 = add_r(splat(5u32 as u32), v171);
											v278 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v93 as u64))) as *const u32, v274.0[r], v270.0[r]) }]);
											v279 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v270, v79, v278);
											(v297, v298) = (v270, 0u32);
											'l23: loop {
												'b35: {
													v299 = any(&v297);
													if v299 {
														v307 = clt_r(splat(v298 as u32), v200);
														v308 = and_r(v297, v307);
														v309 = any(&v308);
														if v309 {
															v312 = i62de482b4bed216a(cx, fp.wrapping_add(33280), v308, v79, v133, v136, v139, v142, v201, v145, v119, v195, v298);
															ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v308, v279, v196, splat(v298 as u32), v312);
															v314 = bic_r(v308, v240);
															v315 = any(&v314);
															if v315 {
																v318 = v298.wrapping_add(1u32);
																(v297, v298) = (v314, v318);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v301 = bic_r(v270, v240);
													v302 = v228;
													v303 = and_r(v301, v302);
													v304 = any(&v303);
													if v304 {
														v321 = i63bfcbd5356f4732(cx, fp.wrapping_add(33280), v303, v79, v133, v142, v201, v145, v119);
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v303, v279, v196, v200, v321);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v326 = eq64(v256, splat64((0i64 as i64) as u64));
												v327 = bic_r(v301, v326);
												v328 = bsl_r(v327, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v330 = lda_u64_o(add64(v279, splat64(600u64 as u64)), v301);
												sta_u32_o(add64(v279, add64(v330, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 1])))), v301, v328);
												i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v301, v279, v196, v328);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v284 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
									v287 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v241, v284), 1);
									v288 = eq64(v256, v265);
									v291 = orr_r(v288, ceq_r(v287, splat(268435455u32 as u32)));
									v292 = and_r(v241, v291);
									v293 = orr_r(v240, v292);
									v294 = bic_r(v241, v293);
									v295 = any(&v294);
									if v295 {
										'b44: {
											v339 = i860427cd393c593f(cx, fp.wrapping_add(35328), v294, splat64(v133 as u64), v142, v145, v119, v167);
											v343 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v339), splat(4u32 as u32))));
											v346 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v294, v343), 1);
											v348 = add_r(splat(5u32 as u32), and_r(v346, splat(7)));
											v352 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v93 as u64))) as *const u32, v348.0[r], v294.0[r]) }]);
											v353 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v294, v79, v352);
											v355 = lt64s(splat64((0i64 as i64) as u64), v256);
											v356 = and_r(v294, v355);
											v357 = any(&v356);
											if v357 {
												(v368, v369) = (v356, 0u32);
												'l43: loop {
													'b57: {
														v370 = any(&v368);
														if v370 {
															v387 = clt_r(splat(v369 as u32), v200);
															v388 = and_r(v368, v387);
															v389 = any(&v388);
															if v389 {
																v392 = i62de482b4bed216a(cx, fp.wrapping_add(33280), v388, v79, v133, v136, v139, v142, v201, v145, v119, v195, v369);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v388, v353, v287, splat(v369 as u32), v392);
																v394 = bic_r(v388, v293);
																v395 = any(&v394);
																if v395 {
																	v398 = v369.wrapping_add(1u32);
																	(v368, v369) = (v394, v398);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v372 = bic_r(v356, v293);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v372, v353, v287, v200, v256);
													v375 = lda_u64(add64(v353, splat64(600u64 as u64)), v372);
													sta_u32_o(add64(v353, add64(v375, cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1])))), v372, splat((-1i64 as i32) as u32));
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v372, v353, v287, splat((-1i64 as i32) as u32));
													v384 = bsl_r(v372, add_r(v287, splat(1u32 as u32)), v287);
													v362 = v384;
													break 'b44;
												}
											} else {
												v362 = v287;
												break 'b44;
											}
										}
										'b59: {
											v364 = lt64s(splat64((0i64 as i64) as u64), v265);
											v365 = and_r(v294, v364);
											v366 = any(&v365);
											if v366 {
												(v405, v406) = (v365, 0u32);
												'l58: loop {
													'b72: {
														v407 = any(&v405);
														if v407 {
															v422 = clt_r(splat(v406 as u32), v200);
															v423 = and_r(v405, v422);
															v424 = any(&v423);
															if v424 {
																v427 = i62de482b4bed216a(cx, fp.wrapping_add(33280), v423, v79, v133, v136, v139, v142, v201, v145, v119, v195, v406);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v423, v353, v362, splat(v406 as u32), v427);
																v429 = bic_r(v423, v293);
																v430 = any(&v429);
																if v430 {
																	v433 = v406.wrapping_add(1u32);
																	(v405, v406) = (v429, v433);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v409 = bic_r(v365, v293);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v409, v353, v362, v200, v265);
													v412 = lda_u64(add64(v353, splat64(600u64 as u64)), v409);
													sta_u32_o(add64(v353, add64(v412, cat_w(mul_r(splat(4u32 as u32), v362), R([vdupq_n_u32(0); 1])))), v409, splat((1i64 as i32) as u32));
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v409, v353, v362, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v403 = orr_r(v293, v294);
										v245 = v403;
										break 'b18;
									} else {
										v245 = v293;
										break 'b18;
									}
								} else {
									v245 = v240;
									break 'b18;
								}
							} else {
								v245 = v182;
								break 'b18;
							}
						}
						v246 = bic_r(v183, v245);
						v247 = any(&v246);
						if v247 {
							v437 = ceq_r(v196, splat(268435455u32 as u32));
							v438 = and_r(v246, v437);
							v439 = orr_r(v245, v438);
							v440 = bic_r(v246, v439);
							v441 = any(&v440);
							if v441 {
								'b38: {
									v444 = (((v149 as u64)) as *const u32).read_unaligned();
									v448 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v444 as u32), v119), splat(2u32 as u32))));
									v451 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v440, v448), 1);
									v453 = v451;
									v454 = id6376222f8be3444(cx, fp.wrapping_add(33280), v440, v133, v142, v145, v119, v167, v169);
									v455 = i28d9d6889b4ec4e6(cx, fp.wrapping_add(33280), v440, v79, v133, v136, v139, v142, v201, v145, v148, v119, v195, v454, v167, v169);
									v457 = and_r(v228, splat(if ((v217 != 0u32)) { u32::MAX } else { 0 }));
									v458 = v457;
									v459 = and_r(v440, v458);
									v460 = any(&v459);
									if v460 {
										v463 = fla((fp as u64).wrapping_add(28160), 128);
										v464 = ia5ee7c6ea6f501d8(cx, fp.wrapping_add(33280), v459, splat64(v79 as u64), splat64(v133 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v201 as u64), splat64(v145 as u64), v119, v195, v463);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v467 = v453;
									v469 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v467.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v470 = and_r(v440, v469);
									v471 = any(&v470);
									if v471 {
										'b60: {
											v473 = (((v202 as u64)) as *const u32).read_unaligned();
											v474 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v470, v79, v473);
											v475 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v79 as u64) as *const u8, (v475 as u64) as *mut u8, 176);
											v477 = mul_r(splat(8u32 as u32), v170);
											v480 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v477, splat(2u32 as u32))));
											v482 = add64(splat64(v142 as u64), cat_w(v480, R([vdupq_n_u32(0); 1])));
											v483 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v470, v480), 1);
											v484 = i71d3eb4107948dc6(cx, fp.wrapping_add(40960), v470, v475, v148, v455, v200, v483);
											v485 = mul_r(splat(8u32 as u32), v196);
											v488 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v488, 1, v470, v170);
											v494 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v494, 1, v470, v484);
											v500 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v500, 1, v470, splat(0u32 as u32));
											v506 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v506, 1, v470, splat(268435455u32 as u32));
											v512 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(4u32 as u32))));
											v514 = add64(splat64(v474 as u64), cat_w(v512, R([vdupq_n_u32(0); 1])));
											v515 = and_r(v470, v458);
											v516 = bic_r(v470, v458);
											v517 = any(&v515);
											if v517 {
												v524 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v515, v480), 1);
												v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v477, splat(1u32 as u32))));
												v530 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v515, v527), 1);
												v532 = i3ca7b91c874004f0(cx, fp.wrapping_add(33280), v515, v79, v524, v484, sub_r(v530, splat(1u32 as u32)));
												v533 = lo::<1, 2>(v532);
												v536 = v533;
												break 'b60;
											} else {
												v536 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v512, 1, v470, bsl_r(v516, splat(0u32 as u32), v536));
											v541 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(5u32 as u32))));
											v543 = add64(splat64(v474 as u64), cat_w(v541, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v541, 1, v470, bsl_r(v516, splat(0u32 as u32), splat(1u32 as u32)));
											v548 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v548, 1, v470, splat(0u32 as u32));
											v554 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v554, 1, v470, splat(0u32 as u32));
											if v517 {
												v559 = (((v205 as u64)) as *const u32).read_unaligned();
												v560 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v515, v79, v559);
												v561 = fla((fp as u64).wrapping_add(28160), 128);
												v563 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
												i3167dad76430062e(cx, fp.wrapping_add(33280), v515, splat64(v79 as u64), splat64(v142 as u64), splat64(v201 as u64), splat64(v560 as u64), v171, v561, v200, splat(if false { u32::MAX } else { 0 }), orr_r(v563, add_r(v196, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v569 = orr_r(v439, v470);
										v520 = v569;
										break 'b54;
									} else {
										v520 = v439;
										break 'b54;
									}
								}
								v521 = bic_r(v440, v520);
								v522 = any(&v521);
								if v522 {
									v571 = add_r(splat(5u32 as u32), v171);
									v575 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v93 as u64))) as *const u32, v571.0[r], v521.0[r]) }]);
									v576 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v521, v79, v575);
									(v579, v580) = (v521, 0u32);
									'l69: loop {
										'b80: {
											v581 = any(&v579);
											if v581 {
												v588 = clt_r(splat(v580 as u32), v200);
												v589 = and_r(v579, v588);
												v590 = any(&v589);
												if v590 {
													v593 = i62de482b4bed216a(cx, fp.wrapping_add(33280), v589, v79, v133, v136, v139, v142, v201, v145, v119, v195, v580);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v589, v576, v196, splat(v580 as u32), v593);
													v595 = bic_r(v589, v520);
													v596 = any(&v595);
													if v596 {
														v599 = v580.wrapping_add(1u32);
														(v579, v580) = (v595, v599);
														continue 'l69;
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
										'b85: {
											v583 = v228;
											v584 = and_r(v521, v583);
											v585 = any(&v584);
											if v585 {
												v605 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v455), splat(2u32 as u32))));
												v608 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v584, v605), 1);
												ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v584, v576, v196, v200, cat_w(sub_r(splat(4294967295u32 as u32), v608), R([vdupq_n_u32(0); 1])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v615 = lda_u64_o(add64(v576, splat64(600u64 as u64)), v521);
											sta_u32_o(add64(v576, add64(v615, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 1])))), v521, v467);
											i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v521, v576, v196, v467);
											v623 = and_r(v521, v458);
											v624 = any(&v623);
											if v624 {
												v626 = (((v205 as u64)) as *const u32).read_unaligned();
												v627 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v623, v79, v626);
												v628 = fla((fp as u64).wrapping_add(28160), 128);
												v629 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v79 as u64) as *const u8, (v629 as u64) as *mut u8, 176);
												v634 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v170), splat(2u32 as u32))));
												v637 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v623, v634), 1);
												v638 = i71d3eb4107948dc6(cx, fp.wrapping_add(40960), v623, v629, v148, v455, v200, v637);
												v639 = cne_r(v638, splat(4294967295u32 as u32));
												v640 = R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
												i3167dad76430062e(cx, fp.wrapping_add(33280), v623, splat64(v79 as u64), splat64(v142 as u64), splat64(v201 as u64), splat64(v627 as u64), v171, v628, v200, v639, orr_r(v640, add_r(v196, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v648 = and_r(v457, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v467.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
										v649 = and_r(v521, v648);
										v650 = any(&v649);
										if v650 {
											v652 = (((v205 as u64)) as *const u32).read_unaligned();
											v653 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v649, v79, v652);
											v654 = (((v202 as u64)) as *const u32).read_unaligned();
											v655 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v649, v79, v654);
											v657 = (((v655.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i8426fd598ab6b13c(cx, fp.wrapping_add(33280), v649, splat64(v653 as u64), splat(v657 as u32), v171, v576, v196);
											return ;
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
						} else {
							return ;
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
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c49a5d7ecebde8e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v53: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v123: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v124: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v181: R<1>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v30 = add_r(a3, splat(4u32 as u32));
		v33 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v2, v30), 1);
		v34 = i1388bd71e9c74a47(cx, fp.wrapping_add(63488), v2, v25, v33);
		v35 = add_r(a3, splat(12u32 as u32));
		v38 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v2, v35), 1);
		v40 = and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v41 = fla((fp as u64).wrapping_add(11008), 280);
		v42 = a0.wrapping_add(200u64);
		v43 = add_r(a2, splat(24u32 as u32));
		v45 = add64(splat64(v27 as u64), cat_w(v43, R([vdupq_n_u32(0); 1])));
		v46 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v2, v43), 1);
		v47 = fla((fp as u64).wrapping_add(19968), 4);
		i8db6c908ce34ad40(cx, fp.wrapping_add(63488), v2, a0, v27, v25, v29, v42, v46, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
		v49 = fla((fp as u64).wrapping_add(82432), 280);
		cpyb((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(82432), &v2, 280);
		v53 = (((v29.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v57 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v53 as u32), a1), splat(2u32 as u32))));
		v60 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v2, v57), 1);
		v62 = i6ff3d19ff721f59c(cx, fp.wrapping_add(63488), v2, v41, a1, v34, v40, v60);
		v64 = ceq_r(v62, splat(4294967295u32 as u32));
		v65 = and_r(v2, v64);
		v66 = bic_r(v2, v65);
		v67 = any(&v66);
		if v67 {
			v69 = ceq_r(v40, splat(4u32 as u32));
			v73 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32))));
			v76 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v66, v73), 1);
			v77 = ceq_r(v76, splat(4294967295u32 as u32));
			v79 = and_r(v69, v77);
			v80 = and_r(v66, v79);
			v81 = orr_r(v65, v80);
			v82 = bic_r(v66, v81);
			v83 = any(&v82);
			if v83 {
				'b10: {
					v88 = v69;
					v89 = and_r(v82, v88);
					v90 = bic_r(v82, v88);
					v91 = any(&v89);
					if v91 {
						v94 = v77;
						v95 = bic_r(v89, v94);
						v96 = any(&v95);
						if v96 {
							v109 = fla((fp as u64).wrapping_add(69376), 80);
							i026a0bc39dc77f50(cx, fp.wrapping_add(72704), v95, a0, v76);
							v111 = fla((fp as u64).wrapping_add(81408), 80);
							cpyb((fp as u64).wrapping_add(69376), (fp as u64).wrapping_add(81408), &v95, 80);
							v114 = ld_u32(((fp as u64).wrapping_add(69376).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v115 = bsl_r(v95, v114, splat(0u32 as u32));
							v99 = v115;
							break 'b10;
						} else {
							v99 = splat(0u32 as u32);
							break 'b10;
						}
					} else {
						v99 = splat(v22 as u32);
						break 'b10;
					}
				}
				v100 = bsl_r(v90, splat(0u32 as u32), v99);
				v101 = fla((fp as u64).wrapping_add(29952), 368);
				v102 = fla((fp as u64).wrapping_add(41728), 4);
				icd09d0cf08406f48(cx, fp.wrapping_add(63488), v82, v41, a1, a3, v34, v62);
				v104 = fla((fp as u64).wrapping_add(98304), 368);
				cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(98304), &v82, 368);
				v107 = iae82c4b4fca10182(cx, fp.wrapping_add(63488), v82, v101);
				(v118, v119, v120) = (v82, v107, splat(0u32 as u32));
				'l11: loop {
					'b16: {
						v121 = any(&v118);
						if v121 {
							v127 = cne_r(v119, splat(4294967295u32 as u32));
							v128 = and_r(v118, v127);
							v129 = any(&v128);
							if v129 {
								'b21: {
									v132 = and_r(v128, v88);
									v133 = any(&v132);
									if v133 {
										'b22: {
											v136 = cge_r(v119, v100);
											v137 = v136;
											v138 = bic_r(v132, v137);
											v139 = any(&v138);
											if v139 {
												v149 = i8592620df8aaf82e(cx, fp.wrapping_add(63488), v138, a0, v76, v119);
												v151 = bsl_r(v138, ceq_r(v149, R([vdupq_n_u32(0); 1])), v136);
												v154 = v151;
												break 'b22;
											} else {
												v154 = v136;
												break 'b22;
											}
										}
										v155 = bsl_r(v132, v154, v69);
										v142 = v155;
										break 'b21;
									} else {
										v142 = v69;
										break 'b21;
									}
								}
								'b27: {
									v143 = v142;
									v144 = and_r(v128, v143);
									v145 = bic_r(v128, v144);
									v146 = bic_r(v145, v81);
									v147 = any(&v146);
									if v147 {
										v157 = if014aa065a913d6a(cx, fp.wrapping_add(63488), v146, v41, a1, a3, v34, v62, v119);
										v159 = ceq_r(v157, R([vdupq_n_u32(0); 1]));
										v160 = and_r(v146, v159);
										v161 = orr_r(v144, v160);
										v162 = bic_r(v146, v161);
										v163 = bic_r(v162, v81);
										v164 = any(&v163);
										if v164 {
											v171 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v163, v43), 1);
											v172 = fla((fp as u64).wrapping_add(53760), 280);
											i97c87657f859da8a(cx, fp.wrapping_add(63488), v163, a0, v27, v25, v29, v42, splat(4294967295u32 as u32), a3, v34, v62, v119, v171);
											cpyb((fp as u64).wrapping_add(53760), (fp as u64).wrapping_add(82432), &v163, 280);
											v176 = ifa1fdd726d0ee1ba(cx, fp.wrapping_add(63488), v163, v172, a1, a2, false, a4, add_r(a5, v120));
											v178 = bsl_r(v163, add_r(v120, v176), v120);
											v167 = v178;
											break 'b27;
										} else {
											v167 = v120;
											break 'b27;
										}
									} else {
										v167 = v120;
										break 'b27;
									}
								}
								v168 = bic_r(v128, v81);
								v169 = any(&v168);
								if v169 {
									v181 = iae82c4b4fca10182(cx, fp.wrapping_add(63488), v168, v101);
									(v118, v119, v120) = (v168, v181, v167);
									continue 'l11;
								} else {
									v123 = v167;
									break 'b16;
								}
							} else {
								v123 = v120;
								break 'b16;
							}
						} else {
							v123 = v120;
							break 'b16;
						}
					}
					v124 = bsl_r(v82, v123, splat(0u32 as u32));
					v86 = v124;
					break 'b5;
				}
			} else {
				v86 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v86 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v86;
}

