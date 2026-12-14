//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_scan_inner`, called.
pub(super) unsafe extern "C" fn i1db0aeb77115fb74(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
			v154 = (((v138.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v149)) as u64))) as u64)) as *const u32).read_unaligned();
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
									v176 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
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
								v192 = { let c0: R<2> = bsl_r(v190, splat(4294967295u32 as u32), v167); i1680ec648c3850be(cx, fp.wrapping_add(38400), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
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
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v205.0[r], v.0[r], o)); } }
							v215 = fla((fp as u64).wrapping_add(22528), 296);
							v216 = fla((fp as u64).wrapping_add(32000), 4);
							v217 = (l64(v215)[first(&v205) & 7] as u64);
							v218 = (l64(v216)[first(&v205) & 7] as u64);
							v219 = i4fe8eca5ad3389cc(cx, fp.wrapping_add(38400), v205[0], v205[1], v66, v81, v84, v160, v217, v218);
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
							v237 = ibfacde5b4c89dbd0(cx, fp.wrapping_add(38400), v205[0], v205[1], v217, v235, v219, v236);
							v238 = (words2(v237)[first(&v205) & 7] as u32);
							(((v234 as u64)) as *mut u32).write_unaligned(v238);
							v240 = v138.wrapping_add(320u64);
							v241 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v242 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v240 as u64)) as *mut u64).write_unaligned(((v242 as u64)));
							v245 = v138.wrapping_add(332u64);
							v246 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v247 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v245 as u64)) as *mut u32).write_unaligned(v247);
							v249 = v138.wrapping_add(344u64);
							v250 = fla((fp as u64).wrapping_add(22712), 296);
							v251 = ld_u64(((fp as u64).wrapping_add(22712)) as *const u8, iota(0), 296);
							v252 = (((fp as u64).wrapping_add(22712).wrapping_add(first(&v205) as u64 * 296)) as *const i64).read_unaligned();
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
														v308 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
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
													i7f14204c8602f79f(cx, fp.wrapping_add(38400), v271[0], v271[1], v319[0], v319[1], a30[0], a30[1], a31, a27, v322.wrapping_sub(v323));
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v271, 8);
													if v301 {
														v330 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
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
													v400 = ie64666297b7a7632(cx, fp.wrapping_add(38400), v372[0], v372[1], v397, v399);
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
													v451 = 428u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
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

/// `rr_number`, called.
pub(super) unsafe extern "C" fn i1db43acc6aa91e42(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v21: bool;
	let mut v22: u32;
	let mut v39: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v43: u8;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u64;
	let mut v54: u8;
	let mut v66: u32;
	let mut v60: u8;
	let mut v50: u32;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v89: bool;
	let mut v82: u8;
	let mut v84: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v98: u64;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: bool;
	let mut v105: u64;
	let mut v125: i64;
	let mut v129: i64;
	let mut v127: i64;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v131: bool;
	let mut v114: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v22 = ibabf8ff036133476(cx, fp.wrapping_add(5120), v5[0], v5[1], a0, a1);
		if ((((v22 & 65535u32)) != 44u32)) {
			v39 = false;
			break 'b3;
		} else {
			'b6: {
				v27 = (fp as u64).wrapping_add(1536);
				v28 = (fp as u64).wrapping_add(5632);
				ie53c346d36aff751(cx, fp.wrapping_add(4096), v5[0], v5[1], a0, a1, v27.wrapping_sub(v28));
				v32 = (((v27.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v34 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v36 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v37 = (v34 < v36);
				if v37 {
					v43 = (((v32.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
					v45 = (((v43 as i32)) == (45i64 as i32));
					v48 = v45;
					break 'b6;
				} else {
					v48 = v37;
					break 'b6;
				}
			}
			'b11: {
				if v37 {
					'b12: {
						v53 = v32.wrapping_add(((v34 as u64)));
						v54 = (((v53 as u64)) as *const u8).read_unaligned();
						if ((((v54 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v60 = (((v53 as u64)) as *const u8).read_unaligned();
							if ((((v60 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v66 = v34;
								break 'b11;
							}
						}
					}
					v50 = v34.wrapping_add(1u32);
					v66 = v50;
					break 'b11;
				} else {
					v66 = v34;
					break 'b11;
				}
			}
			if ((v66 == v36)) {
				v39 = false;
				break 'b3;
			} else {
				'b19: {
					if v48 {
						v73 = 9223372036854775808u64;
						break 'b19;
					} else {
						v73 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v66 < v36)) {
						(v76, v77, v78, v79) = (v66, 0u64, v9, v21);
						'l22: loop {
							'b33: {
								'b28: {
									v82 = (((v32.wrapping_add(((v76 as u64))) as u64)) as *const u8).read_unaligned();
									v84 = ((v82 as u32)).wrapping_sub(48u32);
									if ((v84 > 9u32)) {
										break 'b28;
									} else {
										v98 = (v84 as u64);
										if ((v77 > v73.wrapping_sub(v98).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v105 = v77.wrapping_mul(10u64).wrapping_add(v98);
											(v107, v108, v109) = (v78, v105, v79);
											break 'b33;
										}
									}
								}
								v95 = orr_r(v78, v5);
								(v107, v108, v109) = (v95, v77, false);
								break 'b33;
							}
							v110 = bic_r(v5, v107);
							v111 = any(&v110);
							if v111 {
								v114 = if any(&v110) { v76.wrapping_add(1u32) } else { v76 };
								if v111 {
									if ((v114 < v36)) {
										(v76, v77, v78, v79) = (v114, v108, v107, v109);
										continue 'l22;
									} else {
										(v87, v88, v89) = (v107, v108, v109);
										break 'b23;
									}
								} else {
									(v87, v88, v89) = (v107, v108, v109);
									break 'b23;
								}
							} else {
								(v87, v88, v89) = (v107, v108, v109);
								break 'b23;
							}
						}
					} else {
						(v87, v88, v89) = (v9, 0u64, v21);
						break 'b23;
					}
				}
				v90 = bic_r(v5, v87);
				v91 = any(&v90);
				if v91 {
					'b34: {
						if v48 {
							v125 = (0u64.wrapping_sub(v88) as i64);
							v129 = v125;
							break 'b34;
						} else {
							v127 = (v88 as i64);
							v129 = v127;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v129);
					v131 = if any(&v90) { true } else { v89 };
					v39 = v131;
					break 'b3;
				} else {
					v39 = v89;
					break 'b3;
				}
			}
		}
	}
	return v39;
}

/// `po_colset`, called.
pub(super) unsafe extern "C" fn i1e3e3ceafd9b5f29(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v48: u32;
	v1 = k;
	v51 = fla((fp as u64).wrapping_add(0), 4);
	v52 = (fp as u64).wrapping_add(0);
	v53 = a2.wrapping_sub(v52);
	v54 = add64(v51, splat64(v53 as u64));
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(splat(v12 as u32), a0);
				v21 = and_r(v18, splat(if ((v12 < 16u32)) { u32::MAX } else { 0 }));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((v12 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = (v12 as u64);
							v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v40 = bsl_w(v30, orr_r(v13, shlv64(splat64(v34 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v35), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
							v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							{ let v = add_r(v41, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v30, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v48 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v22, v48, v46);
						continue 'l1;
					} else {
						v16 = v46;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `runs_net`, called.
#[inline]
pub(super) unsafe extern "C" fn i1e5159f9e15ad979(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i9d08a2749b2550ec(cx, fp.wrapping_add(1024), v1[0], v1[1], a0, v12);
	return v13;
}

/// `clif_f17_end_stated`, called.
pub(super) unsafe extern "C" fn i1ec4bc79caf97098(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v10 = if28607b2cf76a841(cx, fp.wrapping_add(1536), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
		v11 = i9e1261082a23be12(cx, fp.wrapping_add(3584), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
		v12 = lo::<2, 4>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = { let c0: R<2> = (lo::<2, 4>(shr64(v11, (32u64 as u32) % 64))); ic54f6eaeca84c470(cx, fp.wrapping_add(3584), v16[0], v16[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], c0[0], c0[1], v12[0], v12[1], 2u32, 3u32, a3[0], a3[1]) };
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `enc_sizes`, called.
pub(super) unsafe extern "C" fn i1ed856e1af4fbd6f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v28: u32;
	let mut v29: i64;
	let mut v31: i64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: i64;
	let mut v37: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: bool;
	let mut v50: bool;
	let mut v48: bool;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v73: i64;
	let mut v74: i64;
	let mut v76: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v102: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: bool;
	let mut v127: u64;
	let mut v135: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v148: u64;
	let mut v141: u64;
	let mut v146: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v176: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v189: u64;
	let mut v194: u64;
	let mut v195: u64;
	let mut v200: u64;
	let mut v201: u64;
	'b3: {
		v9 = k;
		v28 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0 as u64)) as *const i64).read_unaligned();
		v31 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v32 = a0.wrapping_add(40u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v37 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v41 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v42 = (fp as u64).wrapping_add(3328);
		core::ptr::copy((a0 as u64) as *const u8, (v42 as u64) as *mut u8, 88);
		v44 = (fp as u64).wrapping_add(3416);
		v45 = (v28 == 0u32);
		if v45 {
			v50 = v45;
			break 'b3;
		} else {
			v48 = (v29 == v31);
			v50 = v48;
			break 'b3;
		}
	}
	'b6: {
		(((v44 as u64)) as *mut u8).write_unaligned((v50 as u8));
		v52 = v42.wrapping_add(96u64);
		if v45 {
			v56 = (0i64 as i64);
			break 'b6;
		} else {
			v56 = v29;
			break 'b6;
		}
	}
	v57 = (fp as u64).wrapping_add(11264);
	v58 = (fp as u64).wrapping_add(18432);
	ie8ae46afbc9a9e18(cx, fp.wrapping_add(15872), v9[0], v9[1], v28, v56, v57.wrapping_sub(v58));
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 64);
	if v50 {
		core::ptr::copy((v42 as u64) as *const u8, (a2 as u64) as *mut u8, 248);
		return ;
	} else {
		'b13: {
			v65 = a0.wrapping_add(56u64);
			v66 = (fp as u64).wrapping_add(14080);
			v67 = (fp as u64).wrapping_add(17408);
			ia7a48700c45bec47(cx, fp.wrapping_add(15872), v9[0], v9[1], v65, v32, v66.wrapping_sub(v67));
			v71 = (((v66.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v73 = (((v66.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v74 = (v33 as i64);
			v76 = (v74.wrapping_shr((63i64 as i64) as u32) == v35);
			v77 = (fp as u64).wrapping_add(3560);
			v78 = (!0u64);
			(((v77 as u64)) as *mut u64).write_unaligned(v78);
			v80 = (fp as u64).wrapping_add(3504);
			(((v80 as u64)) as *mut u32).write_unaligned(64u32);
			v82 = (fp as u64).wrapping_add(3512);
			(((v82 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			if ((v73 == (0i64 as i64))) {
				if v76 {
					v88 = (v71.leading_zeros() as u64);
					v90 = 64u32.wrapping_sub(((v88 as u32)));
					(((v80 as u64)) as *mut u32).write_unaligned(v90);
					v92 = (v28 as u64);
					v97 = v92.wrapping_mul(((v90 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
					(((v77 as u64)) as *mut u64).write_unaligned(v97);
					(((v82 as u64)) as *mut i64).write_unaligned(v74);
					v102 = v97;
					break 'b13;
				} else {
					v102 = v78;
					break 'b13;
				}
			} else {
				v102 = v78;
				break 'b13;
			}
		}
		'b16: {
			v103 = (fp as u64).wrapping_add(3488);
			v104 = (v31 as u64);
			v105 = (v29 as u64);
			v107 = (v104.wrapping_sub(v105).leading_zeros() as u64);
			v109 = 64u32.wrapping_sub(((v107 as u32)));
			(((v103 as u64)) as *mut u32).write_unaligned(v109);
			v111 = (fp as u64).wrapping_add(3520);
			v112 = (v28 as u64);
			v113 = (v109 as u64);
			v117 = v112.wrapping_mul(v113).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			(((v111 as u64)) as *mut u64).write_unaligned(v117);
			v119 = (fp as u64).wrapping_add(3492);
			v120 = (v112.leading_zeros() as u64);
			v122 = 64u32.wrapping_sub(((v120 as u32)));
			(((v119 as u64)) as *mut u32).write_unaligned(v122);
			v124 = (fp as u64).wrapping_add(3528);
			v125 = (v37 > a1);
			if v125 {
				v127 = v78.checked_div(4u64).unwrap_or(0);
				v135 = v127;
				break 'b16;
			} else {
				v133 = (((((v37 as u64)).wrapping_mul(v113)).wrapping_add(63u64)).checked_div(64u64).unwrap_or(0)).wrapping_add(1u64);
				v135 = v133;
				break 'b16;
			}
		}
		'b19: {
			(((v124 as u64)) as *mut u64).write_unaligned(v135);
			v137 = (fp as u64).wrapping_add(3536);
			if v125 {
				v139 = v78.checked_div(4u64).unwrap_or(0);
				v148 = v139;
				break 'b19;
			} else {
				v141 = (v37 as u64);
				v146 = v141.wrapping_mul(((v122 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v148 = v146;
				break 'b19;
			}
		}
		'b22: {
			(((v137 as u64)) as *mut u64).write_unaligned(v148);
			v152 = v28.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v153 = (fp as u64).wrapping_add(3496);
			v156 = ((((v39 as u64)).wrapping_sub(v105)).leading_zeros() as u64);
			v158 = 64u32.wrapping_sub(((v156 as u32)));
			(((v153 as u64)) as *mut u32).write_unaligned(v158);
			v160 = (fp as u64).wrapping_add(3500);
			v161 = (v41.leading_zeros() as u64);
			v164 = 7u32.wrapping_add(64u32.wrapping_sub(((v161 as u32))));
			(((v160 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (fp as u64).wrapping_add(3544);
			v168 = v41.checked_div(64u64).unwrap_or(0).wrapping_add(2u64);
			(((v166 as u64)) as *mut u64).write_unaligned(v168);
			v170 = (fp as u64).wrapping_add(3552);
			v171 = (v152 as u64);
			v176 = v171.wrapping_mul(((v158 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v182 = v176.wrapping_add(v171.wrapping_mul(((v164 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			(((v170 as u64)) as *mut u64).write_unaligned(v182);
			v184 = v135.wrapping_add(v148);
			if ((v184 < v117)) {
				v189 = v184;
				break 'b22;
			} else {
				v189 = v117;
				break 'b22;
			}
		}
		'b25: {
			if ((v102 < v189)) {
				v194 = v102;
				break 'b25;
			} else {
				v194 = v189;
				break 'b25;
			}
		}
		'b28: {
			v195 = v168.wrapping_add(v182);
			if ((v195 < v194)) {
				v200 = v195;
				break 'b28;
			} else {
				v200 = v194;
				break 'b28;
			}
		}
		v201 = (fp as u64).wrapping_add(3568);
		(((v201 as u64)) as *mut u64).write_unaligned(v200);
		core::ptr::copy((v42 as u64) as *const u8, (a2 as u64) as *mut u8, 248);
		return ;
	}
}

/// `src_place_pass`, called.
pub(super) unsafe extern "C" fn i1f1fcd04f8417133(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i47f1e0b25e05bc31(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a3[2], a3[3], v18[0], v18[1], a6[0], a6[1], v26[0], v26[1], a7[0], a7[1]);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `runs_get`, called.
pub(super) unsafe extern "C" fn i1f8f171825f4db07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v27: i64;
	let mut v37: i64;
	let mut v34: i32;
	let mut v35: i64;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v18 as u32)) != 0u32)) {
			v27 = (((a0.wrapping_add(((v14.wrapping_add(8u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const i64).read_unaligned();
			v37 = v27;
			break 'b3;
		} else {
			v34 = (((a0.wrapping_add(((v14.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const i32).read_unaligned();
			v35 = (v34 as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wn_heap`, called.
pub(super) unsafe extern "C" fn i1f9accd32abaed9b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v2 = k;
	v10 = fla((fp as u64).wrapping_add(768), 8);
	v12 = lda_u32(add64(a0, splat64(420u64 as u64)), v2);
	v13 = add_r(splat(384u32 as u32), v12);
	v14 = add_r(a1, splat(8u32 as u32));
	v16 = lda_u32(add64(a0, splat64(384u64 as u64)), v2);
	v22 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v14, mul_r(splat(8u32 as u32), v16)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	stj_u32(v2, add_r(v13, v22), |j| (((fp as u64).wrapping_add(768)).wrapping_add(j as u64 * 8)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(772), 8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(772)).wrapping_add(j as u64 * 8)) as *mut u8);
	v27 = fla((fp as u64).wrapping_add(1024), 8);
	cpyb((fp as u64).wrapping_add(1024).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(768), &v2, 8);
	return ;
}

/// `wn_vfind`, called.
pub(super) unsafe extern "C" fn i2010317a66a19bb0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v37: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v3 = k;
		v14 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v16 = (!((v14 != 0u64)));
		if v16 {
			v23 = splat(if v16 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
			v21 = cgt_r(a4, splat(v20 as u32));
			v23 = v21;
			break 'b3;
		}
	}
	'b6: {
		v24 = v23;
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(1536), 4);
			v37 = (fp as u64).wrapping_add(1536);
			v30 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i5cfea3fa48598f55(cx, fp.wrapping_add(6656), v26[0], v26[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a4[0], a4[1], true, a5[0], a5[1], a5[2], a5[3], v37) };
			v31 = { let c0: R<4> = splat64(a0 as u64); ia90345de6df01d57(cx, fp.wrapping_add(6656), v26[0], v26[1], c0[0], c0[1], c0[2], c0[3], 1u32, a3[0], a3[1], v37, v30[0], v30[1]) };
			v32 = bsl_r(v26, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b6;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v35;
}

/// `wv_index`, called.
pub(super) unsafe extern "C" fn i20148865b6de0e99(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = idf28780716c62a89(cx, fp.wrapping_add(3072), v1[0], v1[1], v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = i59fadeedc71e6652(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						v33 = ic6d320bd62f5baee(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, v16);
						if v31 {
							if ((v33 != 4294967295u32)) {
								(v16, v17) = (v33, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn i202b5ffafb710efa(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i710ad990b0233cb3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_seal`'s chunk of every lane.
pub(super) unsafe fn i20665c3bf1cdc8ed(cx: Cx) {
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
	ic6129a9e898b1199(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe extern "C" fn i2071739fbfb362e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v22: R<2>;
	let mut v64: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<4>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u32;
	let mut v143: R<2>;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v166: u32;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v192: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v175: bool;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v224: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v177: R<2>;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v211: bool;
	let mut v236: R<2>;
	let mut v238: u32;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v261: u32;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v189: R<2>;
	let mut v213: R<2>;
	let mut v215: u32;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v247: bool;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v293: u32;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v300: u32;
	let mut v249: R<2>;
	let mut v251: u32;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v304: u32;
	let mut v305: u64;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v315: R<2>;
	let mut v313: R<2>;
	let mut v324: u32;
	let mut v331: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v358: R<2>;
	let mut v350: u32;
	v22 = k;
	v64 = 0u32;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(40448);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23552), v22[0], v22[1], v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v22) & 7] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = i21caf6f2fed31640(cx, fp.wrapping_add(23552), v22[0], v22[1], a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23552), v22[0], v22[1], v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v101 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v22, v121);
			v123 = bic_r(v22, v122);
			v124 = any(&v123);
			if v124 {
				'b32: {
					v127 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v123[0], v123[1], v73, v127);
					v130 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v123[0], v123[1], v73, v130);
					v133 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v123[0], v123[1], v73, v133);
					v136 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v137 = v134.wrapping_add(324u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = (((v137 as u64)) as *const u32).read_unaligned();
					v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v114), splat(0u32 as u32))));
					if ((v136 == 0u32)) {
						'b16: {
							v148 = (((v128.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
							v150 = (((v128.wrapping_add(592u64) as u64)) as *const u32).read_unaligned();
							v151 = v148.wrapping_add(v150);
							v152 = { let w0 = words2(v114); let w1 = words2(splat(v151 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
							v154 = clt_r(v152, splat(v148 as u32));
							v155 = and_r(v123, v154);
							v156 = bic_r(v123, v154);
							v157 = any(&v155);
							if v157 {
								v166 = (((v128.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v168 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v152));
								v171 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v155, v168), 1);
								v174 = v171;
								break 'b16;
							} else {
								v174 = splat(v64 as u32);
								break 'b16;
							}
						}
						'b28: {
							v175 = any(&v156);
							if v175 {
								v177 = sub_r(v152, splat(v148 as u32));
								v179 = (((v128.wrapping_add(596u64) as u64)) as *const u32).read_unaligned();
								v181 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v177));
								v184 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v156, v181), 1);
								v185 = bsl_r(v156, v184, v174);
								v188 = v185;
								break 'b28;
							} else {
								v188 = v174;
								break 'b28;
							}
						}
						v189 = { let w0 = words2(v114); let w1 = words2(splat(v151 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
						(v161, v162, v163) = (v188, v189, splat(0u32 as u32));
						break 'b32;
					} else {
						if ((v136 == 1u32)) {
							'b23: {
								v192 = (((v128.wrapping_add(544u64) as u64)) as *const u32).read_unaligned();
								v194 = clt_r(v114, splat(v192 as u32));
								v195 = and_r(v123, v194);
								v196 = bic_r(v123, v194);
								v197 = any(&v195);
								if v197 {
									v202 = (((v128.wrapping_add(548u64) as u64)) as *const u32).read_unaligned();
									v204 = add_r(splat(v202 as u32), mul_r(splat(4u32 as u32), v114));
									v207 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v195, v204), 1);
									v210 = v207;
									break 'b23;
								} else {
									v210 = splat(v64 as u32);
									break 'b23;
								}
							}
							v211 = any(&v196);
							if v211 {
								v213 = sub_r(v114, splat(v192 as u32));
								v215 = (((v128.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
								v217 = add_r(splat(v215 as u32), mul_r(splat(4u32 as u32), v213));
								v220 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v196, v217), 1);
								v221 = bsl_r(v196, v220, v210);
								(v161, v162, v163) = (v221, splat(0u32 as u32), splat(0u32 as u32));
								break 'b32;
							} else {
								(v161, v162, v163) = (v210, splat(0u32 as u32), splat(0u32 as u32));
								break 'b32;
							}
						} else {
							if ((v136 == 2u32)) {
								'b31: {
									v224 = ie3990e40399e7633(cx, fp.wrapping_add(23552), v123[0], v123[1], v128, v131);
									v226 = (((v128.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
									v227 = v226.wrapping_sub(v224);
									v229 = clt_r(v114, splat(v227 as u32));
									v230 = and_r(v123, v229);
									v231 = bic_r(v123, v229);
									v232 = any(&v230);
									if v232 {
										v236 = add_r(splat(v224 as u32), v114);
										v238 = (((v128.wrapping_add(556u64) as u64)) as *const u32).read_unaligned();
										v240 = add_r(splat(v238 as u32), mul_r(splat(4u32 as u32), v236));
										v243 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v230, v240), 1);
										v246 = v243;
										break 'b31;
									} else {
										v246 = splat(v64 as u32);
										break 'b31;
									}
								}
								v247 = any(&v231);
								if v247 {
									v249 = sub_r(v114, splat(v227 as u32));
									v251 = (((v128.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
									v253 = add_r(splat(v251 as u32), mul_r(splat(4u32 as u32), v249));
									v256 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v231, v253), 1);
									v257 = bsl_r(v231, v256, v246);
									(v161, v162, v163) = (v257, splat(0u32 as u32), splat(0u32 as u32));
									break 'b32;
								} else {
									(v161, v162, v163) = (v246, splat(0u32 as u32), splat(0u32 as u32));
									break 'b32;
								}
							} else {
								if ((v136 == 6u32)) {
									v261 = (((v128.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
									v263 = add_r(splat(v261 as u32), mul_r(splat(4u32 as u32), v114));
									v266 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v123, v263), 1);
									(v161, v162, v163) = (v266, splat(0u32 as u32), splat(0u32 as u32));
									break 'b32;
								} else {
									if ((v136 == 5u32)) {
										v271 = (((v128.wrapping_add(600u64) as u64)) as *const u32).read_unaligned();
										v272 = { let w0 = words2(v114); let w1 = words2(splat(v271 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
										v274 = (((v128.wrapping_add(604u64) as u64)) as *const u32).read_unaligned();
										v276 = add_r(splat(v274 as u32), mul_r(splat(4u32 as u32), v272));
										v279 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v123, v276), 1);
										v280 = { let w0 = words2(v114); let w1 = words2(splat(v271 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
										v284 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v280), splat(1u32 as u32))));
										v287 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v123, v284), 1);
										(v161, v162, v163) = (v279, v280, v287);
										break 'b32;
									} else {
										'b44: {
											v290 = (((v128.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
											v291 = { let w0 = words2(v114); let w1 = words2(splat(v290 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
											v293 = (((v128.wrapping_add(564u64) as u64)) as *const u32).read_unaligned();
											v295 = add_r(splat(v293 as u32), mul_r(splat(4u32 as u32), v291));
											v298 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v123, v295), 1);
											v300 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
											if ((v300 != 0u32)) {
												v304 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
												v305 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v123[0], v123[1], v73, v304);
												v308 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), ({ let w0 = words2(v114); let w1 = words2(splat(v290 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) })));
												v311 = ldg_u32_o((0u64.wrapping_add((v305 as u64))) as *const u8, ix_on(v123, v308), 1);
												v315 = v311;
												break 'b44;
											} else {
												v313 = { let w0 = words2(v114); let w1 = words2(splat(v290 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
												v315 = v313;
												break 'b44;
											}
										}
										v319 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v315), splat(1u32 as u32))));
										v322 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v123, v319), 1);
										(v161, v162, v163) = (v298, v315, v322);
										break 'b32;
									}
								}
							}
						}
					}
				}
				'b43: {
					if v124 {
						if ((0u32 < v138)) {
							v324 = 0u32;
							'l45: loop {
								v325 = 4u32.wrapping_mul(v324);
								v326 = add_r(v143, splat(v325 as u32));
								{ let i = words2(v326); stj_u32(v123, splat(0u32 as u32), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v124 {
									v350 = v324.wrapping_add(1u32);
									if v124 {
										if ((v350 < v138)) {
											v324 = v350;
											continue 'l45;
										} else {
											break 'b43;
										}
									} else {
										break 'b43;
									}
								} else {
									break 'b43;
								}
							}
						} else {
							break 'b43;
						}
					} else {
						break 'b43;
					}
				}
				v331 = add_r(v143, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v331, 1, v123, v161);
				v335 = add_r(v143, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v335, 1, v123, v162);
				v339 = add_r(v143, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v339, 1, v123, splat(1u32 as u32));
				if ((v138 > 4u32)) {
					v358 = add_r(v143, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v358, 1, v123, v163);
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

/// `phase_ixmarks`, called.
pub(super) unsafe extern "C" fn i20867a7d3e902acd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v20 = add64(a2, splat64(24u64 as u64));
	v21 = lda_u32(v20, v3);
	v22 = { let w0 = words2(a4); let w1 = words2(v21); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v23 = lda_u32(v20, v3);
	v24 = { let w0 = words2(a4); let w1 = words2(v23); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v25 = lda_u32(a2, v3);
	v27 = cge_r(v22, v25);
	v28 = and_r(v3, v27);
	v29 = bic_r(v3, v28);
	v30 = any(&v29);
	if v30 {
		v32 = i4f9071272bdb08ca(cx, fp.wrapping_add(16384), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v22[0], v22[1]);
		v33 = i4f9071272bdb08ca(cx, fp.wrapping_add(26624), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v22[0], v22[1]);
		v37 = lda_u32_o(add64(a0, cat_w(add_r(v33, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v29);
		v39 = cne_r(v37, splat(0u32 as u32));
		v40 = and_r(v29, v39);
		v41 = orr_r(v28, v40);
		v42 = bic_r(v29, v41);
		v43 = any(&v42);
		if v43 {
			v46 = lda_u64(a1, v42);
			v51 = lda_u32_o(add64(v46, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v42);
			v52 = lda_u64(a1, v42);
			v53 = add64(a1, splat64(20u64 as u64));
			v54 = lda_u32(v53, v42);
			v59 = lda_u64_o(add64(v52, cat_w(add_r(v54, mul_r(splat(8u32 as u32), v51)), R([vdupq_n_u32(0); 2]))), v42);
			v60 = add_r(v32, splat(32u32 as u32));
			v61 = (!3u32);
			v63 = cat_w(and_r(v60, splat(v61 as u32)), R([vdupq_n_u32(0); 2]));
			v66 = lda_u32_o(add64(a0, cat_w(v60, R([vdupq_n_u32(0); 2]))), v42);
			v70 = lo::<2, 4>(add64(v63, mul64(sx64(v66), splat64((4i64 as i64) as u64))));
			v71 = lo::<2, 4>(v59);
			v73 = lda_u32(add64(a2, splat64(32u64 as u64)), v42);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v70, mul_r(splat(4u32 as u32), and_r(v71, sub_r(v73, splat(1u32 as u32))))), R([vdupq_n_u32(0); 2]))), v42);
			v82 = lo::<2, 4>(shr64(v59, (32u64 as u32) % 64));
			v83 = (!1u32);
			v84 = and_r(v82, splat(v83 as u32));
			(v87, v88, v89) = (v42, v24, v10);
			'l5: loop {
				v90 = any(&v87);
				if v90 {
					v92 = cgt_r(v88, v80);
					v96 = and_r(v92, cgt_r(add_r(v88, splat(8u32 as u32)), v24));
					v97 = and_r(v87, v96);
					v98 = any(&v97);
					if v98 {
						'b14: {
							v101 = lda_u64(a1, v97);
							v102 = lda_u32(v20, v97);
							v110 = lda_u32(add64(v101, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v22, v102), v88), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v97);
							v111 = lda_u64(a1, v97);
							v112 = lda_u32(v53, v97);
							v117 = lda_u64(add64(v111, cat_w(add_r(v112, mul_r(splat(8u32 as u32), v110)), R([vdupq_n_u32(0); 2]))), v97);
							v122 = cne_r(and_r((lo::<2, 4>(shr64(v117, (32u64 as u32) % 64))), splat(v83 as u32)), v84);
							v123 = and_r(v97, v122);
							v124 = bic_r(v97, v89);
							v125 = bic_r(v124, v123);
							v126 = bic_r(v125, v41);
							v127 = any(&v126);
							if v127 {
								'b15: {
									v130 = add64(a2, splat64(40u64 as u64));
									v131 = lda_u32(v20, v126);
									v132 = { let w0 = words2(v110); let w1 = words2(v131); let mut _o = [0u32; 8]; let mut _m = bits(&v126); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
									v133 = lda_u32(v20, v126);
									v135 = { let c0: R<2> = ({ let w0 = words2(v51); let w1 = words2(v133); let mut _o = [0u32; 8]; let mut _m = bits(&v126); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }); if920ff3db8932604(cx, fp.wrapping_add(16384), v126[0], v126[1], v130[0], v130[1], v130[2], v130[3], v132[0], v132[1], c0[0], c0[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1]) };
									v136 = v135;
									v137 = and_r(v126, v136);
									v138 = any(&v137);
									if v138 {
										v146 = add_r(v32, splat(48u32 as u32));
										v148 = cat_w(and_r(v146, splat(v61 as u32)), R([vdupq_n_u32(0); 2]));
										v151 = lda_u32(add64(a0, cat_w(v146, R([vdupq_n_u32(0); 2]))), v137);
										v155 = lo::<2, 4>(add64(v148, mul64(sx64(v151), splat64((4i64 as i64) as u64))));
										v159 = add64(a0, cat_w(add_r(v155, mul_r(splat(4u32 as u32), v24)), R([vdupq_n_u32(0); 2])));
										v160 = lda_u32(v159, v137);
										sta_u32(v159, v137, orr_r(v160, splat(1u32 as u32)));
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v165 = orr_r(v89, v126);
								v141 = v165;
								break 'b14;
							} else {
								v141 = v89;
								break 'b14;
							}
						}
						v142 = bic_r(v97, v141);
						v143 = bic_r(v142, v41);
						v144 = any(&v143);
						if v144 {
							v167 = sub_r(v88, splat(1u32 as u32));
							(v87, v88, v89) = (v143, v167, v141);
							continue 'l5;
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

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn i208eee89120f8f1a(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i9e1f0b7ef2a61239(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_enc_items`'s chunk of every lane.
pub(super) unsafe fn i2097ce150414b105(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i7854957eedbaa9ea(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_encplan_items`'s chunk of every lane.
pub(super) unsafe fn i20e39dabbd1cd425(cx: Cx) {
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
	let mut v64: R<2>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	if873d3821a27b8fe(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `po_kind`, called.
pub(super) unsafe extern "C" fn i20eb6c5bc6af9f07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = clt_r(a2, splat(64u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v18);
		v21 = any(&v19);
		if v21 {
			v24 = v15.wrapping_add(1712u32).wrapping_add(1688u32);
			v26 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), a2));
			v29 = ldg_u64_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v19, v26), 1);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v20);
		if v33 {
			v35 = a1.wrapping_add(72u64);
			v36 = i8a99bc9135b3af1c(cx, fp.wrapping_add(11776), v20[0], v20[1], a0, a1, a2[0], a2[1]);
			v37 = if1d399ae339d6e3d(cx, fp.wrapping_add(11776), v20[0], v20[1], a0, v16, v35, v36[0], v36[1]);
			v38 = bsl_w(v20, v37, v32);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v32;
			break 'b6;
		}
	}
	return v41;
}

/// `wv_writer`, called.
pub(super) unsafe extern "C" fn i20f49fc1ce9d7c95(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v25: u32;
	let mut v40: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	'b3: {
		v2 = k;
		v17 = a2.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v18.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v25 != 1610612737u32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v29 = (((v17 as u64)) as *const u32).read_unaligned();
			v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = ib7895ca422e7f5ad(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, v36, a4);
			v38 = iba7d5b6a6325eb48(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, v37);
			if v38 {
				v40 = 4294967295u32;
				break 'b3;
			} else {
				v43 = i3687063f21585c01(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, v37);
				if v43 {
					v40 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v46 = i0e41154ee14df17a(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, a3, a4, a5);
						v47 = (v46 != 4294967295u32);
						if v47 {
							v49 = (v46 != 4294967294u32);
							v52 = v49;
							break 'b10;
						} else {
							v52 = v47;
							break 'b10;
						}
					}
					'b13: {
						if v52 {
							v54 = (v46 != 4294967293u32);
							v57 = v54;
							break 'b13;
						} else {
							v57 = v52;
							break 'b13;
						}
					}
					'b16: {
						if v57 {
							v59 = (v46 != 4294967292u32);
							v62 = v59;
							break 'b16;
						} else {
							v62 = v57;
							break 'b16;
						}
					}
					if v62 {
						v40 = v46;
						break 'b3;
					} else {
						v40 = 4294967295u32;
						break 'b3;
					}
				}
			}
		}
	}
	return v40;
}

/// `wave_seed_open_items_inner`, called.
pub(super) unsafe extern "C" fn i211c3a80a2c2a700(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `enc_resid`, called.
pub(super) unsafe extern "C" fn i2147c22a8b2251fc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<4>;
	v1 = k;
	v11 = a1;
	v12 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v13 = fla((fp as u64).wrapping_add(6144), 16);
	v14 = add64(v13, splat64(0u64 as u64));
	stj_u64(v1, v11, |j| (((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v16 = add64(v13, splat64(8u64 as u64));
	stj_u64(v1, v12, |j| (((fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(6144), &v1, 16);
	v21 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v23 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v24 = fla((fp as u64).wrapping_add(2560), 16);
	v25 = (fp as u64).wrapping_add(2560);
	v26 = (fp as u64).wrapping_add(6656);
	if95d7daad2277ee3(cx, fp.wrapping_add(5120), v1[0], v1[1], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v25.wrapping_sub(v26));
	v30 = ld_u64(((fp as u64).wrapping_add(2560).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v32 = ld_u64(((fp as u64).wrapping_add(2560).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v33 = fla((fp as u64).wrapping_add(3072), 16);
	v34 = add64(v21, v30);
	stj_u64(v1, v34, |j| (((fp as u64).wrapping_add(3072)).wrapping_add(j as u64 * 16)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(3080), 16);
	v37 = v23;
	v39 = add64(v37, v32);
	v41 = lt64(v34, v21);
	v42 = bic_r(v1, v41);
	stj_u64(v1, add64(v39, cat_w(bsl_r(v42, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((fp as u64).wrapping_add(3080)).wrapping_add(j as u64 * 16)) as *mut u8);
	v48 = a0;
	v49 = sar64(a0, ((63i64 as i64) as u32) % 64);
	stj_u64(v1, v48, |j| (((fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v1, v49, |j| (((fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v52 = fla((fp as u64).wrapping_add(4096), 16);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(6144), &v1, 16);
	v54 = fla((fp as u64).wrapping_add(3584), 16);
	v55 = (fp as u64).wrapping_add(3584);
	i00a3331591095c34(cx, fp.wrapping_add(5120), v1[0], v1[1], v52[0], v52[1], v52[2], v52[3], v33[0], v33[1], v33[2], v33[3], v55.wrapping_sub(v26));
	v58 = fla((fp as u64).wrapping_add(4608), 16);
	cpyb((fp as u64).wrapping_add(4608).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `wave_filter_count_inner`, called.
pub(super) unsafe extern "C" fn i214a0f75746e920c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v169: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v11[0], v11[1], v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v11) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = v73.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v98);
			v101 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v101);
			v104 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = v76.wrapping_add(8u64);
			v106 = (((v105 as u64)) as *const u32).read_unaligned();
			v108 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v109 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v108);
			v110 = (fp as u64).wrapping_add(19712);
			v111 = (fp as u64).wrapping_add(28672);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(25088), v11[0], v11[1], v73, v99, v102, 8u32, v104, v106, v109, v110.wrapping_sub(v111));
			v114 = fla((fp as u64).wrapping_add(19712), 56);
			v115 = (l64(v114)[first(&v11) & 7] as u64);
			core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
			v119 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v124 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v11, v126);
			v128 = bic_r(v11, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v132);
				v135 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v135);
				v137 = v73.wrapping_add(20u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v138);
				v140 = (((v76 as u64)) as *const u32).read_unaligned();
				v141 = (((v105 as u64)) as *const u32).read_unaligned();
				v142 = if7336f39ab95a417(cx, fp.wrapping_add(25088), v128[0], v128[1], v133, v139, v136, v119[0], v119[1], v140, 5u32, v141);
				v144 = ceq_r(v142, splat(4294967295u32 as u32));
				v145 = and_r(v128, v144);
				v146 = orr_r(v127, v145);
				v147 = bic_r(v128, v146);
				v148 = any(&v147);
				if v148 {
					v152 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v152);
					v155 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v155);
					v157 = (((v137 as u64)) as *const u32).read_unaligned();
					v158 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v157);
					v159 = (((v97 as u64)) as *const u32).read_unaligned();
					v160 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v159);
					v161 = i7a95acc93659e47d(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v133, v153, v156, v158, v160, v110, v136, v119[0], v119[1], v142[0], v142[1], 5u32);
					v163 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v119), splat(3u32 as u32))));
					v169 = add64(splat64(v136 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v167, 1, v147, orr_r(splat(1342177280u32 as u32), v161));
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

