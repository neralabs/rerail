//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_scan_inner`, called.
pub(super) unsafe extern "C" fn i6afdac1ba3d6dea9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v14: R<2>;
	let mut v48: R<2>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v119: R<2>;
	let mut v116: u32;
	let mut v117: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v133: R<2>;
	let mut v158: bool;
	let mut v164: bool;
	let mut v160: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v176: u32;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: u32;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v240: u64;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v245: u64;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v249: u64;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: i64;
	let mut v256: R<2>;
	let mut v211: bool;
	let mut v197: u32;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v199: u32;
	let mut v263: R<4>;
	let mut v265: u64;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v283: u32;
	let mut v275: u32;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v383: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v308: u32;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v365: u32;
	let mut v375: R<4>;
	let mut v377: u64;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v384: R<2>;
	let mut v385: u64;
	let mut v437: bool;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v322: u64;
	let mut v323: u64;
	let mut v402: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v398: R<2>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v330: u32;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v339: u64;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v408: u64;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v416: u32;
	let mut v418: R<2>;
	let mut v419: u32;
	let mut v421: u32;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v347: R<4>;
	let mut v349: u64;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v427: u32;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v357: u32;
	let mut v451: u32;
	let mut v455: R<2>;
	let mut v457: R<4>;
	let mut v460: u64;
	let mut v461: u32;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v474: R<2>;
	let mut v470: u32;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v487: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v479: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(55296);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38400), v14[0], v14[1], v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(8704), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(38400), v14[0], v14[1], a29);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38400), v14[0], v14[1], v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v93 = a29.wrapping_sub(v77);
			v95 = ceq_r(a30, splat(0u32 as u32));
			v96 = and_r(v14, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v99 = a27.wrapping_add(0u64);
					v104 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v93 >= v104);
					if v105 {
						v119 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v116 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v117 = (v116 != 0u32);
							if v117 {
								v132 = splat(if v117 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v128 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v130 = bsl_r(v96, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
								v132 = v130;
								break 'b13;
							}
						}
						v133 = bsl_r(v96, v132, splat(if v105 { u32::MAX } else { 0 }));
						v119 = v133;
						break 'b8;
					}
				}
				v120 = v119;
				v121 = bic_r(v96, v120);
				v123 = (words2(bsl_r(v121, splat(0u32 as u32), splat(1u32 as u32)))[first(&v96) & 7] as u32);
				(((v99 as u64)) as *mut u32).write_unaligned(v123);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v110 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v111 = (v110 != 0u32);
		if v111 {
			return ;
		} else {
			v137 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = ifb64803d849ff25c(cx, fp.wrapping_add(38400), v14[0], v14[1], v66, v137);
			v139 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v139 as u64) as *mut u8, 176);
			v141 = (((v84 as u64)) as *const u64).read_unaligned();
			v143 = ifb64803d849ff25c(cx, fp.wrapping_add(45056), v14[0], v14[1], v139, ((v141 as u32)));
			v145 = (((v81.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v146 = ifb64803d849ff25c(cx, fp.wrapping_add(38400), v14[0], v14[1], v66, v145);
			v148 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v149 = (v148 as u32);
			v154 = (((v138.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v149)) as u64))) as u64)) as *const u32).read_unaligned();
			(v156, v157) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v158 = any(&v14);
					if v158 {
						v164 = ((v156 < v154));
						if v164 {
							'b24: {
								v167 = add_r(splat(v156 as u32), a30);
								v168 = clt_r(v167, splat(v154 as u32));
								v169 = v168;
								v170 = and_r(v14, v169);
								v171 = any(&v170);
								if v171 {
									v176 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
									v180 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v167), splat(0u32 as u32))));
									v183 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v170, v180), 1);
									v185 = bsl_r(v170, ceq_r(v183, splat(4294967295u32 as u32)), v168);
									v188 = v185;
									break 'b24;
								} else {
									v188 = v168;
									break 'b24;
								}
							}
							'b32: {
								v189 = v188;
								v190 = bic_r(v14, v189);
								v192 = { let c0: R<2> = bsl_r(v190, splat(4294967295u32 as u32), v167); i48e3183b845f6000(cx, fp.wrapping_add(38400), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
								if ((v192 < v157)) {
									v197 = v192;
									break 'b32;
								} else {
									v197 = v157;
									break 'b32;
								}
							}
							if v158 {
								v199 = v156.wrapping_add(a31);
								(v156, v157) = (v199, v197);
								continue 'l14;
							} else {
								v160 = v197;
								break 'b19;
							}
						} else {
							v160 = v157;
							break 'b19;
						}
					} else {
						v160 = v157;
						break 'b19;
					}
				}
				'b27: {
					if ((v160 != 4294967295u32)) {
						v203 = cne_r(a30, splat(0u32 as u32));
						v204 = and_r(v14, v203);
						v205 = bic_r(v14, v204);
						v206 = any(&v205);
						if v206 {
							v213 = fla((fp as u64).wrapping_add(32256), 4);
							stj_u32(v205, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(32256)).wrapping_add(j as u64 * 4)) as *mut u8);
							v215 = fla((fp as u64).wrapping_add(22528), 296);
							v216 = fla((fp as u64).wrapping_add(32000), 4);
							v217 = (l64(v215)[first(&v205) & 7] as u64);
							v218 = (l64(v216)[first(&v205) & 7] as u64);
							v219 = icf692950dac96b0d(cx, fp.wrapping_add(38400), v205[0], v205[1], v66, v81, v84, v160, v217, v218);
							v220 = fla((fp as u64).wrapping_add(32768), 152);
							zrob((fp as u64).wrapping_add(32768), &v205, 152);
							zro(at((fp as u64).wrapping_add(32768), iota(0), 152), &v205, 36);
							stj_u32(v205, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(j as u64 * 152)) as *mut u8);
							v224 = fla((fp as u64).wrapping_add(32804), 152);
							zro(at((fp as u64).wrapping_add(32804), iota(0), 152), &v205, 36);
							stj_u32(v205, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32804)).wrapping_add(j as u64 * 152)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(32840), 152);
							zro(at((fp as u64).wrapping_add(32840), iota(0), 152), &v205, 72);
							stj_u64(v205, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32840)).wrapping_add(j as u64 * 152)) as *mut u8);
							v230 = fla((fp as u64).wrapping_add(32912), 152);
							stj_u8(v205, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32912)).wrapping_add(j as u64 * 152)) as *mut u8);
							v232 = fla((fp as u64).wrapping_add(32916), 152);
							stj_u32(v205, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32916)).wrapping_add(j as u64 * 152)) as *mut u8);
							v234 = v138.wrapping_add(328u64);
							v235 = (l64(v220)[first(&v205) & 7] as u64);
							v236 = (l64(v213)[first(&v205) & 7] as u64);
							v237 = id87f06953e87bf1a(cx, fp.wrapping_add(38400), v205[0], v205[1], v217, v235, v219, v236);
							v238 = (words2(v237)[first(&v205) & 7] as u32);
							(((v234 as u64)) as *mut u32).write_unaligned(v238);
							v240 = v138.wrapping_add(320u64);
							v241 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(4 * r))));
							v242 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v240 as u64)) as *mut u64).write_unaligned(((v242 as u64)));
							v245 = v138.wrapping_add(332u64);
							v246 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(4 * r))));
							v247 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v245 as u64)) as *mut u32).write_unaligned(v247);
							v249 = v138.wrapping_add(344u64);
							v250 = fla((fp as u64).wrapping_add(22704), 296);
							v251 = ld_u64(((fp as u64).wrapping_add(22704)) as *const u8, iota(0), 296);
							v252 = (((fp as u64).wrapping_add(22704).wrapping_add(first(&v205) as u64 * 296)) as *const i64).read_unaligned();
							(((v249 as u64)) as *mut i64).write_unaligned(v252);
							(((v92.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v256 = orr_r(v204, v205);
							(v209, v210) = (v48, v256);
							break 'b27;
						} else {
							(v209, v210) = (v205, v204);
							break 'b27;
						}
					} else {
						(v209, v210) = (v14, v48);
						break 'b27;
					}
				}
				v211 = any(&v209);
				if v211 {
					'b38: {
						if v211 {
							(v261, v262) = (v209, 0u32);
							'l37: loop {
								v263 = fla((fp as u64).wrapping_add(22528), 36);
								v265 = ((v262 as u64)).wrapping_mul(4u64);
								stj_u32(v261, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v265 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v268 = bic_r(v261, v210);
								v269 = any(&v268);
								if v269 {
									v275 = v262.wrapping_add(1u32);
									if v269 {
										if ((v275 < 9u32)) {
											(v261, v262) = (v268, v275);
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
					v271 = bic_r(v209, v210);
					v283 = 0u32;
					'l41: loop {
						'b50: {
							v284 = any(&v271);
							if v284 {
								v290 = ((v283 < v154));
								if v290 {
									'b56: {
										v293 = add_r(splat(v283 as u32), a30);
										if v284 {
											v296 = 0u32;
											'l55: loop {
												'b67: {
													v298 = clt_r(v293, splat(v154 as u32));
													v299 = and_r(v271, v298);
													v300 = bic_r(v271, v298);
													v301 = any(&v299);
													if v301 {
														v308 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
														v312 = add_r(splat(v308 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v293), splat(v296 as u32))));
														v315 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v299, v312), 1);
														v318 = v315;
														break 'b67;
													} else {
														v318 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v319 = bsl_r(v300, splat(0u32 as u32), v318);
													v320 = fla((fp as u64).wrapping_add(24832), 8);
													v321 = fla((fp as u64).wrapping_add(25088), 8);
													v322 = (fp as u64).wrapping_add(25088);
													v323 = (fp as u64).wrapping_add(41472);
													i0a9796d8669cf7eb(cx, fp.wrapping_add(38400), v271[0], v271[1], v319[0], v319[1], a30[0], a30[1], a31, a27, v322.wrapping_sub(v323));
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v271, 8);
													if v301 {
														v330 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
														v334 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v293), splat(v296 as u32))));
														v336 = add64(splat64(v138 as u64), cat_w(v334, R([vdupq_n_u32(0); 2])));
														v337 = fla((fp as u64).wrapping_add(22528), 36);
														v339 = ((v296 as u64)).wrapping_mul(4u64);
														v341 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v339 as u64))) as *const u8, iota(0), 36);
														v342 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words2(v334); stj_u32(v299, add_r(v341, v342), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v347 = fla((fp as u64).wrapping_add(22528), 36);
												v349 = ((v296 as u64)).wrapping_mul(4u64);
												v350 = add64(v347, splat64(v349 as u64));
												v351 = fla((fp as u64).wrapping_add(24836), 8);
												v352 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v353 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v349 as u64))) as *const u8, iota(0), 36);
												stj_u32(v271, add_r(v353, v352), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v349 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v284 {
													v357 = v296.wrapping_add(1u32);
													if v284 {
														if ((v357 < 9u32)) {
															v296 = v357;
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
									if v284 {
										v365 = v283.wrapping_add(a31);
										v283 = v365;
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
							v286 = and_r(v271, v95);
							v287 = any(&v286);
							if v287 {
								'b65: {
									if v287 {
										(v372, v373, v374) = (v286, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v375 = fla((fp as u64).wrapping_add(22528), 36);
												v377 = ((v373 as u64)).wrapping_mul(4u64);
												v378 = add64(v375, splat64(v377 as u64));
												v379 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
												v380 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v372) as u64 * 36)) as *const u32).read_unaligned();
												if ((v380 == 0u32)) {
													v402 = 0u32;
													break 'b74;
												} else {
													v396 = (((base_on(&v372, (v81.wrapping_add((((4u32.wrapping_add(v373) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v397 = ifb64803d849ff25c(cx, fp.wrapping_add(38400), v372[0], v372[1], v66, v396);
													v398 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
													v399 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v372) as u64 * 36)) as *const u32).read_unaligned();
													v400 = i4302870f757a2200(cx, fp.wrapping_add(38400), v372[0], v372[1], v397, v399);
													v402 = v400;
													break 'b74;
												}
											}
											if any(&v372) { (((a28.wrapping_add(v377) as u64)) as *mut u32).write_unaligned(v402); }
											v408 = v138.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v373)) as u64)));
											v410 = splat(if ((v402 == 4294967295u32)) { u32::MAX } else { 0 });
											v411 = bic_r(v372, v410);
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v411) as u64 * 36)) as *const u32).read_unaligned();
											v416 = (words2(bsl_r(v411, splat(v402.wrapping_add(v413) as u32), splat(4294967295u32 as u32)))[first(&v372) & 7] as u32);
											if any(&v372) { (((v408 as u64)) as *mut u32).write_unaligned(v416); }
											v418 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
											v419 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v411) as u64 * 36)) as *const u32).read_unaligned();
											v421 = (words2(bsl_r(v411, splat(v419 as u32), splat(0u32 as u32)))[first(&v372) & 7] as u32);
											v423 = bsl_r(v372, add_r(v374, splat(v421 as u32)), v374);
											v424 = bic_r(v372, v210);
											v425 = any(&v424);
											if v425 {
												v427 = v373.wrapping_add(1u32);
												if v425 {
													if ((v427 < 9u32)) {
														(v372, v373, v374) = (v424, v427, v423);
														continue 'l64;
													} else {
														v383 = v423;
														break 'b65;
													}
												} else {
													v383 = v423;
													break 'b65;
												}
											} else {
												v383 = v423;
												break 'b65;
											}
										}
									} else {
										v383 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v384 = bic_r(v286, v210);
								v385 = v138.wrapping_add(336u64);
								if any(&v384) { (((v385 as u64)) as *mut u64).write_unaligned((l64(cat_w(v383, R([vdupq_n_u32(0); 2])))[last(&v384)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v435, v436) = (v271, a30);
						'l66: loop {
							v437 = any(&v435);
							if v437 {
								v440 = clt_r(v436, splat(v154 as u32));
								v441 = and_r(v435, v440);
								v442 = any(&v441);
								if v442 {
									'b87: {
										if v442 {
											(v447, v448) = (v441, 0u32);
											'l86: loop {
												'b98: {
													v451 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
													v455 = add_r(splat(v451 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v436), splat(v448 as u32))));
													v457 = add64(splat64(v138 as u64), cat_w(v455, R([vdupq_n_u32(0); 2])));
													v460 = a28.wrapping_add((((v448 as u64)).wrapping_mul(4u64)));
													v461 = (((base_on(&v447, (v460 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v461 == 4294967295u32)) {
														v474 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v470 = (((base_on(&v447, (v460 as u64)) as u64)) as *const u32).read_unaligned();
														v471 = ld_u32(base_on(&v447, 0u64.wrapping_add((v138 as u64))), ix_on(v447, v455), 1);
														v472 = add_r(splat(v470 as u32), v471);
														v474 = v472;
														break 'b98;
													}
												}
												{ let i = words2(v455); stj_u32(v447, v474, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v476 = bic_r(v447, v210);
												v477 = any(&v476);
												if v477 {
													v479 = v448.wrapping_add(1u32);
													if v477 {
														if ((v479 < 9u32)) {
															(v447, v448) = (v476, v479);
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
									v464 = bic_r(v441, v210);
									v465 = any(&v464);
									if v465 {
										v487 = add_r(v436, splat(a31 as u32));
										(v435, v436) = (v464, v487);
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

/// `clif_t_hop`, called.
pub(super) unsafe extern "C" fn i6b198edce0723fe2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32_o(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i86e776246f397282(cx, fp.wrapping_add(0), v0[0], v0[1], v9, v13, v18, a3[0], a3[1], a4[0], a4[1]);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `merge_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i6b2f153c672124a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v95[0], v95[1], v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = iae70db1c68dac225(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = id2afc4916c852f07(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v112[0], v112[1], v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		if v61 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `rx_feed`, called.
pub(super) unsafe extern "C" fn i6bdda7b104b4aa36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v10: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v112: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v208: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v227: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v251: bool;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v310: bool;
	'b3: {
		v10 = k;
		v38 = add64(a0, splat64(40u64 as u64));
		v39 = lda_u32(v38, v10);
		v41 = ceq_r(v39, splat(0u32 as u32));
		v42 = and_r(v10, v41);
		v43 = bic_r(v10, v41);
		v44 = any(&v42);
		if v44 {
			i74263ab202f10bbb(cx, fp.wrapping_add(3584), v42[0], v42[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v49 = any(&v43);
	if v49 {
		'b8: {
			v52 = ceq_r(v39, splat(1u32 as u32));
			v53 = and_r(v43, v52);
			v54 = bic_r(v43, v52);
			v55 = any(&v53);
			if v55 {
				v58 = add64(a0, splat64(56u64 as u64));
				v59 = cge_r(a1, splat(48u32 as u32));
				v62 = and_r(and_r(v59, cle_r(a1, splat(57u32 as u32))), splat(1));
				v63 = lda_u32(v58, v53);
				sta_u32(v58, v53, orr_r(v63, v62));
				sta_u32(v38, v53, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v69 = any(&v54);
		if v69 {
			'b13: {
				v71 = ceq_r(v39, splat(2u32 as u32));
				v74 = and_r(v71, ceq_r(a1, splat(63u32 as u32)));
				v75 = and_r(v54, v74);
				v76 = bic_r(v54, v74);
				v77 = any(&v75);
				if v77 {
					sta_u32(v38, v75, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v83 = any(&v76);
			if v83 {
				'b18: {
					v85 = ceq_r(v39, splat(3u32 as u32));
					v88 = and_r(v85, ceq_r(a1, splat(80u32 as u32)));
					v89 = and_r(v76, v88);
					v90 = bic_r(v76, v88);
					v91 = any(&v89);
					if v91 {
						sta_u32(v38, v89, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v97 = any(&v90);
				if v97 {
					'b23: {
						v99 = ceq_r(v39, splat(4u32 as u32));
						v100 = orr_r(v85, v99);
						v103 = and_r(v100, ceq_r(a1, splat(60u32 as u32)));
						v104 = and_r(v90, v103);
						v105 = bic_r(v90, v103);
						v106 = any(&v104);
						if v106 {
							sta_u32(v38, v104, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v112 = any(&v105);
					if v112 {
						'b28: {
							v116 = orr_r(orr_r(v71, v85), v99);
							v117 = and_r(v105, v116);
							v118 = bic_r(v105, v116);
							v119 = any(&v117);
							if v119 {
								i74263ab202f10bbb(cx, fp.wrapping_add(3584), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v125 = any(&v118);
						if v125 {
							'b33: {
								v127 = ceq_r(v39, splat(5u32 as u32));
								v128 = ceq_r(a1, splat(61u32 as u32));
								v130 = orr_r(v128, ceq_r(a1, splat(33u32 as u32)));
								v131 = ceq_r(a1, splat(62u32 as u32));
								v134 = and_r(v127, orr_r(v130, v131));
								v135 = and_r(v118, v134);
								v136 = bic_r(v118, v134);
								v137 = any(&v135);
								if v137 {
									sta_u32(v38, v135, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v143 = any(&v136);
							if v143 {
								'b40: {
									v145 = v127;
									v146 = and_r(v136, v145);
									v147 = bic_r(v136, v145);
									v148 = any(&v146);
									if v148 {
										'b41: {
											sta_u32(v38, v146, splat(6u32 as u32));
											v152 = fla((fp as u64).wrapping_add(4352), 40);
											cpy(at((fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v146, 24);
											v155 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v146);
											v156 = fla((fp as u64).wrapping_add(5632), 40);
											v157 = add64(v156, splat64(0u64 as u64));
											cpy(at((fp as u64).wrapping_add(5632).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(4352).wrapping_add(0u64), iota(0), 40), &v146, 24);
											stj_u32(v146, v155, |j| (((fp as u64).wrapping_add(5632).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											v168 = fla((fp as u64).wrapping_add(1536), 4);
											cpy(l64(a0), at((fp as u64).wrapping_add(5632), iota(0), 40), &v146, 40);
											v171 = add64(a0, splat64(60u64 as u64));
											sta_u32(v171, v146, splat(1u32 as u32));
											v173 = lda_u32(v171, v146);
											v174 = cne_r(v173, splat(0u32 as u32));
											v175 = v174;
											v176 = and_r(v146, v175);
											v177 = any(&v176);
											if v177 {
												v182 = i650cf9cb38cd98b7(cx, fp.wrapping_add(4608), v176[0], v176[1], a0[0], a0[1], a0[2], a0[3]);
												v185 = bsl_r(v176, ceq_r(v182, a1), v174);
												v188 = v185;
												break 'b41;
											} else {
												v188 = v174;
												break 'b41;
											}
										}
										sta_u32(v171, v146, and_r(v188, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v180 = any(&v147);
								if v180 {
									'b48: {
										v192 = ceq_r(v39, splat(6u32 as u32));
										v194 = and_r(v192, v131);
										v195 = and_r(v147, v194);
										v196 = bic_r(v147, v194);
										v197 = any(&v195);
										if v197 {
											'b49: {
												v201 = lda_u32(add64(a0, splat64(60u64 as u64)), v195);
												v202 = cne_r(v201, splat(0u32 as u32));
												v203 = v202;
												v204 = and_r(v195, v203);
												v205 = any(&v204);
												if v205 {
													v210 = i650cf9cb38cd98b7(cx, fp.wrapping_add(3584), v204[0], v204[1], a0[0], a0[1], a0[2], a0[3]);
													v212 = bsl_r(v204, ceq_r(v210, splat((-1i64 as i32) as u32)), v202);
													v215 = v212;
													break 'b49;
												} else {
													v215 = v202;
													break 'b49;
												}
											}
											'b56: {
												v216 = v215;
												v217 = and_r(v195, v216);
												v218 = add64(a0, splat64(52u64 as u64));
												v219 = lda_u32(v218, v217);
												v222 = and_r(v215, ceq_r(v219, splat(4294967295u32 as u32)));
												v223 = and_r(v195, v222);
												v224 = any(&v223);
												if v224 {
													v227 = lda_u32(add64(a0, splat64(48u64 as u64)), v223);
													sta_u32(v218, v223, v227);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v231 = add64(a0, splat64(48u64 as u64));
											v232 = lda_u32(v231, v195);
											sta_u32(v231, v195, add_r(v232, splat(1u32 as u32)));
											sta_u32(v38, v195, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v208 = any(&v196);
									if v208 {
										'b59: {
											v237 = v192;
											v238 = and_r(v196, v237);
											v239 = bic_r(v196, v237);
											v240 = any(&v238);
											if v240 {
												'b60: {
													v243 = add64(a0, splat64(60u64 as u64));
													v244 = lda_u32(v243, v238);
													v245 = cne_r(v244, splat(0u32 as u32));
													v246 = v245;
													v247 = and_r(v238, v246);
													v248 = any(&v247);
													if v248 {
														v253 = i650cf9cb38cd98b7(cx, fp.wrapping_add(4608), v247[0], v247[1], a0[0], a0[1], a0[2], a0[3]);
														v256 = bsl_r(v247, ceq_r(v253, a1), v245);
														v259 = v256;
														break 'b60;
													} else {
														v259 = v245;
														break 'b60;
													}
												}
												sta_u32(v243, v238, and_r(v259, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v251 = any(&v239);
										if v251 {
											'b65: {
												v263 = ceq_r(v39, splat(7u32 as u32));
												v266 = and_r(v263, ceq_r(a1, splat(94u32 as u32)));
												v267 = and_r(v239, v266);
												v268 = bic_r(v239, v266);
												v269 = any(&v267);
												if v269 {
													sta_u32(v38, v267, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v275 = any(&v268);
											if v275 {
												'b70: {
													v278 = orr_r(v263, ceq_r(v39, splat(8u32 as u32)));
													v281 = and_r(v278, ceq_r(a1, splat(93u32 as u32)));
													v282 = and_r(v268, v281);
													v283 = bic_r(v268, v281);
													v284 = any(&v282);
													if v284 {
														sta_u32(v38, v282, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v290 = any(&v283);
												if v290 {
													'b75: {
														v293 = ceq_r(v39, splat(10u32 as u32));
														v294 = and_r(v283, v293);
														v295 = bic_r(v283, v293);
														v296 = any(&v294);
														if v296 {
															v299 = add64(a0, splat64(56u64 as u64));
															v300 = cge_r(a1, splat(48u32 as u32));
															v303 = and_r(and_r(v300, cle_r(a1, splat(57u32 as u32))), splat(1));
															v304 = lda_u32(v299, v294);
															sta_u32(v299, v294, orr_r(v304, v303));
															sta_u32(v38, v294, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v310 = any(&v295);
													if v310 {
														ibc2ae768417f9cfa(cx, fp.wrapping_add(3584), v295[0], v295[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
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

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn i6be9093442fb734f(cx: Cx) {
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
	i6a2c00d8798a5110(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `sk_atomic_register`, called.
pub(super) unsafe extern "C" fn i6c3d6d87ba481abe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words2(v19); let ys = words2(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `house_header_items_inner`, called.
pub(super) unsafe extern "C" fn i6c3fa566d7ab6398(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `own_len`, called.
pub(super) unsafe extern "C" fn i6c5e93c4691d1d53(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `sk_remove_rows`, called.
pub(super) unsafe extern "C" fn i6c796af3373a483b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i601c36caffca47c0(cx, fp.wrapping_add(9728), v1[0], v1[1], a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = { let c0: R<2> = splat(a2 as u32); let c1: R<2> = (lo::<2, 4>(v16)); let c2: R<2> = splat(a5 as u32); ifc3f9504c78f6e15(cx, fp.wrapping_add(8192), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1]) };
			i0356dfaf65dad01c(cx, fp.wrapping_add(8192), v1[0], v1[1], a0, v19[0], v19[1], v19[2], v19[3], 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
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
}

/// `consolidate_encsum_items_n`, called.
pub(super) unsafe extern "C" fn i6c902f220b904b52(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v54: u32;
	let mut v52: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i0cabbe0a0052c585(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v3[0], v3[1], v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v26);
		v29 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v30 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(58880);
		i31c641512b205662(cx, fp.wrapping_add(32768), v3[0], v3[1], v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v36.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v45 = (((v31 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v52 = v43.wrapping_mul(v41).wrapping_mul(6u32);
			v54 = v52;
			break 'b3;
		}
	}
	return v54;
}

/// `consolidate_stats_inner`, called.
pub(super) unsafe extern "C" fn i6cba9aa28d05b707(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v119: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(72704);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(55808), v6[0], v6[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v6) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(55808), v6[0], v6[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(55808), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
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
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = (fp as u64).wrapping_add(20992);
			v124 = (fp as u64).wrapping_add(75776);
			i16f2f9b1bb968194(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v67, v70, true, v123.wrapping_sub(v124));
			v128 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v130);
			v132 = (fp as u64).wrapping_add(34816);
			v133 = (fp as u64).wrapping_add(58880);
			iee0448bf5190c878(cx, fp.wrapping_add(55808), v6[0], v6[1], v131, v128[0], v128[1], v132.wrapping_sub(v133));
			v136 = (((v129 as u64)) as *const u32).read_unaligned();
			v137 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v136);
			v139 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v140 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v139);
			v141 = fla((fp as u64).wrapping_add(34816), 64);
			v142 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v6, 64);
			v144 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v146 = lda_u32_o(add64(v144, splat64(4u64 as u64)), v6);
			v147 = (fp as u64).wrapping_add(39168);
			v148 = (fp as u64).wrapping_add(81920);
			{ let c0: R<4> = splat64(v140 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(55808), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v122[0], v122[1], v122[2], v122[3], v146[0], v146[1], v147.wrapping_sub(v148)) };
			v151 = fla((fp as u64).wrapping_add(39168), 104);
			v152 = fla((fp as u64).wrapping_add(45824), 288);
			v153 = (fp as u64).wrapping_add(45824);
			v154 = (fp as u64).wrapping_add(80896);
			{ let c0: R<4> = splat64(v137 as u64); i41525acc379f05e0(cx, fp.wrapping_add(55808), v6[0], v6[1], v122[0], v122[1], v122[2], v122[3], c0[0], c0[1], c0[2], c0[3], v153.wrapping_sub(v154)) };
			{ let c0: R<4> = splat64(v137 as u64); ia295e266fb77596b(cx, fp.wrapping_add(55808), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v151[0], v151[1], v151[2], v151[3], v152[0], v152[1], v152[2], v152[3], v79, a30[0], a30[1], a31, a28) };
			return ;
		}
	}
}

/// `enc_rel`, called.
pub(super) unsafe extern "C" fn i6cbe478da8a9d361(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v26: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v64: u32;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v41 = clt_r(a1, splat(8u32 as u32));
						v42 = bic_r(v21, v41);
						v45 = clt_r(splat(v22 as u32), bsl_r(v42, splat(8u32 as u32), a1));
						v46 = and_r(v21, v45);
						v47 = any(&v46);
						if v47 {
							v50 = v23;
							v51 = bic_r(v46, v50);
							v55 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v22) as u64)) as u64)), v51);
							v59 = bsl_r(v46, orr_r(v23, ceq_r(v55, a2)), v23);
							v60 = bic_r(v46, v13);
							v61 = any(&v60);
							if v61 {
								v64 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v60, v64, v59);
								continue 'l3;
							} else {
								v26 = v59;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
				v29 = bic_r(v14, v28);
				v31 = lda_u8(add64(a0, splat64(48u64 as u64)), v29);
				v34 = ceq_r(v31, splat(0u32 as u32));
				v35 = bic_r(v29, v34);
				v38 = bsl_r(v14, bsl_r(v29, bsl_r(v35, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v38;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `k0_pass_clear`'s chunk of every lane.
pub(super) unsafe fn i6d153108209aafdd(cx: Cx) {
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
	i55fdf0fe4dfd2fbc(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `drop_parts_drop_inner`, called.
pub(super) unsafe extern "C" fn i6d1a52fa7db57be4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v123: R<2>;
	let mut v145: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v147: R<2>;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v148: u32;
	let mut v167: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v195: R<2>;
	let mut v198: R<4>;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(208384);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(191488), v7[0], v7[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v7) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(191488), v7[0], v7[1], a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(191488), v7[0], v7[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v74 as u64) as *const u8, (v126 as u64) as *mut u8, 16);
			v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v130 = ifb64803d849ff25c(cx, fp.wrapping_add(191488), v7[0], v7[1], v56, v129);
			v132 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = ifb64803d849ff25c(cx, fp.wrapping_add(191488), v7[0], v7[1], v56, v132);
			v134 = (((v126 as u64)) as *const u64).read_unaligned();
			v135 = (v134 as u32);
			v136 = fla((fp as u64).wrapping_add(22016), 5200);
			v137 = { let c0: R<4> = splat64(v56 as u64); ica3ff19908957db9(cx, fp.wrapping_add(191488), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v135, v136[0], v136[1], v136[2], v136[3]) };
			v139 = (((v130.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v140 = (v139 as u32);
			(v142, v143, v144) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v145 = any(&v142);
					if v145 {
						v151 = clt_r(v143, splat(v140 as u32));
						v152 = and_r(v142, v151);
						v153 = any(&v152);
						if v153 {
							v157 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v143));
							v160 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v152, v157), 1);
							v161 = (words2(v137)[first(&v152) & 7] as u32);
							v162 = { let c0: R<2> = splat(0u32 as u32); i52a1d5d3ba94274b(cx, fp.wrapping_add(191488), v152[0], v152[1], v136[0], v136[1], v136[2], v136[3], v161, v160[0], v160[1], v160[2], v160[3], 0u64, c0[0], c0[1], (0i64 as i32)) };
							v164 = bsl_r(v152, add_r(v144, v162), v144);
							if v153 {
								v167 = add_r(v143, splat(a31 as u32));
								(v142, v143, v144) = (v152, v167, v164);
								continue 'l14;
							} else {
								v147 = v164;
								break 'b19;
							}
						} else {
							v147 = v144;
							break 'b19;
						}
					} else {
						v147 = v144;
						break 'b19;
					}
				}
				'b24: {
					v148 = iff6d1abd5b5387bc(cx, fp.wrapping_add(191488), v7[0], v7[1], v147[0], v147[1], a30[0], a30[1], a31, a27);
					if v87 {
						v170 = a28.wrapping_add(0u64);
						v171 = i4302870f757a2200(cx, fp.wrapping_add(191488), v86[0], v86[1], v133, v148);
						(((v170 as u64)) as *mut u32).write_unaligned(v171);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v177 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v177 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v140)) {
						(v183, v184) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v185 = add_r(splat(v183 as u32), a30);
								v187 = clt_r(v185, splat(v140 as u32));
								v188 = and_r(v7, v187);
								v189 = bic_r(v7, v187);
								v190 = any(&v188);
								if v190 {
									v195 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v185));
									v198 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v188, v195), 1);
									v199 = (words2(v137)[first(&v188) & 7] as u32);
									v200 = { let c0: R<2> = splat(0u32 as u32); i52a1d5d3ba94274b(cx, fp.wrapping_add(191488), v188[0], v188[1], v136[0], v136[1], v136[2], v136[3], v199, v198[0], v198[1], v198[2], v198[3], 0u64, c0[0], c0[1], (0i64 as i32)) };
									v203 = v200;
									break 'b32;
								} else {
									v203 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v204 = bsl_r(v189, splat(0u32 as u32), v203);
								v205 = (fp as u64).wrapping_add(190464);
								v206 = (fp as u64).wrapping_add(194560);
								i0a9796d8669cf7eb(cx, fp.wrapping_add(191488), v7[0], v7[1], v204[0], v204[1], a30[0], a30[1], a31, a27, v205.wrapping_sub(v206));
								v210 = cne_r(v204, splat(0u32 as u32));
								v211 = and_r(v7, v210);
								v212 = any(&v211);
								if v212 {
									v215 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v185));
									v218 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v211, v215), 1);
									v219 = add_r(splat(v177 as u32), v184);
									v220 = fla((fp as u64).wrapping_add(190464), 8);
									v221 = ld_u32(((fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v219, v221);
									v223 = (fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words2(v137)[first(&v211) & 7] as u32);
									v227 = i52a1d5d3ba94274b(cx, fp.wrapping_add(191488), v211[0], v211[1], v136[0], v136[1], v136[2], v136[3], v226, v218[0], v218[1], v218[2], v218[3], v133, v222[0], v222[1], v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v184, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v183.wrapping_add(a31);
								if v233 {
									if ((v235 < v140)) {
										(v183, v184) = (v235, v232);
										continue 'l29;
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
				}
			}
		}
	}
}

/// `wave_filter_scan`'s chunk of every lane.
pub(super) unsafe fn i6d29ea38c2920624(cx: Cx) {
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
	i933f870a99efe91c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe extern "C" fn i6d7583149d99765d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<2>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<2>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v407: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v204: u64;
	let mut v208: R<2>;
	let mut v419: u64;
	let mut v421: R<2>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v224: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v225: R<4>;
	let mut v227: u64;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<4>;
	let mut v301: u32;
	let mut v243: u32;
	let mut v251: u32;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v253: u64;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<4>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v269: u32;
	let mut v277: u32;
	let mut v312: u32;
	let mut v313: u32;
	let mut v279: u64;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v291: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(44544);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(27648), v14[0], v14[1], v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(8704), 176);
	v76 = (l64(v75)[first(&v14) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = i21caf6f2fed31640(cx, fp.wrapping_add(27648), v14[0], v14[1], a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27648), v14[0], v14[1], v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v69) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words2(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 7] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v71, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v71, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v186 = mul_r(splat(4u32 as u32), v166);
								v191 = ld_u32((0u64.wrapping_add((v185 as u64)).wrapping_add((v145 as u64))) as *const u8, ix_on(v169, v186), 1);
								v193 = bsl_r(v169, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v224 = 0u32;
										'l34: loop {
											v225 = fla((fp as u64).wrapping_add(34560), 32);
											v227 = ((v224 as u64)).wrapping_mul(8u64);
											v228 = add64(v225, splat64(v227 as u64));
											v230 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v202.wrapping_add(v224));
											stj_u64(v198, v230, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v227 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v243 = v224.wrapping_add(1u32);
												if v199 {
													if ((v243 < 4u32)) {
														v224 = v243;
														continue 'l34;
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
									} else {
										break 'b35;
									}
								}
								'b46: {
									v233 = fla((fp as u64).wrapping_add(34560), 32);
									v234 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); i5748a5dd16a6d23e(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v233[0], v233[1], v233[2], v233[3], v203[0], v203[1], v203[2], v203[3]) };
									v235 = bsl_r(v198, v234, splat(if false { u32::MAX } else { 0 }));
									v236 = (fp as u64).wrapping_add(21008);
									v237 = (((v236 as u64)) as *const u32).read_unaligned();
									v238 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v251 = 0u32;
										'l45: loop {
											v253 = ((v251 as u64)).wrapping_mul(8u64);
											v254 = add64(v233, splat64(v253 as u64));
											v256 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v237.wrapping_add(v251));
											stj_u64(v198, v256, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v253 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v269 = v251.wrapping_add(1u32);
												if v199 {
													if ((v269 < 4u32)) {
														v251 = v269;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v259 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); i5748a5dd16a6d23e(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v233[0], v233[1], v233[2], v233[3], v238[0], v238[1], v238[2], v238[3]) };
									v261 = bsl_r(v198, and_r(v259, v235), splat(if false { u32::MAX } else { 0 }));
									v262 = (fp as u64).wrapping_add(21012);
									v263 = (((v262 as u64)) as *const u32).read_unaligned();
									v264 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v277 = 0u32;
										'l58: loop {
											v279 = ((v277 as u64)).wrapping_mul(8u64);
											v280 = add64(v233, splat64(v279 as u64));
											v282 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v263.wrapping_add(v277));
											stj_u64(v198, v282, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v279 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v291 = v277.wrapping_add(1u32);
												if v199 {
													if ((v291 < 4u32)) {
														v277 = v291;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v285 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); i5748a5dd16a6d23e(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v233[0], v233[1], v233[2], v233[3], v264[0], v264[1], v264[2], v264[3]) };
								v287 = bsl_r(v198, and_r(v285, v261), splat(if false { u32::MAX } else { 0 }));
								v208 = v287;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = v208;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(26112);
							v213 = (fp as u64).wrapping_add(30720);
							i0a9796d8669cf7eb(cx, fp.wrapping_add(27648), v14[0], v14[1], v211[0], v211[1], a30[0], a30[1], a31, a27, v212.wrapping_sub(v213));
							v218 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 2])));
							v219 = bic_r(v14, v218);
							v221 = { let c0: R<2> = bsl_r(v219, splat(4294967295u32 as u32), v166); i48e3183b845f6000(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							if ((v221 < v163)) {
								v301 = v221;
								break 'b42;
							} else {
								v301 = v163;
								break 'b42;
							}
						}
						'b55: {
							v302 = and_r(v14, v209);
							v303 = any(&v302);
							if v303 {
								v305 = fla((fp as u64).wrapping_add(25096), 12);
								v306 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v307 = R(core::array::from_fn(|r| vshlq_u32(v306.0[r], vdupq_n_s32(-3))));
								v310 = v307;
								break 'b55;
							} else {
								v310 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v312 = { let c0: R<2> = bsl_r(v210, splat(0u32 as u32), v310); iff6d1abd5b5387bc(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							v313 = v164.wrapping_add(v312);
							if v303 {
								v315 = fla((fp as u64).wrapping_add(26112), 8);
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v165, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v148 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = ie1691c7da75cbff1(cx, fp.wrapping_add(27648), v302[0], v302[1], v145, v166[0], v166[1], v325);
								{ let i = words2(v321); stj_u64(v302, v326, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v148 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words2(v331); stj_u64(v302, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v148 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words2(v340); stj_u64(v302, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v148 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words2(v349); stj_u64(v302, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v148 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words2(v358); stj_u64(v302, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v148 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words2(v367); stj_u64(v302, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v148 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words2(v376); stj_u64(v302, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v148 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words2(v385); stj_u64(v302, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v165, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v162.wrapping_add(a31);
							if v397 {
								if ((v399 < v159)) {
									(v162, v163, v164, v165) = (v399, v301, v313, v396);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v301, v396, v313);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v301, v396, v313);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v301, v396, v313);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v407 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i02046eb0ff24ad87(cx, fp.wrapping_add(27648), v179[0], v179[1], v145, v172, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v148.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 2])))[last(&v179)] as u64));
				v424 = v148.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 2])))[last(&v179)] as u64));
				v427 = v148.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

