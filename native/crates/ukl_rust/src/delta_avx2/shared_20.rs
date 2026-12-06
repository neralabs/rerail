//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39e6df2431277ce8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(38400), v14);
	v69 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(38400), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(38400), v14, v72);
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
				v122 = (words1(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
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
			v137 = i3da52405010071fc(cx, fp.wrapping_add(38400), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i3da52405010071fc(cx, fp.wrapping_add(45056), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = i3da52405010071fc(cx, fp.wrapping_add(38400), v14, v66, v144);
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
								v191 = i943a3875a0a760bb(cx, fp.wrapping_add(38400), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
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
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v204.0[r], v.0[r], o)); } }
							v214 = fla((fp as u64).wrapping_add(22528), 296);
							v215 = fla((fp as u64).wrapping_add(32000), 4);
							v216 = (l64(v214)[first(&v204) & 7] as u64);
							v217 = (l64(v215)[first(&v204) & 7] as u64);
							v218 = ib957fbe7f1d998f5(cx, fp.wrapping_add(38400), v204, v66, v80, v83, v159, v216, v217);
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
							v234 = (l64(v219)[first(&v204) & 7] as u64);
							v235 = (l64(v212)[first(&v204) & 7] as u64);
							v236 = ief9a2f6a8c6d5d46(cx, fp.wrapping_add(38400), v204, v216, v234, v218, v235);
							v237 = (words1(v236)[first(&v204) & 7] as u32);
							(((v233 as u64)) as *mut u32).write_unaligned(v237);
							v239 = v137.wrapping_add(320u64);
							v240 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(8 * r)) }]);
							v241 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v239 as u64)) as *mut u64).write_unaligned(((v241 as u64)));
							v244 = v137.wrapping_add(332u64);
							v245 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(8 * r)) }]);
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
													i75b5a0e5c2315c4b(cx, fp.wrapping_add(38400), v270, v318, a30, a31, a27);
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
													v395 = i3da52405010071fc(cx, fp.wrapping_add(38400), v370, v66, v394);
													v396 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
													v397 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v370) as u64 * 36)) as *const u32).read_unaligned();
													v398 = ic994982f6fc7e67b(cx, fp.wrapping_add(38400), v370, v395, v397);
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
											v414 = (words1(bsl_r(v409, splat(v400.wrapping_add(v411) as u32), splat(4294967295u32 as u32)))[first(&v370) & 7] as u32);
											if any(&v370) { (((v406 as u64)) as *mut u32).write_unaligned(v414); }
											v416 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64))) as *const u8, iota(0), 36);
											v417 = (((fp as u64).wrapping_add(22528).wrapping_add((v375 as u64)).wrapping_add(first(&v409) as u64 * 36)) as *const u32).read_unaligned();
											v419 = (words1(bsl_r(v409, splat(v417 as u32), splat(0u32 as u32)))[first(&v370) & 7] as u32);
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

