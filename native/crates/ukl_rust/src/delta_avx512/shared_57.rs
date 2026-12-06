//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd4be8ccf36397cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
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
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: u32;
	let mut v132: R<1>;
	let mut v159: bool;
	let mut v165: bool;
	let mut v161: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v218: R<2>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v237: u64;
	let mut v238: u64;
	let mut v239: u64;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v253: i64;
	let mut v257: R<1>;
	let mut v216: bool;
	let mut v202: u32;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v204: u32;
	let mut v264: R<2>;
	let mut v266: u64;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v272: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v276: u32;
	let mut v288: bool;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v400: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v319: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v379: u32;
	let mut v392: R<2>;
	let mut v394: u64;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: u32;
	let mut v401: R<1>;
	let mut v402: u64;
	let mut v462: bool;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v408: R<1>;
	let mut v421: R<1>;
	let mut v414: u32;
	let mut v415: u64;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v419: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v343: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: u64;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v360: R<1>;
	let mut v427: u64;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: u32;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v443: u32;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v361: R<2>;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v449: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: u32;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v371: u32;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v486: R<2>;
	let mut v489: u64;
	let mut v490: u32;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v501: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v503: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v526: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v518: u32;
	v14 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	if2ba272eb9ff867c(cx, fp.wrapping_add(34816), v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ibe6d247a837ab50d(cx, fp.wrapping_add(34816), v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = iac6657bd4d719089(cx, fp.wrapping_add(34816), v14, a5, a3, v72);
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
			v137 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34816), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(41472), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34816), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156, v157, v158) = (0u32, splat(v47 as u32), splat(v47 as u32), 4294967295u32);
			'l14: loop {
				'b19: {
					v159 = any(&v14);
					if v159 {
						v165 = ((v155 < v153));
						if v165 {
							'b24: {
								v168 = add_r(splat(v155 as u32), a30);
								v169 = clt_r(v168, splat(v153 as u32));
								v170 = v169;
								v171 = and_r(v14, v170);
								v172 = any(&v171);
								if v172 {
									v178 = bsl_r(v171, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v156);
									v182 = add_r(v178, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(0u32 as u32))));
									v185 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v171, v182), 1);
									v187 = bsl_r(v171, ceq_r(v185, splat(4294967295u32 as u32)), v169);
									(v190, v191) = (v187, v178);
									break 'b24;
								} else {
									(v190, v191) = (v169, v156);
									break 'b24;
								}
							}
							'b32: {
								v192 = v190;
								v193 = and_r(v14, v192);
								v194 = bic_r(v14, v192);
								v196 = bsl_r(v194, splat(4294967295u32 as u32), bsl_r(v193, v168, v157));
								v197 = i52197e8af4494860(cx, fp.wrapping_add(34816), v14, v196, a30, a31, a27);
								if ((v197 < v158)) {
									v202 = v197;
									break 'b32;
								} else {
									v202 = v158;
									break 'b32;
								}
							}
							if v159 {
								v204 = v155.wrapping_add(a31);
								(v155, v156, v157, v158) = (v204, v191, v196, v202);
								continue 'l14;
							} else {
								v161 = v202;
								break 'b19;
							}
						} else {
							v161 = v158;
							break 'b19;
						}
					} else {
						v161 = v158;
						break 'b19;
					}
				}
				'b27: {
					if ((v161 != 4294967295u32)) {
						v208 = cne_r(a30, splat(0u32 as u32));
						v209 = and_r(v14, v208);
						v210 = bic_r(v14, v209);
						v211 = any(&v210);
						if v211 {
							v218 = fla((fp as u64).wrapping_add(29184), 4);
							stj_u32(v210, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(29184)).wrapping_add(j as u64 * 4)) as *mut u8);
							v220 = (fp as u64).wrapping_add(22528);
							v221 = (fp as u64).wrapping_add(28928);
							v222 = i69891663f603e1ce(cx, fp.wrapping_add(34816), v210, v66, v80, v83, v161, v220, v221);
							v223 = fla((fp as u64).wrapping_add(29696), 136);
							zrob((fp as u64).wrapping_add(29696), &v210, 136);
							zro(at((fp as u64).wrapping_add(29696), iota(0), 136), &v210, 32);
							stj_u32(v210, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(29696)).wrapping_add(j as u64 * 136)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(29728), 136);
							zro(at((fp as u64).wrapping_add(29728), iota(0), 136), &v210, 32);
							stj_u32(v210, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(29728)).wrapping_add(j as u64 * 136)) as *mut u8);
							v230 = fla((fp as u64).wrapping_add(29760), 136);
							zro(at((fp as u64).wrapping_add(29760), iota(0), 136), &v210, 64);
							stj_u64(v210, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(29760)).wrapping_add(j as u64 * 136)) as *mut u8);
							v233 = fla((fp as u64).wrapping_add(29824), 136);
							stj_u8(v210, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(29824)).wrapping_add(j as u64 * 136)) as *mut u8);
							v235 = fla((fp as u64).wrapping_add(29828), 136);
							stj_u32(v210, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(29828)).wrapping_add(j as u64 * 136)) as *mut u8);
							v237 = v137.wrapping_add(328u64);
							v238 = (l64(v223)[first(&v210) & 15] as u64);
							v239 = (l64(v218)[first(&v210) & 15] as u64);
							v240 = i2531e8ce928e76ce(cx, fp.wrapping_add(34816), v210, v220, v238, v222, v239);
							v241 = (words1(v240)[first(&v210) & 15] as u32);
							(((v237 as u64)) as *mut u32).write_unaligned(v241);
							v243 = v137.wrapping_add(320u64);
							v244 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(29184)) as *const u32).add(16 * r))));
							v245 = (((fp as u64).wrapping_add(29184).wrapping_add(first(&v210) as u64 * 4)) as *const u32).read_unaligned();
							(((v243 as u64)) as *mut u64).write_unaligned(((v245 as u64)));
							v248 = v137.wrapping_add(332u64);
							v249 = (((v221 as u64)) as *const u32).read_unaligned();
							(((v248 as u64)) as *mut u32).write_unaligned(v249);
							v251 = v137.wrapping_add(344u64);
							v252 = (fp as u64).wrapping_add(22696);
							v253 = (((v252 as u64)) as *const i64).read_unaligned();
							(((v251 as u64)) as *mut i64).write_unaligned(v253);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v257 = orr_r(v209, v210);
							(v214, v215) = (v49, v257);
							break 'b27;
						} else {
							(v214, v215) = (v210, v209);
							break 'b27;
						}
					} else {
						(v214, v215) = (v14, v49);
						break 'b27;
					}
				}
				v216 = any(&v214);
				if v216 {
					'b38: {
						if v216 {
							(v262, v263) = (v214, 0u32);
							'l37: loop {
								v264 = fla((fp as u64).wrapping_add(22528), 32);
								v266 = ((v263 as u64)).wrapping_mul(4u64);
								stj_u32(v262, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v266 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
								v269 = bic_r(v262, v215);
								v270 = any(&v269);
								if v270 {
									v276 = v263.wrapping_add(1u32);
									if v270 {
										if ((v276 < 8u32)) {
											(v262, v263) = (v269, v276);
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
					v272 = bic_r(v214, v215);
					(v284, v285, v286, v287) = (0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
					'l41: loop {
						'b50: {
							v288 = any(&v272);
							if v288 {
								v294 = ((v284 < v153));
								if v294 {
									'b56: {
										v297 = add_r(splat(v284 as u32), a30);
										if v288 {
											(v300, v301, v302, v303) = (v285, 0u32, v286, v287);
											'l55: loop {
												'b67: {
													v305 = clt_r(v297, splat(v153 as u32));
													v306 = and_r(v272, v305);
													v307 = bic_r(v272, v305);
													v308 = any(&v306);
													if v308 {
														v319 = bsl_r(v306, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v300);
														v323 = add_r(v319, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v297), splat(v301 as u32))));
														v326 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v306, v323), 1);
														v327 = bsl_r(v306, v326, v302);
														(v330, v331) = (v327, v319);
														break 'b67;
													} else {
														(v330, v331) = (v302, v300);
														break 'b67;
													}
												}
												'b77: {
													v332 = bsl_r(v307, splat(0u32 as u32), v330);
													v333 = fla((fp as u64).wrapping_add(24576), 8);
													v334 = fla((fp as u64).wrapping_add(24832), 8);
													ib5fd447b4e1423c6(cx, fp.wrapping_add(34816), v272, v332, a30, a31, a27);
													v336 = fla((fp as u64).wrapping_add(37888), 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(37888), &v272, 8);
													cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(24832), &v272, 8);
													if v308 {
														v343 = bsl_r(v306, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v303);
														v347 = add_r(v343, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v297), splat(v301 as u32))));
														v349 = add64(splat64(v137 as u64), cat_w(v347, R([vdupq_n_u32(0); 1])));
														v350 = fla((fp as u64).wrapping_add(22528), 32);
														v352 = ((v301 as u64)).wrapping_mul(4u64);
														v354 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v352 as u64))) as *const u8, iota(0), 32);
														v355 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 8);
														{ let i = words1(v347); stj_u32(v306, add_r(v354, v355), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v360 = v343;
														break 'b77;
													} else {
														v360 = v303;
														break 'b77;
													}
												}
												v361 = fla((fp as u64).wrapping_add(22528), 32);
												v363 = ((v301 as u64)).wrapping_mul(4u64);
												v364 = add64(v361, splat64(v363 as u64));
												v365 = fla((fp as u64).wrapping_add(24580), 8);
												v366 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 8);
												v367 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v363 as u64))) as *const u8, iota(0), 32);
												stj_u32(v272, add_r(v367, v366), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v363 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
												if v288 {
													v371 = v301.wrapping_add(1u32);
													if v288 {
														if ((v371 < 8u32)) {
															(v300, v301, v302, v303) = (v331, v371, v332, v360);
															continue 'l55;
														} else {
															(v310, v311, v312) = (v331, v332, v360);
															break 'b56;
														}
													} else {
														(v310, v311, v312) = (v331, v332, v360);
														break 'b56;
													}
												} else {
													(v310, v311, v312) = (v331, v332, v360);
													break 'b56;
												}
											}
										} else {
											(v310, v311, v312) = (v285, v286, v287);
											break 'b56;
										}
									}
									if v288 {
										v379 = v284.wrapping_add(a31);
										(v284, v285, v286, v287) = (v379, v310, v311, v312);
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
							v290 = and_r(v272, v94);
							v291 = any(&v290);
							if v291 {
								'b65: {
									if v291 {
										(v386, v387, v388, v389, v390, v391) = (v290, 0u32, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v392 = fla((fp as u64).wrapping_add(22528), 32);
												v394 = ((v387 as u64)).wrapping_mul(4u64);
												v395 = add64(v392, splat64(v394 as u64));
												v396 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
												v397 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v386) as u64 * 32)) as *const u32).read_unaligned();
												if ((v397 == 0u32)) {
													v408 = bsl_r(v386, splat(0u32 as u32), v388);
													v421 = v408;
													break 'b74;
												} else {
													v414 = (((base_on(&v386, (v80.wrapping_add((((4u32.wrapping_add(v387) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v415 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34816), v386, v66, v414);
													v416 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
													v417 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v386) as u64 * 32)) as *const u32).read_unaligned();
													v418 = ib575f023f39a1ef9(cx, fp.wrapping_add(34816), v386, v415, v417);
													v419 = bsl_r(v386, splat(v418 as u32), v388);
													v421 = v419;
													break 'b74;
												}
											}
											if any(&v386) { (((a28.wrapping_add(v394) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v386)] as u32)); }
											v427 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v387)) as u64)));
											v429 = ceq_r(v421, splat(4294967295u32 as u32));
											v430 = and_r(v386, v429);
											v431 = bic_r(v386, v429);
											v432 = bsl_r(v430, splat(4294967295u32 as u32), v389);
											v433 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
											v434 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v431) as u64 * 32)) as *const u32).read_unaligned();
											v436 = bsl_r(v431, add_r(v421, splat(v434 as u32)), v432);
											v437 = (words1(v436)[first(&v386) & 15] as u32);
											if any(&v386) { (((v427 as u64)) as *mut u32).write_unaligned(v437); }
											v439 = bsl_r(v430, splat(0u32 as u32), v390);
											v440 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64))) as *const u8, iota(0), 32);
											v441 = (((fp as u64).wrapping_add(22528).wrapping_add((v394 as u64)).wrapping_add(first(&v431) as u64 * 32)) as *const u32).read_unaligned();
											v442 = bsl_r(v431, splat(v441 as u32), v439);
											v443 = (words1(v442)[first(&v386) & 15] as u32);
											v445 = bsl_r(v386, add_r(v391, splat(v443 as u32)), v391);
											v446 = bic_r(v386, v215);
											v447 = any(&v446);
											if v447 {
												v449 = v387.wrapping_add(1u32);
												if v447 {
													if ((v449 < 8u32)) {
														(v386, v387, v388, v389, v390, v391) = (v446, v449, v421, v436, v442, v445);
														continue 'l64;
													} else {
														v400 = v445;
														break 'b65;
													}
												} else {
													v400 = v445;
													break 'b65;
												}
											} else {
												v400 = v445;
												break 'b65;
											}
										}
									} else {
										v400 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v401 = bic_r(v290, v215);
								v402 = v137.wrapping_add(336u64);
								if any(&v401) { (((v402 as u64)) as *mut u64).write_unaligned((l64(cat_w(v400, R([vdupq_n_u32(0); 1])))[last(&v401)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v457, v458, v459, v460, v461) = (v272, a30, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
						'l66: loop {
							v462 = any(&v457);
							if v462 {
								v465 = clt_r(v458, splat(v153 as u32));
								v466 = and_r(v457, v465);
								v467 = any(&v466);
								if v467 {
									'b87: {
										if v467 {
											(v472, v473, v474, v475, v476) = (v466, v459, 0u32, v460, v461);
											'l86: loop {
												'b98: {
													v479 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v480 = bsl_r(v472, splat(v479 as u32), v473);
													v483 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v458), splat(v474 as u32)));
													v484 = add_r(v480, v483);
													v486 = add64(splat64(v137 as u64), cat_w(v484, R([vdupq_n_u32(0); 1])));
													v489 = a28.wrapping_add((((v474 as u64)).wrapping_mul(4u64)));
													v490 = (((base_on(&v472, (v489 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v490 == 4294967295u32)) {
														v501 = bsl_r(v472, splat(4294967295u32 as u32), v475);
														(v512, v513) = (v501, v476);
														break 'b98;
													} else {
														v503 = (((base_on(&v472, (v489 as u64)) as u64)) as *const u32).read_unaligned();
														v504 = bsl_r(v472, splat(v479 as u32), v476);
														v505 = add_r(v504, v483);
														v508 = ld_u32(base_on(&v472, 0u64.wrapping_add((v137 as u64))), ix_on(v472, v505), 1);
														v510 = bsl_r(v472, add_r(splat(v503 as u32), v508), v475);
														(v512, v513) = (v510, v504);
														break 'b98;
													}
												}
												{ let i = words1(v484); stj_u32(v472, v512, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v515 = bic_r(v472, v215);
												v516 = any(&v515);
												if v516 {
													v518 = v474.wrapping_add(1u32);
													if v516 {
														if ((v518 < 8u32)) {
															(v472, v473, v474, v475, v476) = (v515, v480, v518, v512, v513);
															continue 'l86;
														} else {
															(v493, v494, v495) = (v480, v512, v513);
															break 'b87;
														}
													} else {
														(v493, v494, v495) = (v480, v512, v513);
														break 'b87;
													}
												} else {
													(v493, v494, v495) = (v480, v512, v513);
													break 'b87;
												}
											}
										} else {
											(v493, v494, v495) = (v459, v460, v461);
											break 'b87;
										}
									}
									v496 = bic_r(v466, v215);
									v497 = any(&v496);
									if v497 {
										v526 = add_r(v458, splat(a31 as u32));
										(v457, v458, v459, v460, v461) = (v496, v526, v493, v494, v495);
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

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd6f8ac17276dc2b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i38fc9467294f1e3c(cx, fp.wrapping_add(2048), v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i9ffb79fd0fa787f8(cx, fp.wrapping_add(0), v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `k0_pass_docs_items_n`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd805c28f3babbf4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = ifb8ac3a607b61b54(cx, fp.wrapping_add(14848), v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdb868ac9909be8a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdbfbcf3dbbf51b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((fp as u64).wrapping_add(7936), 352);
			v24 = fla((fp as u64).wrapping_add(19200), 352);
			i6b4740961ec64ecd(cx, fp.wrapping_add(31232), v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((fp as u64).wrapping_add(60928), 352);
			cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19200), &v0, 352);
			v29 = i85411455be2e16af(cx, fp.wrapping_add(31232), v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), splat(v19 as u32), v34);
								v55 = fla((fp as u64).wrapping_add(37632), 80);
								i13449615d9048c8f(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), v54);
								v57 = fla((fp as u64).wrapping_add(49664), 80);
								cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v50, 80);
								v59 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, a3);
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v63, splat64(a0 as u64), splat(v19 as u32), v34);
									i13449615d9048c8f(cx, fp.wrapping_add(40960), v63, splat64(a0 as u64), v67);
									cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v63, 80);
									v70 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, a4), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v79, splat64(a0 as u64), splat(v19 as u32), v34);
									i13449615d9048c8f(cx, fp.wrapping_add(40960), v79, splat64(a0 as u64), v82);
									cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v79, 80);
									v85 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, cat_w(a5, R([vdupq_n_u32(0); 1]))), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v95, splat64(a0 as u64), splat(v19 as u32), v34);
									i13449615d9048c8f(cx, fp.wrapping_add(40960), v95, splat64(a0 as u64), v98);
									cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v95, 80);
									v101 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<1, 2>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = i85411455be2e16af(cx, fp.wrapping_add(31232), v111, v23);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v114, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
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
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdc380c6d56923b3(cx: Cx) {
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
	idb24b0dac3ff31cb(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdfb38926da4d569(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v100: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v101: u64;
	let mut v67: R<2>;
	let mut v102: u64;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = id1da2dcbad34314b(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = iba872d9382e8d1f0(cx, fp.wrapping_add(18944), v23, a0, a3, a4);
			v27 = fla((fp as u64).wrapping_add(15616), 80);
			i0fb6a01d49108bcc(cx, fp.wrapping_add(18944), v23, a0, v26);
			v29 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i2d34457fe18b1ecb(cx, fp.wrapping_add(18944), v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((fp as u64).wrapping_add(7168), 4);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v100 = v47.wrapping_shl(5u64 as u32);
						v48 = add64(v45, splat64(v100 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = iba872d9382e8d1f0(cx, fp.wrapping_add(18944), v36, a0, a3, a4);
						v51 = fla((fp as u64).wrapping_add(15616), 80);
						i0fb6a01d49108bcc(cx, fp.wrapping_add(18944), v36, a0, v50);
						v53 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i2d34457fe18b1ecb(cx, fp.wrapping_add(18944), v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let v: R<2> = v56; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v36, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v36, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla((fp as u64).wrapping_add(7168), 4);
			v101 = (fp as u64).wrapping_add(7168);
			v67 = fla((fp as u64).wrapping_add(8192), 4);
			v102 = (fp as u64).wrapping_add(8192);
			v68 = i1530eb9e824971d7(cx, fp.wrapping_add(9216), v36, a0, v65, v101, v102);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r))));
				v88 = ib79f82d60b64de57(cx, fp.wrapping_add(9216), v74, a0, v87);
				v89 = fla((fp as u64).wrapping_add(8320), 4);
				v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r))));
				v94 = lda_u32_o(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife09586dd00454a7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i37d6c4c24989fafc(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i180b3e9fff172ce0(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife14674008bc48c5(cx: Cx) {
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
	i4a17408ca8769174(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife3e62195b164d02(cx: Cx) {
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
	id24b7741db560116(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife3e9bf58afad457(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32, a4: i32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a2);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(200u64);
				v33 = (fp as u64).wrapping_add(9728);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 48);
				v35 = (fp as u64).wrapping_add(9760);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (fp as u64).wrapping_add(9764);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = i6edf19e9c2d056ec(cx, fp.wrapping_add(9728), v0, v15, a2, a3, a4);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `merge_stats_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife85186cd999eaff(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	if2ba272eb9ff867c(cx, fp.wrapping_add(54784), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(71680);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ibe6d247a837ab50d(cx, fp.wrapping_add(54784), v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = iac6657bd4d719089(cx, fp.wrapping_add(54784), v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(27648);
			iebc0905816ff92cb(cx, fp.wrapping_add(54784), v7, v53, v67, v70, false);
			v125 = (fp as u64).wrapping_add(74240);
			core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
			core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v130 = (fp as u64).wrapping_add(34304);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(54784), v7, v53, v132);
			v134 = (fp as u64).wrapping_add(36352);
			ib6f89b729b1e0310(cx, fp.wrapping_add(54784), v7, v133, v129);
			v136 = (fp as u64).wrapping_add(57856);
			core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
			core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ifb8ac3a607b61b54(cx, fp.wrapping_add(54784), v7, v53, v139);
			v141 = (fp as u64).wrapping_add(38656);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ifb8ac3a607b61b54(cx, fp.wrapping_add(54784), v7, v53, v143);
			v145 = (fp as u64).wrapping_add(54784);
			core::ptr::copy((v130 as u64) as *const u8, (v145 as u64) as *mut u8, 64);
			v147 = (((v145 as u64)) as *const u64).read_unaligned();
			v149 = (((v147.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = (fp as u64).wrapping_add(41984);
			i1d79a193ccc6d78c(cx, fp.wrapping_add(54784), v7, v144, v122, v149);
			v152 = (fp as u64).wrapping_add(80384);
			core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 104);
			core::ptr::copy((v150 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
			v155 = fla((fp as u64).wrapping_add(45312), 280);
			i434d62ef76179bb8(cx, fp.wrapping_add(54784), v7, v122, v140);
			v157 = fla((fp as u64).wrapping_add(78848), 280);
			cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(78848), &v7, 280);
			i414b733c508f5024(cx, fp.wrapping_add(54784), v7, v140, v141, v155, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife9f1935861e5f21(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v156: u32;
	let mut v186: R<1>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 1]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v43 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<1, 2>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v70, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 1]));
				v75 = shlv64(v73, and_r(lo::<1, 2>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 1]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v57);
					v99 = lo::<1, 2>(v98);
					(v102, v103, v104, v105, v106) = (v89, 0u32, v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(splat(v103 as u32), v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v121 = v103.wrapping_mul(776u32);
										v122 = add_r(v47, splat(v121 as u32));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i10f1dad40c23b643(cx, fp.wrapping_add(4608), v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v156 = v103.wrapping_add(1u32);
										(v102, v103, v104, v105, v106) = (v140, v156, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v159 = add_r(v54, splat(1u32 as u32));
								{ let i = words1(v48); stj_u32(v112, v159, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v161 = add_r(v28, splat(4u32 as u32));
								v163 = add64(splat64(a0 as u64), cat_w(v161, R([vdupq_n_u32(0); 1])));
								v164 = R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-2))));
								v168 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v164, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v74), splat(63)));
								v170 = cat_w(and_r(v159, splat(3)), R([vdupq_n_u32(0); 1]));
								v175 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v164), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v61);
								v178 = bsl_w(v112, add64(v168, mul64(v170, v175)), v62);
								{ let i = words1(v161); stj_u32(v112, (lo::<1, 2>(v178)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v183, v184) = (v175, v178);
								break 'b21;
							} else {
								(v183, v184) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v186 = add_r(v54, splat(1u32 as u32));
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v186, v82, v85, v98, v110, v111, v109, v183, v184);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v189 = add_r(v28, splat(0u32 as u32));
				v191 = add64(splat64(a0 as u64), cat_w(v189, R([vdupq_n_u32(0); 1])));
				v192 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v189), 1);
				{ let i = words1(v189); stj_u32(v67, add_r(v192, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v198 = v195;
				break 'b12;
			} else {
				v198 = v66;
				break 'b12;
			}
		}
		return v198;
	}
}

/// `i128_sub`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifed3c9b59e7c37e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: i64;
	let mut v12: i64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v21: u32;
	let mut v24: i64;
	let mut v25: u64;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v13 = v7.wrapping_sub(v8);
		v14 = (v10 as u64);
		v16 = v14.wrapping_sub(((v12 as u64)));
		if ((v7 < v8)) {
			v21 = 1u32;
			break 'b3;
		} else {
			v21 = 0u32;
			break 'b3;
		}
	}
	v24 = (v16.wrapping_sub(((v21 as u64))) as i64);
	v25 = (fp as u64).wrapping_add(1536);
	(((v25.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v25.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v24);
	return ;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff03fcca81ce3350(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v1 = k;
		v11 = i98f7a2669996635e(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v20);
			v34 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `sk_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5fdf08cc1a36db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64) {
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: i32;
	let mut v20: u32;
	let mut v26: i32;
	let mut v27: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_shr(8u64 as u32) & 255u64)) as u32);
		v15 = a0.wrapping_add(336u64);
		v18 = v15.wrapping_add((((v14 as u64)).wrapping_mul(4u64)));
		v19 = (((v18 as u64)) as *const i32).read_unaligned();
		v20 = (v19 as u32);
		if ((((a1 & 1u64)) == 0u64)) {
			v26 = (1i64 as i32);
			break 'b3;
		} else {
			v26 = (-1i64 as i32);
			break 'b3;
		}
	}
	v27 = (v26 as u32);
	(((v18 as u64)) as *mut i32).write_unaligned(((v20.wrapping_add(v27.wrapping_mul(((a2 as u32)))) as i32)));
	return ;
}

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7923b7605f1a9a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v68: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v107: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v100: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v150: R<1>;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v182: bool;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v184: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v230: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: R<1>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v15 = false;
	v19 = 0i64;
	v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a1 as u64)) as *const u64).read_unaligned();
	v24 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v32 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v33 = v32.wrapping_sub(1u32);
	v35 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), a2));
	v38 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v35), 1);
	v39 = add_r(a2, splat(1u32 as u32));
	v40 = idf2d98631ff72a4c(cx, fp.wrapping_add(34304), v3, v21, v33);
	(v42, v43) = (v3, a2);
	'l1: loop {
		'b6: {
			v44 = any(&v42);
			if v44 {
				'b7: {
					v46 = cgt_r(v43, splat(0u32 as u32));
					v47 = v46;
					v48 = and_r(v42, v47);
					v49 = any(&v48);
					if v49 {
						v54 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), sub_r(v43, splat(1u32 as u32))));
						v57 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v48, v54), 1);
						v58 = i26f378a73bc1e09e(cx, fp.wrapping_add(34304), v48, splat64(a0 as u64), splat64(v40 as u64), splat(v33 as u32), v57, v38);
						v59 = bsl_r(v48, v58, v46);
						v62 = v59;
						break 'b7;
					} else {
						v62 = v46;
						break 'b7;
					}
				}
				v63 = v62;
				v64 = and_r(v42, v63);
				v65 = any(&v64);
				if v65 {
					v68 = bsl_r(v64, sub_r(v43, splat(1u32 as u32)), v43);
					(v42, v43) = (v64, v68);
					continue 'l1;
				} else {
					(v71, v72, v73) = (v3, v39, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v71, v72, v73) = (v3, v39, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b15: {
						v77 = (((v22.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v78 = bsl_r(v71, splat(v77 as u32), v73);
						v79 = clt_r(v72, v78);
						v80 = v79;
						v81 = and_r(v71, v80);
						v82 = any(&v81);
						if v82 {
							v86 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v72));
							v89 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v81, v86), 1);
							v90 = i26f378a73bc1e09e(cx, fp.wrapping_add(34304), v81, splat64(a0 as u64), splat64(v40 as u64), splat(v33 as u32), v89, v38);
							v91 = bsl_r(v81, v90, v79);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v79;
							break 'b15;
						}
					}
					v95 = v94;
					v96 = and_r(v71, v95);
					v97 = any(&v96);
					if v97 {
						v100 = bsl_r(v96, add_r(v72, splat(1u32 as u32)), v72);
						(v71, v72, v73) = (v96, v100, v78);
						continue 'l6;
					} else {
						(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v107 = any(&v103);
					if v107 {
						v115 = clt_r(v104, v72);
						v116 = and_r(v103, v115);
						v117 = any(&v116);
						if v117 {
							v120 = cne_r(v104, a2);
							v121 = v120;
							v122 = and_r(v116, v121);
							v124 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), v104));
							v127 = ld_u32(base_on(&v122, 0u64.wrapping_add((v22 as u64))), ix_on(v122, v124), 1);
							v130 = and_r(v120, ceq_r(v127, splat(1u32 as u32)));
							v131 = and_r(v116, v130);
							v132 = bsl_r(v131, splat(if false { u32::MAX } else { 0 }), v105);
							v133 = orr_r(v106, v131);
							v134 = bic_r(v116, v133);
							v135 = any(&v134);
							if v135 {
								v138 = add_r(v104, splat(1u32 as u32));
								(v103, v104, v105, v106) = (v134, v138, v132, v133);
								continue 'l14;
							} else {
								(v109, v110) = (v133, v132);
								break 'b22;
							}
						} else {
							(v109, v110) = (v106, v105);
							break 'b22;
						}
					} else {
						(v109, v110) = (v106, v105);
						break 'b22;
					}
				}
				'b28: {
					v111 = bic_r(v3, v109);
					v112 = any(&v111);
					if v112 {
						v141 = fla((fp as u64).wrapping_add(10240), 352);
						v142 = fla((fp as u64).wrapping_add(21504), 352);
						i17a8a6179047007a(cx, fp.wrapping_add(34304), v111, a0, v28, v30, v38, v40, v33);
						v144 = fla((fp as u64).wrapping_add(64000), 352);
						cpyb((fp as u64).wrapping_add(21504), (fp as u64).wrapping_add(64000), &v111, 352);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(21504), &v111, 352);
						v147 = i85411455be2e16af(cx, fp.wrapping_add(34304), v111, v141);
						(v152, v153, v154, v155, v156) = (v111, v147, splat64(v19 as u64), v109, v110);
						'l27: loop {
							'b33: {
								v157 = any(&v152);
								if v157 {
									v165 = cne_r(v153, splat(4294967295u32 as u32));
									v166 = and_r(v152, v165);
									v167 = any(&v166);
									if v167 {
										v170 = i897101ba1ce75b4a(cx, fp.wrapping_add(44032), v166, a0, v28, v153);
										v171 = fla((fp as u64).wrapping_add(40704), 80);
										i0fb6a01d49108bcc(cx, fp.wrapping_add(44032), v166, a0, v170);
										v173 = fla((fp as u64).wrapping_add(52736), 80);
										cpyb((fp as u64).wrapping_add(40704), (fp as u64).wrapping_add(52736), &v166, 80);
										v175 = i2d34457fe18b1ecb(cx, fp.wrapping_add(44032), v166, v171, v153, splat(v33 as u32));
										v176 = bsl_w(v166, v175, v154);
										(v179, v180, v181) = (v166, v43, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v182 = any(&v179);
												if v182 {
													v194 = clt_r(v180, v72);
													v197 = and_r(v194, ceq_r(v181, R([vdupq_n_u32(0); 1])));
													v198 = and_r(v179, v197);
													v199 = any(&v198);
													if v199 {
														'b44: {
															v202 = mul_r(splat(4u32 as u32), v180);
															v203 = add_r(splat(v26 as u32), v202);
															v206 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v198, v203), 1);
															v207 = cne_r(v206, splat(1u32 as u32));
															v208 = v207;
															v209 = and_r(v198, v208);
															v210 = any(&v209);
															if v210 {
																v213 = add_r(splat(v24 as u32), v202);
																v216 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v209, v213), 1);
																v217 = ib2a69ba8524e02f1(cx, fp.wrapping_add(34304), v209, a0, v216, v33);
																v219 = bsl_r(v209, eq64(v217, v176), v207);
																v222 = v219;
																break 'b44;
															} else {
																v222 = v207;
																break 'b44;
															}
														}
														v223 = bsl_r(v198, v222, v181);
														v224 = bic_r(v198, v155);
														v225 = any(&v224);
														if v225 {
															v227 = add_r(v180, splat(1u32 as u32));
															(v179, v180, v181) = (v224, v227, v223);
															continue 'l34;
														} else {
															v184 = v223;
															break 'b39;
														}
													} else {
														v184 = v181;
														break 'b39;
													}
												} else {
													v184 = v181;
													break 'b39;
												}
											}
											v185 = bic_r(v166, v155);
											v187 = ceq_r(v184, R([vdupq_n_u32(0); 1]));
											v188 = and_r(v185, v187);
											v189 = bsl_r(v188, splat(if false { u32::MAX } else { 0 }), v156);
											v190 = orr_r(v155, v188);
											v191 = bic_r(v166, v190);
											v192 = any(&v191);
											if v192 {
												v230 = i85411455be2e16af(cx, fp.wrapping_add(34304), v191, v141);
												(v152, v153, v154, v155, v156) = (v191, v230, v176, v190, v189);
												continue 'l27;
											} else {
												(v159, v160) = (v190, v189);
												break 'b33;
											}
										}
									} else {
										(v159, v160) = (v155, v156);
										break 'b33;
									}
								} else {
									(v159, v160) = (v155, v156);
									break 'b33;
								}
							}
							v161 = bic_r(v111, v159);
							v162 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), v160);
							v150 = v162;
							break 'b28;
						}
					} else {
						v150 = v110;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8aaf5e1644254b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i3672ea096e0ad785(cx, fp.wrapping_add(2048), v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i207757caffb87281(cx, fp.wrapping_add(0), v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff971b8398337cfd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v20: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v236: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v238: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: bool;
	let mut v61: bool;
	let mut v47: u32;
	let mut v79: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v240: u64;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v242: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v107: u64;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v198: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v204: R<1>;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v230: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v21 = (0u32 < a1);
		if v21 {
			v23 = 0u32;
			'l3: loop {
				v24 = fla((fp as u64).wrapping_add(18944), 4);
				v25 = (v23 as u64);
				v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
				v28 = fla((fp as u64).wrapping_add(19200), 4);
				i707e7234f4efc1a1(cx, fp.wrapping_add(19968), v3, v27, a2);
				v30 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(23552), &v3, 8);
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v33 = fla((fp as u64).wrapping_add(1536), 4);
				v34 = v25.wrapping_mul(4u64);
				v236 = v34.wrapping_shl(5u64 as u32);
				v35 = add64(v33, splat64(v236 as u64));
				v36 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let v = v36; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v38 = fla((fp as u64).wrapping_add(9984), 4);
				v238 = v34.wrapping_shl(5u64 as u32);
				v39 = add64(v38, splat64(v238 as u64));
				v40 = fla((fp as u64).wrapping_add(19072), 4);
				v41 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let v = v41; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v238 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v238 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v43 = any(&v3);
				if v43 {
					v47 = v23.wrapping_add(1u32);
					if v43 {
						if ((v47 < a1)) {
							v23 = v47;
							continue 'l3;
						} else {
							(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v61 = any(&v55);
			if v61 {
				if v21 {
					(v63, v64, v65) = (v55, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v66 = fla((fp as u64).wrapping_add(1536), 4);
							v67 = (v64 as u64);
							v68 = v67.wrapping_mul(4u64);
							v240 = v68.wrapping_shl(5u64 as u32);
							v69 = add64(v66, splat64(v240 as u64));
							v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
							v71 = fla((fp as u64).wrapping_add(9984), 4);
							v242 = v68.wrapping_shl(5u64 as u32);
							v73 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v242 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
							v74 = clt_r(v70, v73);
							v75 = v74;
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								'b32: {
									v93 = ceq_r(v65, splat(4294967295u32 as u32));
									v94 = v93;
									v95 = bic_r(v76, v94);
									v96 = any(&v95);
									if v96 {
										v107 = a0.wrapping_add(v67.wrapping_mul(80u64));
										v108 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
										v109 = cat_w(v65, R([vdupq_n_u32(0); 1]));
										v111 = add64(splat64(a0 as u64), mul64(v109, splat64(80u64 as u64)));
										v112 = mul64(v109, splat64(4u64 as u64));
										v114 = lda_u32(add64(v66, shl64(v112, (5u64 as u32) % 64)), v95);
										v115 = if248b9a52003c44e(cx, fp.wrapping_add(19968), v95, splat64(v107 as u64), v108, v111, v114);
										v116 = bsl_r(v95, v115, v93);
										v119 = v116;
										break 'b32;
									} else {
										v119 = v93;
										break 'b32;
									}
								}
								v120 = bsl_r(v76, v119, v74);
								v99 = v120;
								break 'b26;
							} else {
								v99 = v74;
								break 'b26;
							}
						}
						v100 = v99;
						v101 = and_r(v63, v100);
						v102 = bsl_r(v101, splat(v64 as u32), v65);
						v103 = bic_r(v63, v56);
						v104 = any(&v103);
						if v104 {
							v122 = v64.wrapping_add(1u32);
							if v104 {
								if ((v122 < a1)) {
									(v63, v64, v65) = (v103, v122, v102);
									continue 'l16;
								} else {
									v79 = v102;
									break 'b13;
								}
							} else {
								v79 = v102;
								break 'b13;
							}
						} else {
							v79 = v102;
							break 'b13;
						}
					}
				} else {
					v79 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v80 = bic_r(v55, v56);
			v82 = ceq_r(v79, splat(4294967295u32 as u32));
			v83 = and_r(v80, v82);
			v84 = bsl_r(v83, v57, v58);
			v85 = orr_r(v56, v83);
			v86 = bic_r(v80, v85);
			v87 = any(&v86);
			if v87 {
				'b29: {
					v130 = fla((fp as u64).wrapping_add(1536), 4);
					v131 = cat_w(v79, R([vdupq_n_u32(0); 1]));
					v132 = mul64(v131, splat64(4u64 as u64));
					v133 = add64(v130, shl64(v132, (5u64 as u32) % 64));
					v134 = lda_u32(v133, v86);
					{ let v = add_r(v134, splat(1u32 as u32)); sta_u32(v133, v86, v); }
					v138 = add64(splat64(a0 as u64), mul64(v131, splat64(80u64 as u64)));
					v140 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v86, v79), 80), R([vdupq_n_u32(0); 1]));
					v141 = v140;
					v142 = and_r(v86, v141);
					v143 = any(&v142);
					if v143 {
						'b35: {
							v152 = fla((fp as u64).wrapping_add(19968), 80);
							cpy(at((fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v79, 80), &v142, 80);
							v154 = fla((fp as u64).wrapping_add(20028), 80);
							v155 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v157 = ceq_r(v155, splat(4294967295u32 as u32));
							v158 = and_r(v142, v157);
							v159 = bic_r(v142, v157);
							v160 = bsl_w(v158, splat64((0i64 as i64) as u64), v59);
							v161 = any(&v159);
							if v161 {
								v173 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v174 = i2d34457fe18b1ecb(cx, fp.wrapping_add(23552), v159, v152, v134, v173);
								v175 = bsl_w(v159, v174, v160);
								v178 = v175;
								break 'b35;
							} else {
								v178 = v160;
								break 'b35;
							}
						}
						v179 = bsl_w(v142, v178, v60);
						v181 = bsl_r(v142, ne64(v179, a2), v140);
						(v164, v165, v166) = (v181, v178, v179);
						break 'b29;
					} else {
						(v164, v165, v166) = (v140, v59, v60);
						break 'b29;
					}
				}
				v167 = v164;
				v168 = and_r(v86, v167);
				v169 = bic_r(v86, v168);
				v170 = bic_r(v169, v85);
				v171 = any(&v170);
				if v171 {
					v183 = i16887cb3eebc64e1(cx, fp.wrapping_add(19968), v170, a0, v79, a2, v134);
					v184 = v183;
					v185 = and_r(v170, v184);
					v186 = orr_r(v168, v185);
					v187 = bic_r(v170, v186);
					v188 = bic_r(v187, v85);
					v189 = any(&v188);
					if v189 {
						'b47: {
							if ((a3 != 0u64)) {
								(v200, v201) = (v188, 0u32);
								'l46: loop {
									'b52: {
										v202 = any(&v200);
										if v202 {
											v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v79), 80);
											v218 = clt_r(splat(v201 as u32), v216);
											v219 = and_r(v200, v218);
											v220 = any(&v219);
											if v220 {
												v223 = add_r(a4, v57);
												v224 = i2d34457fe18b1ecb(cx, fp.wrapping_add(19968), v219, v138, v134, splat(v201 as u32));
												ie240f68871c3129d(cx, fp.wrapping_add(19968), v219, a3, v223, v201, v224);
												v226 = bic_r(v219, v85);
												v227 = any(&v226);
												if v227 {
													v230 = v201.wrapping_add(1u32);
													(v200, v201) = (v226, v230);
													continue 'l46;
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
									v204 = add_r(a4, v57);
									v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v207 = mul_r(splat(4u32 as u32), v204);
									{ let i = words1(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i8f15ad8e50234a18(cx, fp.wrapping_add(21504), v188, a3, v204, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v198 = bsl_r(v188, add_r(v57, splat(1u32 as u32)), v57);
						(v146, v147, v148) = (v198, v165, v166);
						break 'b23;
					} else {
						(v146, v147, v148) = (v57, v165, v166);
						break 'b23;
					}
				} else {
					(v146, v147, v148) = (v57, v165, v166);
					break 'b23;
				}
			} else {
				(v146, v147, v148) = (v57, v59, v60);
				break 'b23;
			}
		}
		v149 = bic_r(v55, v85);
		v150 = any(&v149);
		if v150 {
			(v55, v56, v57, v58, v59, v60) = (v149, v85, v146, v84, v147, v148);
			continue 'l4;
		} else {
			return v84;
		}
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc0d880ad30aafa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v60: bool;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v158: bool;
	let mut v164: u32;
	let mut v165: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v192: u32;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v211: u32;
	let mut v213: u32;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v262: u32;
	let mut v264: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v291: R<1>;
	let mut v295: R<1>;
	let mut v293: R<1>;
	let mut v270: R<1>;
	let mut v272: u32;
	let mut v274: R<1>;
	let mut v276: u32;
	let mut v279: u64;
	let mut v280: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v304: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v296: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v349: u64;
	let mut v346: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v347: bool;
	let mut v360: R<1>;
	let mut v362: u32;
	v18 = k;
	v48 = 0u32;
	v50 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(24064), v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (fp as u64).wrapping_add(40960);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = ibe6d247a837ab50d(cx, fp.wrapping_add(24064), v18, a5, a3, a27);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v83 = iac6657bd4d719089(cx, fp.wrapping_add(24064), v18, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v83).wrapping_mul(16u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v18, v120);
			v122 = bic_r(v18, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b19: {
						'b14: {
							v134 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v136 == 4u32)) {
								break 'b14;
							} else {
								if ((v136 == 3u32)) {
									break 'b14;
								} else {
									(v156, v157) = (v129, v128);
									break 'b19;
								}
							}
						}
						v141 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v129, v73, v141);
						v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v148 = i26bf367cc1e72c2e(cx, fp.wrapping_add(24064), v129, v98, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v144)) as u64)));
						if ((!v148)) {
							v160 = orr_r(v128, v129);
							(v156, v157) = (v50, v160);
							break 'b19;
						} else {
							if v130 {
								v164 = (((v87.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v165 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v129, v73, v164);
								(((v165.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v136 == 3u32)) {
									return ;
								} else {
									(v156, v157) = (v129, v128);
									break 'b19;
								}
							} else {
								(v156, v157) = (v129, v128);
								break 'b19;
							}
						}
					}
					v158 = any(&v156);
					if v158 {
						v174 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v175 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v156, v73, v174);
						v177 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v178 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v156, v73, v177);
						v179 = v178.wrapping_add(352u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						if ((v180 == 0u32)) {
							return ;
						} else {
							v185 = v178.wrapping_add(356u64);
							v186 = (((v185 as u64)) as *const u32).read_unaligned();
							if ((v186 != 0u32)) {
								return ;
							} else {
								if v158 {
									v192 = (((v178.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									if ((v192 != 0u32)) {
										(((v185 as u64)) as *mut u32).write_unaligned(1u32);
										return ;
									} else {
										if v158 {
											'b39: {
												if v158 {
													(v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v156, 0u32, splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l38: loop {
														'b46: {
															v211 = v134.wrapping_mul(8u32).wrapping_add(v202);
															v213 = (((base_on(&v201, (v175.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v219 = (((base_on(&v201, (v175.wrapping_add(((v213.wrapping_add(128u32.wrapping_mul(v211)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v221 = bsl_r(v201, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }), v203);
															v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
															v224 = and_r(v201, v223);
															v225 = bic_r(v201, v224);
															v226 = bic_r(v225, v157);
															v227 = any(&v226);
															if v227 {
																'b51: {
																	v240 = (((v87.wrapping_add((((2u32.wrapping_add(v202) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v241 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v226, v73, v240);
																	v243 = (((v241.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																	v245 = bsl_r(v226, splat(if ((v243 == 810440018u32)) { u32::MAX } else { 0 }), v204);
																	v246 = v245;
																	v247 = and_r(v226, v246);
																	v248 = bic_r(v226, v246);
																	v249 = any(&v247);
																	if v249 {
																		'b56: {
																			v262 = (((v241.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v264 = (((v241.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v262 < v264)) {
																				v291 = bsl_r(v247, splat(v262 as u32), v205);
																				v295 = v291;
																				break 'b56;
																			} else {
																				v293 = bsl_r(v247, splat(v264 as u32), v205);
																				v295 = v293;
																				break 'b56;
																			}
																		}
																		v296 = bsl_r(v247, v295, v206);
																		(v268, v269) = (v296, v295);
																		break 'b51;
																	} else {
																		(v268, v269) = (v206, v205);
																		break 'b51;
																	}
																}
																v270 = bsl_r(v248, splat(0u32 as u32), v268);
																v272 = (((base_on(&v247, (v241.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
																v274 = bsl_r(v248, splat(0u32 as u32), bsl_r(v247, splat(v272 as u32), v207));
																v276 = 384u32.wrapping_add(8u32.wrapping_mul(v202));
																v279 = v178.wrapping_add(((v276.wrapping_add(4u32) as u64)));
																v280 = (((v279 as u64)) as *const u32).read_unaligned();
																v282 = cgt_r(v274, splat(0u32 as u32));
																v283 = and_r(v226, v282);
																v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v208);
																v286 = cgt_r(v270, splat(v280 as u32));
																v287 = and_r(v226, v286);
																v288 = bsl_r(v287, splat(if true { u32::MAX } else { 0 }), v209);
																if ((v136 == 2u32)) {
																	(((v178.wrapping_add(((v276 as u64))) as u64)) as *mut u32).write_unaligned(v280);
																	(((v279 as u64)) as *mut u32).write_unaligned((words1(v270)[last(&v226)] as u32));
																	(v252, v253, v254, v255, v256, v257) = (v245, v269, v270, v274, v284, v288);
																	break 'b46;
																} else {
																	(v252, v253, v254, v255, v256, v257) = (v245, v269, v270, v274, v284, v288);
																	break 'b46;
																}
															} else {
																(v252, v253, v254, v255, v256, v257) = (v204, v205, v206, v207, v208, v209);
																break 'b46;
															}
														}
														v258 = bic_r(v201, v157);
														v259 = any(&v258);
														if v259 {
															v304 = v202.wrapping_add(1u32);
															if v259 {
																if ((v304 < 8u32)) {
																	(v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v258, v304, v221, v252, v253, v254, v255, v256, v257);
																	continue 'l38;
																} else {
																	(v229, v230) = (v256, v257);
																	break 'b39;
																}
															} else {
																(v229, v230) = (v256, v257);
																break 'b39;
															}
														} else {
															(v229, v230) = (v256, v257);
															break 'b39;
														}
													}
												} else {
													(v229, v230) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b39;
												}
											}
											v231 = bic_r(v156, v157);
											v232 = any(&v231);
											if v232 {
												if ((v136 == 2u32)) {
													return ;
												} else {
													if v232 {
														'b65: {
															v317 = v229;
															v318 = and_r(v231, v317);
															v319 = any(&v318);
															if v319 {
																(((v185 as u64)) as *mut u32).write_unaligned(2u32);
																v323 = orr_r(v157, v318);
																v326 = v323;
																break 'b65;
															} else {
																v326 = v157;
																break 'b65;
															}
														}
														v327 = bic_r(v231, v326);
														v328 = any(&v327);
														if v328 {
															'b74: {
																v330 = v178.wrapping_add(364u64);
																v331 = (((v330 as u64)) as *const u32).read_unaligned();
																if ((v331 == 1u32)) {
																	v335 = v178.wrapping_add(372u64);
																	v336 = (((v335 as u64)) as *const u32).read_unaligned();
																	(((v335 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v336 != 0u32)) {
																		v349 = v178.wrapping_add(368u64);
																		(((v349 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v336));
																		v346 = v327;
																		break 'b74;
																	} else {
																		(((v330 as u64)) as *mut u32).write_unaligned(2u32);
																		v346 = v327;
																		break 'b74;
																	}
																} else {
																	'b75: {
																		(((v330 as u64)) as *mut u32).write_unaligned(0u32);
																		v342 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
																		v343 = and_r(v327, v342);
																		v344 = any(&v343);
																		if v344 {
																			(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																			v356 = orr_r(v326, v343);
																			v359 = v356;
																			break 'b75;
																		} else {
																			v359 = v326;
																			break 'b75;
																		}
																	}
																	v360 = bic_r(v327, v359);
																	v346 = v360;
																	break 'b74;
																}
															}
															v347 = any(&v346);
															if v347 {
																v362 = (((v179 as u64)) as *const u32).read_unaligned();
																(((v179 as u64)) as *mut u32).write_unaligned(v362.wrapping_add(1u32));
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
}