/// `rx_class`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39fbc4f7e7141e09(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: u64;
	let mut v33: u32;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v62: u32;
	let mut v58: bool;
	'b3: {
		v3 = k;
		v14 = ceq_r(a1, splat(92u32 as u32));
		v15 = and_r(v3, v14);
		v16 = bic_r(v3, v14);
		v17 = any(&v15);
		if v17 {
			(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(10u32);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v23 = any(&v16);
	if v23 {
		'b8: {
			v26 = ceq_r(a1, splat(91u32 as u32));
			v27 = and_r(v16, v26);
			v28 = bic_r(v16, v26);
			v29 = any(&v27);
			if v29 {
				v32 = a0.wrapping_add(44u64);
				v33 = (((v32 as u64)) as *const u32).read_unaligned();
				(((v32 as u64)) as *mut u32).write_unaligned(v33.wrapping_add(1u32));
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(7u32);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v40 = any(&v28);
		if v40 {
			'b15: {
				v43 = ceq_r(a1, splat(93u32 as u32));
				v44 = and_r(v28, v43);
				v45 = bic_r(v28, v43);
				v46 = any(&v44);
				if v46 {
					'b16: {
						v49 = a0.wrapping_add(44u64);
						v50 = (((v49 as u64)) as *const u32).read_unaligned();
						(((v49 as u64)) as *mut u32).write_unaligned(v50.wrapping_sub(1u32));
						v53 = a0.wrapping_add(40u64);
						v54 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v54 == 0u32)) {
							v62 = 0u32;
							break 'b16;
						} else {
							v62 = 9u32;
							break 'b16;
						}
					}
					(((v53 as u64)) as *mut u32).write_unaligned(v62);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v58 = any(&v45);
			if v58 {
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(9u32);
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

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a24613ff568f163(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v55: u32;
	let mut v57: u64;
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
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<1>;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v264: R<1>;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u64;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v304: R<1>;
	v13 = k;
	v55 = 0u32;
	v57 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(27136), v13);
	v67 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v102 = (fp as u64).wrapping_add(19712);
			v103 = v78.wrapping_add(24u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = i3da52405010071fc(cx, fp.wrapping_add(27136), v13, v64, v104);
			v107 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v108 = i3da52405010071fc(cx, fp.wrapping_add(27136), v13, v64, v107);
			v110 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v114 = (((v78.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v115 = i3da52405010071fc(cx, fp.wrapping_add(27136), v13, v64, v114);
			v116 = (fp as u64).wrapping_add(21504);
			i6ae44a80434143d0(cx, fp.wrapping_add(27136), v13, v78, v105, v108, 8u32, v110, v112, v115);
			v118 = (fp as u64).wrapping_add(30720);
			core::ptr::copy((v118 as u64) as *const u8, (v102 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v128 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v13, v130);
			v132 = bic_r(v13, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = i3da52405010071fc(cx, fp.wrapping_add(27136), v132, v64, v136);
				v139 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = i3da52405010071fc(cx, fp.wrapping_add(27136), v132, v64, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v81 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(R([{ let r = 0usize; vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(1u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v78.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = i3da52405010071fc(cx, fp.wrapping_add(27136), v156, v64, v161);
					v163 = i4c32d8f46765f213(cx, fp.wrapping_add(27136), v156, splat64(v137 as u64), v162, v140, v123, v150, 1u32);
					v165 = ceq_r(v163, splat(4294967295u32 as u32));
					v166 = and_r(v156, v165);
					v167 = orr_r(v155, v166);
					v168 = bic_r(v156, v167);
					v169 = any(&v168);
					if v169 {
						'b16: {
							v172 = i69eddf7fcdcea658(cx, fp.wrapping_add(27136), v168, splat64(v137 as u64), v140, v123, v150);
							v173 = v172;
							v174 = and_r(v168, v173);
							v175 = bic_r(v168, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v64, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v57;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v64, v188);
								v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
								v193 = v190;
								break 'b19;
							} else {
								v193 = splat64(v184 as u64);
								break 'b19;
							}
						}
						'b22: {
							v194 = and_r(v149, splat(268435455u32 as u32));
							v195 = v78.wrapping_add(8u64);
							v196 = (((v195 as u64)) as *const u32).read_unaligned();
							v197 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v64, v196);
							v198 = v78.wrapping_add(12u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v64, v199);
							v201 = (((v160 as u64)) as *const u32).read_unaligned();
							v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v64, v201);
							v203 = (((v103 as u64)) as *const u32).read_unaligned();
							v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v168, v64, v203);
							v205 = ie280317f05148633(cx, fp.wrapping_add(27136), v168, splat64(v64 as u64), v137, splat64(v197 as u64), v200, v202, v204, v102, v140, v123, v163, 1u32);
							if v176 {
								v207 = (((v195 as u64)) as *const u32).read_unaligned();
								v208 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v64, v207);
								v209 = (((v198 as u64)) as *const u32).read_unaligned();
								v210 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v64, v209);
								v211 = (((v160 as u64)) as *const u32).read_unaligned();
								v212 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v64, v211);
								v213 = (((v103 as u64)) as *const u32).read_unaligned();
								v214 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v64, v213);
								v216 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v217 = i3da52405010071fc(cx, fp.wrapping_add(27136), v174, v64, v216);
								v218 = idcf87ccf70ec9b9a(cx, fp.wrapping_add(27136), v174, splat64(v64 as u64), v137, splat64(v208 as u64), v210, v212, v214, v102, v140, v123, v163, 1u32, v217, v194);
								v221 = v218;
								break 'b22;
							} else {
								v221 = splat(v55 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v185 {
								v223 = (((v195 as u64)) as *const u32).read_unaligned();
								v224 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v64, v223);
								v225 = (((v198 as u64)) as *const u32).read_unaligned();
								v226 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v64, v225);
								v227 = (((v160 as u64)) as *const u32).read_unaligned();
								v228 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v64, v227);
								v229 = (((v103 as u64)) as *const u32).read_unaligned();
								v230 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v64, v229);
								v232 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v233 = i3da52405010071fc(cx, fp.wrapping_add(27136), v175, v64, v232);
								v234 = idcf87ccf70ec9b9a(cx, fp.wrapping_add(27136), v175, splat64(v64 as u64), v137, splat64(v224 as u64), v226, v228, v230, v102, v140, v123, v163, 1u32, v233, v194);
								v235 = bsl_r(v175, v234, v221);
								v238 = v235;
								break 'b25;
							} else {
								v238 = v221;
								break 'b25;
							}
						}
						v239 = add_r(v194, v238);
						(v241, v242) = (v168, v239);
						'l26: loop {
							'b31: {
								v243 = any(&v241);
								if v243 {
									v254 = clt_r(v242, add_r(v194, v205));
									v255 = and_r(v241, v254);
									v256 = any(&v255);
									if v256 {
										i1e7037d5c4c42d65(cx, fp.wrapping_add(27136), v255, v193, v242);
										v260 = bic_r(v255, v167);
										v261 = any(&v260);
										if v261 {
											v264 = add_r(v242, splat(1u32 as u32));
											(v241, v242) = (v260, v264);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v245 = ceq_r(v172, R([vdupq_n_u32(0); 1]));
								v247 = and_r(v245, cne_r(v238, splat(0u32 as u32)));
								v248 = v247;
								v249 = and_r(v168, v248);
								v250 = any(&v249);
								if v250 {
									v267 = (((v103 as u64)) as *const u32).read_unaligned();
									v268 = i3da52405010071fc(cx, fp.wrapping_add(27136), v249, v64, v267);
									v269 = v268.wrapping_add(328u64);
									v270 = { let mut b = bits(&v249); let mut o = [0; 8]; if b != 0 { let a = [(v269 as u64); 8]; let xs = words1(v238);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v273 = clt_r(add_r(v270, v238), v270);
									v274 = and_r(v249, v273);
									v275 = any(&v274);
									if v275 {
										{ let b = bits(&v274); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v269.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v250 {
									v283 = iad41b16f0d0acaf4(cx, fp.wrapping_add(27136), v249, v137, v163);
									v284 = bsl_r(v249, v283, v247);
									v287 = v284;
									break 'b41;
								} else {
									v287 = v247;
									break 'b41;
								}
							}
							v288 = v287;
							v289 = and_r(v168, v288);
							v290 = any(&v289);
							if v290 {
								v292 = (((v103 as u64)) as *const u32).read_unaligned();
								v293 = i3da52405010071fc(cx, fp.wrapping_add(27136), v289, v64, v292);
								v294 = v293.wrapping_add(376u64);
								v295 = { let mut b = bits(&v289); let mut o = [0; 8]; if b != 0 { let a = [(v294 as u64); 8]; let xs = words1(v238);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v298 = clt_r(add_r(v295, v238), v295);
								v299 = and_r(v289, v298);
								v300 = any(&v299);
								if v300 {
									{ let b = bits(&v299); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v294.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `atoms_append`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a8c9d8e0717ed7a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: u32;
	let mut v89: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: i32;
	let mut v77: i32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v84: u64;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: bool;
	let mut v133: bool;
	let mut v136: bool;
	let mut v91: u32;
	let mut v92: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v98: i32;
	let mut v101: i32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u32;
	let mut v113: i32;
	let mut v116: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v152: u32;
	let mut v142: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v150: bool;
	let mut v153: bool;
	let mut v157: u32;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: bool;
	let mut v173: bool;
	'b3: {
		v3 = k;
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = v23.wrapping_add(((v25.wrapping_add(32u32) as u64)));
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v34 = v23.wrapping_add(((v25.wrapping_add(40u32) as u64)));
		v35 = (((v34 as u64)) as *const u32).read_unaligned();
		v39 = (((v23.wrapping_add(((v25.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = i4b8d9100c388a772(cx, fp.wrapping_add(5120), v3, a1);
		v43 = v23.wrapping_add(((v25.wrapping_add(56u32) as u64)));
		v44 = (((v43 as u64)) as *const u32).read_unaligned();
		v48 = (((v23.wrapping_add(((v25.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v31 >= v48)) {
			v89 = 4294967295u32;
			break 'b3;
		} else {
			v52 = v35.wrapping_add(v40);
			v56 = (((v23.wrapping_add(((v25.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 > v56)) {
				v89 = 4294967295u32;
				break 'b3;
			} else {
				if ((v44 >= v39.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32))) {
					v89 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v69 = (((v23.wrapping_add(((v25.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
						v70 = v69.wrapping_add(v31);
						v71 = v25.wrapping_add(88u32);
						v74 = (((v71 & ((!0u32)))) as i32);
						v77 = (((v23.wrapping_add(((v71 as u64))) as u64)) as *const i32).read_unaligned();
						v81 = ((v74.wrapping_add(v77.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v35);
						v82 = (fp as u64).wrapping_add(3328);
						(((v82 as u64)) as *mut u32).write_unaligned(v27);
						v84 = (fp as u64).wrapping_add(3584);
						v85 = i3f52fae7f0d97a1d(cx, fp.wrapping_add(5120), v3, a1, v82, v84);
						v86 = (words1(v85)[first(&v3) & 7] as u32);
						v87 = (v86 != 0u32);
						if v87 {
							v133 = (v86 != 4294967295u32);
							v136 = v133;
							break 'b10;
						} else {
							v136 = v87;
							break 'b10;
						}
					}
					'b14: {
						if v136 {
							(v91, v92) = (v86, v81);
							'l13: loop {
								'b18: {
									if ((0u32 < v91)) {
										(v140, v141) = (v92, 0u32);
										'l17: loop {
											v142 = v140.wrapping_add(1u32);
											v144 = v23.wrapping_add(((v140 as u64)));
											v145 = (((v84 as u64)) as *const u32).read_unaligned();
											(((v144 as u64)) as *mut u8).write_unaligned(((v145.wrapping_shr(8u32.wrapping_mul(v141) as u32) as u8)));
											v150 = any(&v3);
											if v150 {
												v157 = v141.wrapping_add(1u32);
												if v150 {
													if ((v157 < v91)) {
														(v140, v141) = (v142, v157);
														continue 'l17;
													} else {
														v152 = v142;
														break 'b18;
													}
												} else {
													v152 = v142;
													break 'b18;
												}
											} else {
												v152 = v142;
												break 'b18;
											}
										}
									} else {
										v152 = v92;
										break 'b18;
									}
								}
								v153 = any(&v3);
								if v153 {
									'b29: {
										v165 = i3f52fae7f0d97a1d(cx, fp.wrapping_add(5120), v3, a1, v82, v84);
										v166 = (words1(v165)[first(&v3) & 7] as u32);
										v167 = (v166 != 0u32);
										if v167 {
											v170 = (v166 != 4294967295u32);
											v173 = v170;
											break 'b29;
										} else {
											v173 = v167;
											break 'b29;
										}
									}
									if v173 {
										(v91, v92) = (v166, v152);
										continue 'l13;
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
					v95 = v25.wrapping_add(64u32);
					v96 = (!7u32);
					v98 = (((v95 & v96)) as i32);
					v101 = (((v23.wrapping_add(((v95 as u64))) as u64)) as *const i32).read_unaligned();
					v104 = (v98.wrapping_add(v101.wrapping_mul((8i64 as i32))) as u32);
					v105 = 8u32.wrapping_mul(v31);
					v108 = v23.wrapping_add(((v104.wrapping_add(v105) as u64)));
					v109 = (v52 as u64);
					(((v108 as u64)) as *mut u64).write_unaligned(v109);
					v111 = v25.wrapping_add(72u32);
					v113 = (((v111 & v96)) as i32);
					v116 = (((v23.wrapping_add(((v111 as u64))) as u64)) as *const i32).read_unaligned();
					(((v23.wrapping_add((((((v113.wrapping_add(v116.wrapping_mul((8i64 as i32))) as u32)).wrapping_add(v105)) as u64))) as u64)) as *mut u64).write_unaligned(a2);
					(((v43 as u64)) as *mut u64).write_unaligned(((v44.wrapping_add(1u32) as u64)));
					i4365d63a99ed169a(cx, fp.wrapping_add(5120), v3, a0, v70, a2);
					(((v34 as u64)) as *mut u64).write_unaligned(v109);
					(((v30 as u64)) as *mut u64).write_unaligned(((v31.wrapping_add(1u32) as u64)));
					v89 = v70;
					break 'b3;
				}
			}
		}
	}
	return v89;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a8df730d8cbaf24(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v23: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = id54fa0aab13113c0(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = id54fa0aab13113c0(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aa1e97eea22acd4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i805db827b355d3c4(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aa2152a38a64a92(cx: Cx) {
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
	i2512e51a89deee5d(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac2702be93355fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i4365d63a99ed169a(cx, fp.wrapping_add(3072), v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac720949f6f5758(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v64: R<1>;
	let mut v79: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v87: R<1>;
	'b4: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i0f5f79440767c67c(cx, fp.wrapping_add(5120), v3, a0, a1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v26, v19, 0u32, v22, splat(5u32 as u32), 0u64);
			v34 = add_r(splat(v30 as u32), (lo::<1, 2>(v31)));
			v35 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v26, v19, 0u32, v22, splat(3u32 as u32), 0u64);
			v38 = add_r(v34, (lo::<1, 2>(v35)));
			(v43, v44, v45) = (v26, v34, v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v54 = clt_r(v44, v45);
						v55 = and_r(v43, v54);
						v56 = any(&v55);
						if v56 {
							'b14: {
								v60 = R([{ let r = 0usize; vshlq_u32(add_r(v44, v45).0[r], vdupq_n_s32(-1)) }]);
								if ((v21 != 0u64)) {
									{ let b = bits(&v55); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v67 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v55, v17, 0u32, v60, splat(1u32 as u32), 0u64);
							v71 = clt_r((lo::<1, 2>(v67)), a2);
							v72 = and_r(v55, v71);
							v73 = bic_r(v55, v71);
							v75 = bsl_r(v72, add_r(v60, splat(1u32 as u32)), v44);
							v76 = bsl_r(v73, v60, v45);
							v77 = bic_r(v55, v25);
							(v43, v44, v45) = (v77, v75, v76);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v48 = clt_r(v44, v38);
					v49 = v48;
					v50 = and_r(v26, v49);
					v51 = any(&v50);
					if v51 {
						v79 = ica071c308dd8474e(cx, fp.wrapping_add(6656), v50, v17, 0u32, v44, splat(1u32 as u32), 0u64);
						v83 = bsl_r(v50, ceq_r((lo::<1, 2>(v79)), a2), v48);
						v86 = v83;
						break 'b15;
					} else {
						v86 = v48;
						break 'b15;
					}
				}
				v87 = bsl_r(v26, v86, splat(if false { u32::MAX } else { 0 }));
				v41 = v87;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ae55a64e67bcd7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v557: u64;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v559: u64;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: i32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v170: bool;
	let mut v150: R<2>;
	let mut v558: u64;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v560: u64;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v163: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v227: u64;
	let mut v207: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v224: R<1>;
	let mut v243: u64;
	let mut v255: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v561: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v388: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v390: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v401: R<2>;
	let mut v562: u64;
	let mut v403: R<2>;
	let mut v405: u32;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v413: bool;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v392: u32;
	let mut v393: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v433: u32;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v321: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: u64;
	let mut v334: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v349: u32;
	let mut v380: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: u64;
	let mut v506: R<1>;
	let mut v352: u32;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: R<2>;
	let mut v543: u64;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v551: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		v36 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((v36 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v36 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = fla((fp as u64).wrapping_add(9472), 4);
		v557 = (fp as u64).wrapping_add(9472);
		v87 = fla((fp as u64).wrapping_add(10240), 4);
		i782543cc916a8b7a(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), v35);
		v89 = fla((fp as u64).wrapping_add(31232), 4);
		cpyw((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(31232), &v3, 24);
		cpyw((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(31232), &v3, 24);
		v93 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
		v95 = cne_r(ld_u8((((fp as u64).wrapping_add(10240).wrapping_add(640u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
		v96 = fla((fp as u64).wrapping_add(11008), 4);
		v559 = (fp as u64).wrapping_add(11008);
		v97 = fla((fp as u64).wrapping_add(11776), 4);
		i782543cc916a8b7a(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), v51);
		cpyw((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(31232), &v3, 24);
		cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(31232), &v3, 24);
		v102 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11776).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = splat(if v85 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v72 {
					v117 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
					v110 = v117;
					break 'b16;
				} else {
					v110 = splat(if v72 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v110 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v111 = v110;
		v112 = bic_r(v3, v111);
		v113 = bsl_r(v112, splat(0u32 as u32), v102);
		if v72 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v72;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
			v127 = v124;
			break 'b24;
		} else {
			v127 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v129 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v130 = (v129 as u32);
	(v132, v133, v134) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v135 = any(&v132);
			if v135 {
				v138 = clt_r(v133, v106);
				v139 = and_r(v132, v138);
				v140 = any(&v139);
				if v140 {
					'b35: {
						v143 = ic76ba1c2ceb5b494(cx, fp.wrapping_add(18944), v139, splat64(a0 as u64), v557, v133);
						v144 = cne_r(v143, splat(4294967295u32 as u32));
						v145 = v144;
						v146 = and_r(v139, v145);
						v147 = any(&v146);
						if v147 {
							v150 = fla((fp as u64).wrapping_add(14336), 4);
							v558 = (fp as u64).wrapping_add(14336);
							v151 = i244113a289154f63(cx, fp.wrapping_add(18944), v146, splat64(a0 as u64), a1, a2, v143, v558);
							v153 = bsl_r(v146, cne_r(v151, splat((0i64 as i32) as u32)), v144);
							v156 = v153;
							break 'b35;
						} else {
							v156 = v144;
							break 'b35;
						}
					}
					v157 = v156;
					v158 = bic_r(v139, v157);
					v161 = bsl_r(v139, add_r(v134, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32))), v134);
					if v140 {
						v163 = add_r(v133, splat(a7 as u32));
						(v132, v133, v134) = (v139, v163, v161);
						continue 'l25;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v161);
						break 'b30;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
					break 'b30;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v113);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b47: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((fp as u64).wrapping_add(14336), 4);
							v560 = (fp as u64).wrapping_add(14336);
							v190 = ic190bd86fc736c19(cx, fp.wrapping_add(18944), v183, splat64(a0 as u64), v559, splat64(v51 as u64), v188, v167, v560);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								'b51: {
									if v85 {
										v207 = 1u32;
										break 'b51;
									} else {
										v207 = 0u32;
										break 'b51;
									}
								}
								v209 = bsl_r(v196, add_r(v168, splat(v207 as u32)), v168);
								v210 = v127;
								v211 = and_r(v196, v210);
								v212 = any(&v211);
								if v212 {
									v215 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v217 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v218 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v219 = i93301380f8426f97(cx, fp.wrapping_add(18944), v211, a0, v35, v215, v217, v218, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v130);
									v221 = bsl_r(v211, add_r(v169, v219), v169);
									(v202, v203) = (v209, v221);
									break 'b47;
								} else {
									(v202, v203) = (v209, v169);
									break 'b47;
								}
							} else {
								(v202, v203) = (v168, v169);
								break 'b47;
							}
						}
						if v184 {
							v224 = add_r(v167, splat(a7 as u32));
							(v166, v167, v168, v169) = (v183, v224, v202, v203);
							continue 'l30;
						} else {
							(v172, v173) = (v203, v202);
							break 'b38;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b38;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b38;
				}
			}
			'b50: {
				v174 = i8e40625a592b06d0(cx, fp.wrapping_add(18944), v3, v172, a6, a7, a8);
				v175 = i8e40625a592b06d0(cx, fp.wrapping_add(18944), v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b54: {
						v227 = a9.wrapping_add(0u64);
						if v72 {
							v238 = ic994982f6fc7e67b(cx, fp.wrapping_add(18944), v178, a3, v174);
							v241 = v238;
							break 'b54;
						} else {
							v241 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v227 as u64)) as *mut u32).write_unaligned(v241);
						v243 = a9.wrapping_add(4u64);
						if v85 {
							v245 = ic994982f6fc7e67b(cx, fp.wrapping_add(18944), v178, a5, v175);
							v248 = v245;
							break 'b62;
						} else {
							v248 = 4294967295u32;
							break 'b62;
						}
					}
					(((v243 as u64)) as *mut u32).write_unaligned(v248);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v232 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v233 = fla((fp as u64).wrapping_add(14336), 4);
			v235 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let v = splat(v235 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			(v251, v252, v253, v254) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v255 = any(&v251);
					if v255 {
						v258 = clt_r(splat(v252 as u32), v106);
						v259 = and_r(v251, v258);
						v260 = any(&v259);
						if v260 {
							'b70: {
								v263 = add_r(splat(v252 as u32), a6);
								v264 = fla((fp as u64).wrapping_add(15872), 4);
								v561 = (fp as u64).wrapping_add(15872);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v259, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v267 = clt_r(v263, v106);
								v268 = and_r(v259, v267);
								v269 = bic_r(v259, v267);
								v270 = any(&v268);
								if v270 {
									v273 = ic76ba1c2ceb5b494(cx, fp.wrapping_add(18944), v268, splat64(a0 as u64), v557, v263);
									v276 = v273;
									break 'b70;
								} else {
									v276 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v277 = bsl_r(v269, splat(4294967295u32 as u32), v276);
								v279 = cne_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v259, v279);
								v281 = bic_r(v259, v279);
								v282 = any(&v280);
								if v282 {
									v284 = i244113a289154f63(cx, fp.wrapping_add(18944), v280, splat64(a0 as u64), a1, a2, v277, v561);
									v287 = v284;
									break 'b78;
								} else {
									v287 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v288 = bsl_r(v281, splat((0i64 as i32) as u32), v287);
								v289 = fla((fp as u64).wrapping_add(16640), 8);
								v290 = cne_r(v288, splat((0i64 as i32) as u32));
								v291 = v290;
								v292 = bic_r(v259, v291);
								v293 = bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32));
								v294 = fla((fp as u64).wrapping_add(16896), 8);
								i75b5a0e5c2315c4b(cx, fp.wrapping_add(18944), v259, v293, a6, a7, a8);
								v296 = fla((fp as u64).wrapping_add(22016), 8);
								cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(22016), &v259, 8);
								v299 = fla((fp as u64).wrapping_add(17152), 8);
								v303 = and_r(v290, ceq_r(v288, splat(v130 as u32)));
								v304 = bic_r(v259, v303);
								v305 = bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32));
								v306 = fla((fp as u64).wrapping_add(17408), 8);
								i75b5a0e5c2315c4b(cx, fp.wrapping_add(18944), v259, v305, a6, a7, a8);
								cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(22016), &v259, 8);
								v312 = and_r(v290, splat(if ((v232 != 4294967295u32)) { u32::MAX } else { 0 }));
								v313 = and_r(v259, v312);
								v314 = any(&v313);
								if v314 {
									'b90: {
										if v314 {
											v342 = a1.wrapping_add(32u64);
											v343 = (((v342 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v343)) {
												v321 = 0u32;
												'l95: loop {
													v322 = add_r(splat(v232 as u32), v253);
													v323 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v324 = add_r(v322, v323);
													v325 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
													v326 = ibcc5c47fffe10d12(cx, fp.wrapping_add(18944), v313, a0, v325, v277, splat(v321 as u32));
													i5226601468a40f67(cx, fp.wrapping_add(18944), v313, a3, v324, splat(v321 as u32), v326);
													if v314 {
														v349 = v321.wrapping_add(1u32);
														if v314 {
															v352 = (((v342 as u64)) as *const u32).read_unaligned();
															if ((v349 < v352)) {
																v321 = v349;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v329 = add_r(splat(v232 as u32), v253);
									v330 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v331 = add_r(v329, v330);
									v333 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v334 = mul_r(splat(4u32 as u32), v331);
									{ let i = words1(v334); stj_u32(v313, v288, |j| ((0u64.wrapping_add((v333 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i573aee0fb2be9325(cx, fp.wrapping_add(20480), v313, a3, v331, v288);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v318 = and_r(v259, v303);
								v319 = any(&v318);
								if v319 {
									v358 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v359 = add_r(v254, v358);
									v360 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v362 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v363 = ibcc5c47fffe10d12(cx, fp.wrapping_add(18944), v318, a0, v360, v277, splat(v362 as u32));
									v365 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v359));
									{ let i = words1(v365); stj_u64(v318, v363, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v371 = fla((fp as u64).wrapping_add(16644), 8);
							v372 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v374 = bsl_r(v259, add_r(v253, v372), v253);
							v375 = fla((fp as u64).wrapping_add(17156), 8);
							v376 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v378 = bsl_r(v259, add_r(v254, v376), v254);
							if v260 {
								v380 = v252.wrapping_add(a7);
								(v251, v252, v253, v254) = (v259, v380, v374, v378);
								continue 'l55;
							} else {
								(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v374, v378);
								break 'b65;
							}
						} else {
							(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v253, v254);
							break 'b65;
						}
					} else {
						(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v253, v254);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v388 = any(&v383);
						if v388 {
							v396 = clt_r(splat(v384 as u32), v113);
							v397 = and_r(v383, v396);
							v398 = any(&v397);
							if v398 {
								'b79: {
									v401 = fla((fp as u64).wrapping_add(15616), 4);
									v562 = (fp as u64).wrapping_add(15616);
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v397, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v397, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
									v403 = fla((fp as u64).wrapping_add(15872), 4);
									v405 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v407 = ic190bd86fc736c19(cx, fp.wrapping_add(18944), v397, splat64(a0 as u64), v559, splat64(v51 as u64), v405, add_r(splat(v384 as u32), a6), v562);
									{ let v = v407; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v397, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v409 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v410 = ceq_r(v409, splat((1i64 as i32) as u32));
									v412 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v413 = (v412 != 0u32);
									v414 = and_r(v410, splat(1));
									v417 = cne_r(v414, splat(((v413 as i32)) as u32));
									v418 = bic_r(v397, v417);
									v420 = bsl_r(v418, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v421 = v127;
									v422 = and_r(v397, v421);
									v423 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v426 = and_r(v127, cne_r(v423, splat((0i64 as i32) as u32)));
									v427 = and_r(v397, v426);
									v428 = bic_r(v397, v426);
									v429 = any(&v427);
									if v429 {
										v433 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v435 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v436 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v438 = i93301380f8426f97(cx, fp.wrapping_add(18944), v427, a0, v35, v433, v435, v436, v420, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v130);
										v441 = v438;
										break 'b79;
									} else {
										v441 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v443 = bsl_r(v428, splat(0u32 as u32), v441);
									v444 = fla((fp as u64).wrapping_add(16640), 8);
									if v85 {
										v446 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v448 = bsl_r(v397, cne_r(v446, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v451 = v448;
										break 'b87;
									} else {
										v451 = splat(if v85 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v452 = v451;
									v453 = bic_r(v397, v452);
									v454 = bsl_r(v453, splat(0u32 as u32), splat(1u32 as u32));
									v455 = fla((fp as u64).wrapping_add(16896), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(18944), v397, v454, a6, a7, a8);
									v457 = fla((fp as u64).wrapping_add(22016), 8);
									cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(22016), &v397, 8);
									v460 = fla((fp as u64).wrapping_add(17152), 8);
									v461 = v443;
									v462 = fla((fp as u64).wrapping_add(17408), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(18944), v397, v461, a6, a7, a8);
									cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(22016), &v397, 8);
									v466 = fla((fp as u64).wrapping_add(17920), 8);
									v467 = v420;
									v470 = ceq_r(v467, splat(v130 as u32));
									v471 = bic_r(v397, v470);
									v472 = bsl_r(v471, splat(0u32 as u32), v461);
									v473 = fla((fp as u64).wrapping_add(18176), 4);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(18944), v397, v472, a6, a7, a8);
									cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(22016), &v397, 8);
									if v85 {
										v478 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v480 = bsl_r(v397, cne_r(v478, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v483 = v480;
										break 'b97;
									} else {
										v483 = splat(if v85 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v484 = v483;
									v485 = and_r(v397, v484);
									v486 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v489 = and_r(v483, cne_r(v486, splat(4294967295u32 as u32)));
									v490 = and_r(v397, v489);
									v491 = any(&v490);
									if v491 {
										v493 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v494 = add_r(v493, v385);
										v495 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v496 = add_r(v494, v495);
										v497 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										i5226601468a40f67(cx, fp.wrapping_add(18944), v490, a5, v496, splat(0u32 as u32), v497);
										v499 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v500 = add_r(v499, v385);
										v501 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v502 = add_r(v500, v501);
										v503 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)) }]);
										v505 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v506 = mul_r(splat(4u32 as u32), v502);
										{ let i = words1(v506); stj_u32(v490, v503, |j| ((0u64.wrapping_add((v505 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i573aee0fb2be9325(cx, fp.wrapping_add(20480), v490, a5, v502, v503);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v516 = cne_r(v461, splat(0u32 as u32));
									v517 = and_r(v397, v516);
									v518 = any(&v517);
									if v518 {
										'b114: {
											v521 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v523 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v524 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											if ((v232 != 4294967295u32)) {
												v543 = a3;
												break 'b114;
											} else {
												v543 = 0u64;
												break 'b114;
											}
										}
										v544 = add_r(splat(v232 as u32), v386);
										v545 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v546 = add_r(v544, v545);
										v547 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
										v549 = i93301380f8426f97(cx, fp.wrapping_add(18944), v517, a0, v35, v521, v523, v524, v467, v543, v546, a4, add_r(v387, v547), v130);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v528 = fla((fp as u64).wrapping_add(16644), 8);
								v529 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v531 = bsl_r(v397, add_r(v385, v529), v385);
								v532 = fla((fp as u64).wrapping_add(17156), 8);
								v533 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v535 = bsl_r(v397, add_r(v386, v533), v386);
								v536 = fla((fp as u64).wrapping_add(17924), 8);
								v537 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
								v539 = bsl_r(v397, add_r(v387, v537), v387);
								if v398 {
									v551 = v384.wrapping_add(a7);
									(v383, v384, v385, v386, v387) = (v397, v551, v531, v535, v539);
									continue 'l65;
								} else {
									v390 = v539;
									break 'b73;
								}
							} else {
								v390 = v387;
								break 'b73;
							}
						} else {
							v390 = v387;
							break 'b73;
						}
					}
					v392 = (words1(v390)[first(&v3) & 7] as u32);
					v393 = i4109037fd033426d(cx, fp.wrapping_add(18944), v3, a4, v392, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aee9c49262a8f5d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v28: R<2>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v246: u64;
	let mut v51: R<2>;
	let mut v247: u64;
	let mut v53: R<2>;
	let mut v248: u64;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v244: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v199: R<2>;
	let mut v249: u64;
	let mut v201: R<2>;
	let mut v251: u64;
	let mut v203: R<2>;
	let mut v250: u64;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i41f8526287891bb6(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v17 = i1b531290b0a3d5fd(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((fp as u64).wrapping_add(11264), 4);
								v246 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(11520), 4);
								v247 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(11776), 4);
								v248 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = i8f2646b37f31602f(cx, fp.wrapping_add(14848), v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 1])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = i1b531290b0a3d5fd(cx, fp.wrapping_add(14848), v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = i046929bec2f13ebb(cx, fp.wrapping_add(14848), v82, a0, a1, splat(v31 as u32), v246, v247);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = if1e0e535834c3920(cx, fp.wrapping_add(14848), v94, a0, a1, splat(v31 as u32), v25, v248);
									v98 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((fp as u64).wrapping_add(12544), 8);
															{ let o = ld64n((fp as u64).wrapping_add(12544) as u64); st64n((fp as u64).wrapping_add(12544) as u64, bsl_w(v132, splat64((0i64 as i64) as u64), o)); }
															v138 = i97c2080dc1580aaf(cx, fp.wrapping_add(14848), v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v146 = i86ac6b2dc79bb5ea(cx, fp.wrapping_add(14848), v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 1])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v157 = i8c5833de0e31c869(cx, fp.wrapping_add(14848), v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 1])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v178 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = if1e0e535834c3920(cx, fp.wrapping_add(14848), v185, a0, a1, splat(v31 as u32), a3, v248);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(12800), 4);
														v249 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(13056), 4);
														v251 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(13312), 4);
														v250 = (fp as u64).wrapping_add(13312);
														{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
														v205 = i41f8526287891bb6(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32));
														v206 = i5751fe95cb6ed622(cx, fp.wrapping_add(14848), v195, v205, v189, v249);
														v207 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														v208 = iac6da448260c0291(cx, fp.wrapping_add(14848), v195, a0, v179, v206, v207, v250);
														v209 = i8d08a793c650f64e(cx, fp.wrapping_add(14848), v195, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
														v210 = i911d141dd7bf1132(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32), v179, v189, v209, v251);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = i83e385296a72f8ab(cx, fp.wrapping_add(14848), v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `po_key_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b2db4800fbce8f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
					continue 'l1;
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

