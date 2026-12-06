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
pub(super) unsafe fn idea6d145f6625e99(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<1>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<2>;
	let mut v260: u64;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<1>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v377: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v303: u32;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v359: u32;
	let mut v369: R<2>;
	let mut v371: u64;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v378: R<1>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<1>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v402: u64;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v421: u32;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v451: R<2>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v468: R<1>;
	let mut v464: u32;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v481: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(37888), v14);
	v69 = (fp as u64).wrapping_add(54784);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = if762121b01fc084b(cx, fp.wrapping_add(37888), v14, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = id2ad57e00e046617(cx, fp.wrapping_add(37888), v14, v72);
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
			v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(37888), v14, v66, v136);
			v138 = (fp as u64).wrapping_add(37888);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = icf4e1a1928d3c175(cx, fp.wrapping_add(44544), v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(37888), v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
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
									v175 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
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
								v191 = i4374342fc72ace2b(cx, fp.wrapping_add(37888), v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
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
							v212 = fla((fp as u64).wrapping_add(32000), 4);
							{ let p = ((fp as u64).wrapping_add(32000)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v204.0[r], v.0[r], o)); } }
							v214 = (fp as u64).wrapping_add(22528);
							v215 = (fp as u64).wrapping_add(31744);
							v216 = i92c8d303d33791fc(cx, fp.wrapping_add(37888), v204, v66, v80, v83, v159, v214, v215);
							v217 = fla((fp as u64).wrapping_add(32512), 152);
							zrob((fp as u64).wrapping_add(32512), &v204, 152);
							zro(at((fp as u64).wrapping_add(32512), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32512)).wrapping_add(j as u64 * 152)) as *mut u8);
							v221 = fla((fp as u64).wrapping_add(32548), 152);
							zro(at((fp as u64).wrapping_add(32548), iota(0), 152), &v204, 36);
							stj_u32(v204, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32548)).wrapping_add(j as u64 * 152)) as *mut u8);
							v224 = fla((fp as u64).wrapping_add(32584), 152);
							zro(at((fp as u64).wrapping_add(32584), iota(0), 152), &v204, 72);
							stj_u64(v204, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32584)).wrapping_add(j as u64 * 152)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(32656), 152);
							stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32656)).wrapping_add(j as u64 * 152)) as *mut u8);
							v229 = fla((fp as u64).wrapping_add(32660), 152);
							stj_u32(v204, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32660)).wrapping_add(j as u64 * 152)) as *mut u8);
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v217)[first(&v204) & 15] as u64);
							v233 = (l64(v212)[first(&v204) & 15] as u64);
							v234 = ief71e401b16828f8(cx, fp.wrapping_add(37888), v204, v214, v232, v216, v233);
							v235 = (words1(v234)[first(&v204) & 15] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(16 * r)) }]);
							v239 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (fp as u64).wrapping_add(22704);
							v247 = (((v246 as u64)) as *const i64).read_unaligned();
							(((v245 as u64)) as *mut i64).write_unaligned(v247);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v251 = orr_r(v203, v204);
							(v208, v209) = (v48, v251);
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
							(v256, v257) = (v208, 0u32);
							'l37: loop {
								v258 = fla((fp as u64).wrapping_add(22528), 36);
								v260 = ((v257 as u64)).wrapping_mul(4u64);
								stj_u32(v256, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v260 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v263 = bic_r(v256, v209);
								v264 = any(&v263);
								if v264 {
									v270 = v257.wrapping_add(1u32);
									if v264 {
										if ((v270 < 9u32)) {
											(v256, v257) = (v263, v270);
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
					v266 = bic_r(v208, v209);
					v278 = 0u32;
					'l41: loop {
						'b50: {
							v279 = any(&v266);
							if v279 {
								v285 = ((v278 < v153));
								if v285 {
									'b56: {
										v288 = add_r(splat(v278 as u32), a30);
										if v279 {
											v291 = 0u32;
											'l55: loop {
												'b67: {
													v293 = clt_r(v288, splat(v153 as u32));
													v294 = and_r(v266, v293);
													v295 = bic_r(v266, v293);
													v296 = any(&v294);
													if v296 {
														v303 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v307 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v310 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v294, v307), 1);
														v313 = v310;
														break 'b67;
													} else {
														v313 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v314 = bsl_r(v295, splat(0u32 as u32), v313);
													v315 = fla((fp as u64).wrapping_add(24832), 8);
													v316 = fla((fp as u64).wrapping_add(25088), 8);
													i94594d00166cdb52(cx, fp.wrapping_add(37888), v266, v314, a30, a31, a27);
													v318 = fla((fp as u64).wrapping_add(40960), 8);
													cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(40960), &v266, 8);
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 1])));
														v331 = fla((fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words1(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v341 = fla((fp as u64).wrapping_add(22528), 36);
												v343 = ((v291 as u64)).wrapping_mul(4u64);
												v344 = add64(v341, splat64(v343 as u64));
												v345 = fla((fp as u64).wrapping_add(24836), 8);
												v346 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v347 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))) as *const u8, iota(0), 36);
												stj_u32(v266, add_r(v347, v346), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v279 {
													v351 = v291.wrapping_add(1u32);
													if v279 {
														if ((v351 < 9u32)) {
															v291 = v351;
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
									if v279 {
										v359 = v278.wrapping_add(a31);
										v278 = v359;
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
							v281 = and_r(v266, v94);
							v282 = any(&v281);
							if v282 {
								'b65: {
									if v282 {
										(v366, v367, v368) = (v281, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v369 = fla((fp as u64).wrapping_add(22528), 36);
												v371 = ((v367 as u64)).wrapping_mul(4u64);
												v372 = add64(v369, splat64(v371 as u64));
												v373 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
												v374 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
												if ((v374 == 0u32)) {
													v396 = 0u32;
													break 'b74;
												} else {
													v390 = (((base_on(&v366, (v80.wrapping_add((((4u32.wrapping_add(v367) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v391 = icf4e1a1928d3c175(cx, fp.wrapping_add(37888), v366, v66, v390);
													v392 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = i4c90fc69e944046a(cx, fp.wrapping_add(37888), v366, v391, v393);
													v396 = v394;
													break 'b74;
												}
											}
											if any(&v366) { (((a28.wrapping_add(v371) as u64)) as *mut u32).write_unaligned(v396); }
											v402 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v367)) as u64)));
											v404 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
											v405 = bic_r(v366, v404);
											v406 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v407 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v410 = (words1(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 15] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words1(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 15] as u32);
											v417 = bsl_r(v366, add_r(v368, splat(v415 as u32)), v368);
											v418 = bic_r(v366, v209);
											v419 = any(&v418);
											if v419 {
												v421 = v367.wrapping_add(1u32);
												if v419 {
													if ((v421 < 9u32)) {
														(v366, v367, v368) = (v418, v421, v417);
														continue 'l64;
													} else {
														v377 = v417;
														break 'b65;
													}
												} else {
													v377 = v417;
													break 'b65;
												}
											} else {
												v377 = v417;
												break 'b65;
											}
										}
									} else {
										v377 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v378 = bic_r(v281, v209);
								v379 = v137.wrapping_add(336u64);
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 1])))[last(&v378)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v429, v430) = (v266, a30);
						'l66: loop {
							v431 = any(&v429);
							if v431 {
								v434 = clt_r(v430, splat(v153 as u32));
								v435 = and_r(v429, v434);
								v436 = any(&v435);
								if v436 {
									'b87: {
										if v436 {
											(v441, v442) = (v435, 0u32);
											'l86: loop {
												'b98: {
													v445 = 428u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 1])));
													v454 = a28.wrapping_add((((v442 as u64)).wrapping_mul(4u64)));
													v455 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v455 == 4294967295u32)) {
														v468 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v464 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
														v465 = ld_u32(base_on(&v441, 0u64.wrapping_add((v137 as u64))), ix_on(v441, v449), 1);
														v466 = add_r(splat(v464 as u32), v465);
														v468 = v466;
														break 'b98;
													}
												}
												{ let i = words1(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v470 = bic_r(v441, v209);
												v471 = any(&v470);
												if v471 {
													v473 = v442.wrapping_add(1u32);
													if v471 {
														if ((v473 < 9u32)) {
															(v441, v442) = (v470, v473);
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
									v458 = bic_r(v435, v209);
									v459 = any(&v458);
									if v459 {
										v481 = add_r(v430, splat(a31 as u32));
										(v429, v430) = (v458, v481);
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

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideac88d7b4de6859(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `ch_measure`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idec568c9876c276d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) {
	let mut v7: R<1>;
	let mut v18: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v187: i64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v194: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v149: u32;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v184: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v238: R<2>;
	let mut v385: u64;
	let mut v239: R<2>;
	let mut v386: u64;
	let mut v240: R<2>;
	let mut v387: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v278: u32;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v288: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v309: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v375: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v323: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: R<2>;
	let mut v388: u64;
	let mut v332: R<2>;
	let mut v389: u64;
	let mut v333: R<2>;
	let mut v390: u64;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v367: u32;
	v7 = k;
	v18 = R([vdupq_n_u32(0); 1]);
	v35 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
	v37 = add64(splat64(a1 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v35); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(v35, splat(4u32 as u32));
	v41 = add64(splat64(a1 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v39); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(v35, splat(8u32 as u32));
	v45 = add64(splat64(a1 as u64), cat_w(v43, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v43); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(v35, splat(12u32 as u32));
	v49 = add64(splat64(a1 as u64), cat_w(v47, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v47); stj_u32(v7, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v51 = i01dbc717503cf370(cx, fp.wrapping_add(15872), v7, a0, a2);
	v53 = ceq_r(v51, splat(4294967295u32 as u32));
	v54 = and_r(v7, v53);
	v55 = bic_r(v7, v54);
	v56 = any(&v55);
	if v56 {
		v58 = add64(a0, splat64(176u64 as u64));
		v59 = lda_u32(v58, v55);
		v60 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v55, a0, v59, a2, splat(0u32 as u32));
		v61 = lda_u32(v58, v55);
		v62 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v55, a0, v61, a2, splat(1u32 as u32));
		v63 = i806bd75d1122164d(cx, fp.wrapping_add(15872), v55, a0, splat64(a1 as u64), v60, v62);
		v64 = i3f749a9e0b15b2cb(cx, fp.wrapping_add(15872), v55, a0, v60, v62, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
		(v67, v68, v69, v70, v71, v72, v73) = (v55, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v74 = any(&v67);
				if v74 {
					v80 = cne_r(v68, splat(4294967295u32 as u32));
					v81 = and_r(v67, v80);
					v82 = any(&v81);
					if v82 {
						'b13: {
							v85 = add64(a0, splat64(180u64 as u64));
							v86 = lda_u32(v85, v81);
							v87 = i619b1e4c01709e64(cx, fp.wrapping_add(23552), v81, a0, v86, v68, splat(2u32 as u32));
							v88 = bsl_w(v81, v87, v69);
							v89 = lda_u32(v85, v81);
							v90 = i619b1e4c01709e64(cx, fp.wrapping_add(23552), v81, a0, v89, v68, splat(3u32 as u32));
							v91 = bsl_w(v81, v90, v70);
							v92 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v71);
							v93 = id22a2a6c809944da(cx, fp.wrapping_add(15872), v81, a0, v60, v62, v88, v91);
							v94 = lda_u32(v85, v81);
							v95 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v81, a0, v94, v68, splat(4u32 as u32));
							v97 = bsl_r(v81, add_r(v72, splat(1u32 as u32)), v72);
							v98 = cgt_r(v93, splat(16u32 as u32));
							v101 = and_r(v98, ceq_r(v73, splat(0u32 as u32)));
							v102 = and_r(v81, v101);
							v103 = bsl_r(v102, splat(2u32 as u32), v73);
							v105 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
							v108 = eq64(v95, splat64(((v105 as i64)) as u64));
							v109 = and_r(v81, v108);
							v110 = any(&v109);
							if v110 {
								v113 = lda_u32(v85, v109);
								v114 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v109, a0, v113, v68, splat(5u32 as u32));
								v116 = ceq_r(v93, splat(0u32 as u32));
								v117 = bic_r(v109, v116);
								v120 = i631f9663d1579c41(cx, fp.wrapping_add(15872), v109, a1, v114, bsl_r(v117, sub_r(v93, splat(1u32 as u32)), splat(0u32 as u32)));
								v121 = ceq_r(v120, splat(4294967295u32 as u32));
								v124 = and_r(v121, ceq_r(v103, splat(0u32 as u32)));
								v125 = and_r(v109, v124);
								v126 = bsl_r(v125, splat(10u32 as u32), v103);
								(v129, v130) = (v109, v126);
								break 'b13;
							} else {
								(v129, v130) = (v18, v103);
								break 'b13;
							}
						}
						'b21: {
							v131 = bic_r(v81, v129);
							v132 = bic_r(v131, v54);
							v133 = any(&v132);
							if v133 {
								'b24: {
									v136 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
									v138 = eq64(v95, splat64(((v136 as i64)) as u64));
									v139 = v138;
									v140 = bic_r(v132, v139);
									v141 = any(&v140);
									if v141 {
										v149 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
										v152 = bsl_r(v140, eq64(v95, splat64(((v149 as i64)) as u64)), v138);
										v155 = v152;
										break 'b24;
									} else {
										v155 = v138;
										break 'b24;
									}
								}
								v156 = v155;
								v157 = and_r(v132, v156);
								v158 = orr_r(v129, v157);
								v159 = bic_r(v132, v158);
								v160 = bic_r(v159, v54);
								v161 = any(&v160);
								if v161 {
									v163 = fla((fp as u64).wrapping_add(10496), 4);
									v164 = lda_u32(v85, v160);
									v165 = i619b1e4c01709e64(cx, fp.wrapping_add(15872), v160, a0, v164, v68, splat(5u32 as u32));
									v166 = i739bcc51bf7f2e50(cx, fp.wrapping_add(15872), v160, a1, v165, v93);
									{ let v = v166; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v160, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v168 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v169 = cne_r(v168, splat(4294967295u32 as u32));
									v171 = and_r(v169, ceq_r(v63, R([vdupq_n_u32(0); 1])));
									v172 = v171;
									v173 = and_r(v160, v172);
									v174 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v176 = and_r(v171, cne_r(v174, splat(6u32 as u32)));
									v179 = and_r(v176, ceq_r(v130, splat(0u32 as u32)));
									v180 = and_r(v160, v179);
									v181 = bsl_r(v180, splat(3u32 as u32), v130);
									v144 = v181;
									break 'b21;
								} else {
									v144 = v130;
									break 'b21;
								}
							} else {
								v144 = v130;
								break 'b21;
							}
						}
						v145 = bic_r(v81, v54);
						v146 = any(&v145);
						if v146 {
							v184 = i3f749a9e0b15b2cb(cx, fp.wrapping_add(15872), v145, a0, v60, v62, v92, v88, v91);
							(v67, v68, v69, v70, v71, v72, v73) = (v145, v184, v88, v91, v92, v97, v144);
							continue 'l3;
						} else {
							(v76, v77) = (v97, v144);
							break 'b8;
						}
					} else {
						(v76, v77) = (v72, v73);
						break 'b8;
					}
				} else {
					(v76, v77) = (v72, v73);
					break 'b8;
				}
			}
			if v56 {
				'b18: {
					v187 = ((-1i64 as i32) as i64);
					v188 = id22a2a6c809944da(cx, fp.wrapping_add(15872), v55, a0, v60, v62, splat64(v187 as u64), splat64(v187 as u64));
					v189 = add_r(v35, splat(16u32 as u32));
					v192 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v189), 1);
					v194 = (((a1.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
					v195 = add_r(v35, splat(20u32 as u32));
					v198 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v195), 1);
					v200 = add_r(splat(v194 as u32), mul_r(splat(168u32 as u32), v198));
					v202 = cgt_r(v76, splat(64u32 as u32));
					v203 = and_r(v55, v202);
					v204 = bic_r(v55, v202);
					v205 = bsl_r(v203, splat(1u32 as u32), v77);
					v206 = cgt_r(v188, splat(16u32 as u32));
					v209 = and_r(v206, ceq_r(v205, splat(0u32 as u32)));
					v210 = and_r(v204, v209);
					v211 = bsl_r(v210, splat(2u32 as u32), v205);
					v212 = ceq_r(v211, splat(0u32 as u32));
					v215 = and_r(v212, cgt_r(v192, splat(0u32 as u32)));
					v216 = and_r(v55, v215);
					v217 = any(&v216);
					if v217 {
						v220 = if84ad9eec3ffdbb0(cx, fp.wrapping_add(15872), v216, a0, splat64(a1 as u64), v200, v192, v60, v62, v63);
						v221 = bsl_r(v216, v220, v211);
						v224 = v221;
						break 'b18;
					} else {
						v224 = v211;
						break 'b18;
					}
				}
				'b27: {
					v226 = cne_r(v224, splat(0u32 as u32));
					v227 = and_r(v55, v226);
					v228 = any(&v227);
					if v228 {
						{ let i = words1(v47); stj_u32(v227, v224, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v231 = orr_r(v54, v227);
						v234 = v231;
						break 'b27;
					} else {
						v234 = v54;
						break 'b27;
					}
				}
				v235 = bic_r(v55, v234);
				v236 = any(&v235);
				if v236 {
					v238 = fla((fp as u64).wrapping_add(10496), 4);
					v385 = (fp as u64).wrapping_add(10496);
					v239 = fla((fp as u64).wrapping_add(10752), 4);
					v386 = (fp as u64).wrapping_add(10752);
					v240 = fla((fp as u64).wrapping_add(11008), 4);
					v387 = (fp as u64).wrapping_add(11008);
					v241 = id84c694807a3f643(cx, fp.wrapping_add(15872), v235, a0, splat64(a1 as u64), v60, v62, 0u32, splat(0u32 as u32), v200, v192, v385, v386, v387);
					v242 = v63;
					v243 = bic_r(v235, v242);
					v245 = add_r(v241, bsl_r(v243, splat(1u32 as u32), splat(0u32 as u32)));
					v246 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v249 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v245, splat(1u32 as u32))));
					v252 = add_r(v249, mul_r(splat(4u32 as u32), add_r(v246, v188)));
					v253 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v255 = bsl_r(v243, add_r(splat(2u32 as u32), v253), splat(1u32 as u32));
					v256 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					(v259, v260, v261, v262, v263, v264) = (v235, 0u32, v252, v245, v256, v255);
					'l32: loop {
						'b37: {
							v265 = any(&v259);
							if v265 {
								v273 = clt_r(splat(v260 as u32), v192);
								v274 = and_r(v259, v273);
								v275 = any(&v274);
								if v275 {
									'b43: {
										v278 = 168u32.wrapping_mul(v260);
										v279 = add_r(v200, splat(v278 as u32));
										if v275 {
											(v282, v283, v284, v285, v286, v287) = (v274, 1u32, v261, v262, v263, v264);
											'l42: loop {
												'b48: {
													v288 = (v283 == 1u32);
													if v288 {
														v299 = add_r(v279, splat(32u32 as u32));
														v302 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v299), 1);
														v309 = v302;
														break 'b48;
													} else {
														v304 = add_r(v279, splat(36u32 as u32));
														v307 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v304), 1);
														v309 = v307;
														break 'b48;
													}
												}
												'b51: {
													if v288 {
														v311 = add_r(v279, splat(16u32 as u32));
														v314 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v311), 1);
														v315 = R([{ let r = 0usize; vpopcntq_u32(v314.0[r]) }]);
														v323 = v315;
														break 'b51;
													} else {
														v317 = add_r(v279, splat(12u32 as u32));
														v320 = ld_u32(base_on(&v282, 0u64.wrapping_add((a1 as u64))), ix_on(v282, v317), 1);
														v321 = add_r(v320, splat(1u32 as u32));
														v323 = v321;
														break 'b51;
													}
												}
												'b54: {
													v325 = ceq_r(v309, splat(0u32 as u32));
													v326 = and_r(v282, v325);
													v327 = bic_r(v282, v326);
													v328 = bic_r(v327, v234);
													v329 = any(&v328);
													if v329 {
														v331 = fla((fp as u64).wrapping_add(14080), 4);
														v388 = (fp as u64).wrapping_add(14080);
														v332 = fla((fp as u64).wrapping_add(14336), 4);
														v389 = (fp as u64).wrapping_add(14336);
														v333 = fla((fp as u64).wrapping_add(14592), 4);
														v390 = (fp as u64).wrapping_add(14592);
														v334 = id84c694807a3f643(cx, fp.wrapping_add(15872), v328, a0, splat64(a1 as u64), v60, v62, v283, v279, v200, v192, v388, v389, v390);
														v335 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v338 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v334, splat(1u32 as u32))));
														v341 = add_r(v338, mul_r(splat(4u32 as u32), add_r(v335, v323)));
														v343 = cgt_r(v341, v284);
														v344 = and_r(v328, v343);
														v345 = bsl_r(v344, v341, v284);
														v347 = cgt_r(v334, v285);
														v348 = and_r(v328, v347);
														v349 = bsl_r(v348, v334, v285);
														v350 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v352 = cgt_r(v350, v286);
														v353 = and_r(v328, v352);
														v354 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v355 = bsl_r(v353, v354, v286);
														v357 = bsl_r(v328, add_r(v287, v309), v287);
														(v360, v361, v362, v363) = (v345, v349, v355, v357);
														break 'b54;
													} else {
														(v360, v361, v362, v363) = (v284, v285, v286, v287);
														break 'b54;
													}
												}
												v364 = bic_r(v282, v234);
												v365 = any(&v364);
												if v365 {
													v367 = v283.wrapping_add(1u32);
													if v365 {
														if ((v367 <= 2u32)) {
															(v282, v283, v284, v285, v286, v287) = (v364, v367, v360, v361, v362, v363);
															continue 'l42;
														} else {
															(v290, v291, v292, v293) = (v360, v361, v362, v363);
															break 'b43;
														}
													} else {
														(v290, v291, v292, v293) = (v360, v361, v362, v363);
														break 'b43;
													}
												} else {
													(v290, v291, v292, v293) = (v360, v361, v362, v363);
													break 'b43;
												}
											}
										} else {
											(v290, v291, v292, v293) = (v261, v262, v263, v264);
											break 'b43;
										}
									}
									v294 = bic_r(v274, v234);
									v295 = any(&v294);
									if v295 {
										v375 = v260.wrapping_add(1u32);
										(v259, v260, v261, v262, v263, v264) = (v294, v375, v290, v291, v292, v293);
										continue 'l32;
									} else {
										(v267, v268, v269, v270) = (v290, v293, v291, v292);
										break 'b37;
									}
								} else {
									(v267, v268, v269, v270) = (v261, v264, v262, v263);
									break 'b37;
								}
							} else {
								(v267, v268, v269, v270) = (v261, v264, v262, v263);
								break 'b37;
							}
						}
						if v236 {
							{ let i = words1(v35); stj_u32(v235, v267, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words1(v39); stj_u32(v235, v268, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							{ let i = words1(v43); stj_u32(v235, orr_r(v269, R([{ let r = 0usize; vshlq_u32(v270.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		}
	} else {
		return ;
	}
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf0658853d0751ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = fla((fp as u64).wrapping_add(3584), 480);
		cpy(at((fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v1, 480);
		v17 = fla((fp as u64).wrapping_add(3804), 480);
		v18 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
		v19 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v18); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
		v27 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((fp as u64).wrapping_add(20224), 480);
			cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(3584), &v30, 480);
			v35 = i0d4daac7b98816d6(cx, fp.wrapping_add(36352), v30, a0, v33, v19);
			v39 = lda_u32_o(add64(a0, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(v50); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32_o(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = i51f6ef695f0ecfc3(cx, fp.wrapping_add(19968), v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64_o(v26, v1, v64);
	return ;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf2dd06e85d67562(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v55: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 15] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, 0u32);
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(splat(v34 as u32), v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, splat64((((v34 as u64)).wrapping_mul(4u64)) as u64));
						v50 = lda_u8(add64(a0, splat64(((v23.wrapping_add(8u32).wrapping_add(v34) as u64)) as u64)), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v55 = v34.wrapping_add(1u32);
							(v33, v34) = (v39, v55);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i99becdc0c03eee39(cx, fp.wrapping_add(0), v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf629e4ffa853bc8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v10: R<1>;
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
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v251: R<1>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v263: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v241: R<1>;
	let mut v274: u32;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(35840), v10);
	v61 = (fp as u64).wrapping_add(52736);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = if762121b01fc084b(cx, fp.wrapping_add(35840), v10, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = id2ad57e00e046617(cx, fp.wrapping_add(35840), v10, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 15] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = icf4e1a1928d3c175(cx, fp.wrapping_add(35840), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(35840);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(42496), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(35840), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 428u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i413b360c1f28e939(cx, fp.wrapping_add(35840), v10, v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 176);
				v175 = fla((fp as u64).wrapping_add(28160), 176);
				ie0c3ec2cb85a28d7(cx, fp.wrapping_add(35840), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(48128), 176);
				cpyb((fp as u64).wrapping_add(28160), (fp as u64).wrapping_add(48128), &v10, 176);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(28160), &v10, 176);
				v180 = i94cded25c19c5478(cx, fp.wrapping_add(35840), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b36: {
							v195 = add_r(splat(v193 as u32), a30);
							v196 = clt_r(v195, splat(v180 as u32));
							v197 = v196;
							v198 = and_r(v10, v197);
							v199 = any(&v198);
							if v199 {
								'b37: {
									v203 = cne_r(v195, splat(0u32 as u32));
									v204 = v203;
									v205 = and_r(v198, v204);
									v206 = any(&v205);
									if v206 {
										v222 = add64(v174, splat64(8u64 as u64));
										v223 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v224 = add64(v174, splat64(40u64 as u64));
										v225 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v226 = i607752d647370056(cx, fp.wrapping_add(36864), v205, v223, v224, v225, v195);
										v228 = bsl_r(v205, ceq_r(v226, splat(0u32 as u32)), v203);
										v231 = v228;
										break 'b37;
									} else {
										v231 = v203;
										break 'b37;
									}
								}
								'b43: {
									v232 = v231;
									v233 = and_r(v198, v232);
									v234 = any(&v233);
									if v234 {
										v236 = i451c7399dc8a6803(cx, fp.wrapping_add(36864), v233, v174, v195);
										v237 = bsl_r(v233, v236, v231);
										v240 = v237;
										break 'b43;
									} else {
										v240 = v231;
										break 'b43;
									}
								}
								v241 = bsl_r(v198, v240, v196);
								v209 = v241;
								break 'b36;
							} else {
								v209 = v196;
								break 'b36;
							}
						}
						'b42: {
							v210 = fla((fp as u64).wrapping_add(34816), 8);
							v211 = v209;
							v212 = bic_r(v10, v211);
							v213 = bsl_r(v212, splat(0u32 as u32), splat(1u32 as u32));
							v214 = fla((fp as u64).wrapping_add(35072), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(35840), v10, v213, a30, a31, a27);
							v216 = fla((fp as u64).wrapping_add(38912), 8);
							cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(38912), &v10, 8);
							cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35072), &v10, 8);
							v219 = and_r(v10, v211);
							v220 = any(&v219);
							if v220 {
								v243 = (((v144 as u64)) as *const u32).read_unaligned();
								v245 = v148.wrapping_add(36u32.wrapping_mul(v243));
								v246 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v251 = add_r(splat(v245 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v246)), splat(0u32 as u32))));
								{ let i = words1(v251); stj_u32(v219, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v255 = (((v144 as u64)) as *const u32).read_unaligned();
								v257 = v148.wrapping_add(36u32.wrapping_mul(v255));
								v258 = ld_u32(((fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v263 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v258)), splat(1u32 as u32))));
								{ let i = words1(v263); stj_u32(v219, v195, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b42;
							} else {
								break 'b42;
							}
						}
						v269 = fla((fp as u64).wrapping_add(34820), 8);
						v270 = ld_u32(((fp as u64).wrapping_add(34820)) as *const u8, iota(0), 8);
						v271 = add_r(v194, v270);
						v272 = any(&v10);
						if v272 {
							v274 = v193.wrapping_add(a31);
							if v272 {
								if ((v274 < v180)) {
									(v193, v194) = (v274, v271);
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

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfa918bd8b88263f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = icf4e1a1928d3c175(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie000161e1feccab8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]);
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(3072), v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i7d70aea768ffb0cc(cx, fp.wrapping_add(0), v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie022e1f2a3ce52c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v193: u64;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v129: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	'b5: {
		v3 = k;
		v23 = add64(a0, splat64(208u64 as u64));
		v24 = fla((fp as u64).wrapping_add(13824), 56);
		cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v3, 56);
		v26 = fla((fp as u64).wrapping_add(13876), 56);
		v27 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v28 = ceq_r(v27, splat(2u32 as u32));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = fla((fp as u64).wrapping_add(13868), 56);
		v32 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v34 = and_r(v28, ceq_r(v32, splat(1u32 as u32)));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla((fp as u64).wrapping_add(13864), 56);
		v38 = ld_u32(((fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v41 = and_r(v34, cne_r(v38, splat(0u32 as u32)));
		v42 = and_r(v3, v41);
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			v46 = fla((fp as u64).wrapping_add(10752), 4);
			v193 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v43, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v48 = i72d442f91096c75e(cx, fp.wrapping_add(13824), v43, a0, a1, a2, v193);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v43, v50);
			v52 = orr_r(v42, v51);
			v53 = bic_r(v43, v52);
			v54 = any(&v53);
			if v54 {
				v60 = lda_u64(add64(a0, splat64(224u64 as u64)), v53);
				v61 = fla((fp as u64).wrapping_add(19456), 56);
				cpy(at((fp as u64).wrapping_add(19456), iota(0), 56), l64(v23), &v53, 56);
				v63 = ld_u64(((fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
				v64 = fla((fp as u64).wrapping_add(19488), 56);
				v65 = ld_u32(((fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
				v70 = lda_u32_o(add64(v63, mul64(cat_w(add_r(v65, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v53);
				v71 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(22016), v53, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v53);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i01e04e347b5ca260(cx, fp.wrapping_add(13824), v53, a0);
				v78 = lda_u32_o(add64(v60, cat_w(v48, R([vdupq_n_u32(0); 1]))), v53);
				(v81, v82, v83, v84, v85) = (v53, v78, v52, a6, a6);
				'l6: loop {
					'b11: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b16: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i84ef849fe084e202(cx, fp.wrapping_add(13824), v96, a0, a1, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										v108 = ne64(v75, splat64(0u64 as u64));
										v109 = and_r(v103, v108);
										v110 = any(&v109);
										if v110 {
											{ let mut b = bits(&v109); if b != 0 { let a = l64(add64(v75, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v114 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v115 = mul_r(splat(4u32 as u32), v100);
									v120 = lda_u32(add64(v71, add64(v114, cat_w(v115, R([vdupq_n_u32(0); 1])))), v96);
									v122 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v120.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v123 = and_r(v96, v122);
									v124 = bic_r(v96, v123);
									v125 = bic_r(v124, v83);
									v126 = any(&v125);
									if v126 {
										'b22: {
											cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v125, 56);
											v133 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v134 = ceq_r(v133, splat(4u32 as u32));
											v135 = v134;
											v136 = and_r(v125, v135);
											v137 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v139 = and_r(v134, ceq_r(v137, splat(1u32 as u32)));
											v140 = v139;
											v141 = and_r(v125, v140);
											v142 = any(&v141);
											if v142 {
												v151 = ibf86343aaae0c354(cx, fp.wrapping_add(13824), v141, v71, v100, v74);
												v153 = lda_u32(add64(a0, splat64(256u64 as u64)), v141);
												v156 = bsl_r(v141, lt64s(cat_w(v153, R([vdupq_n_u32(0); 1])), v151), v139);
												v159 = v156;
												break 'b22;
											} else {
												v159 = v139;
												break 'b22;
											}
										}
										v160 = v159;
										v161 = and_r(v125, v160);
										v162 = orr_r(v123, v161);
										v163 = bic_r(v125, v162);
										v164 = bic_r(v163, v83);
										v165 = any(&v164);
										if v165 {
											v167 = i2f083d9894cbcea5(cx, fp.wrapping_add(13824), v164, a0, a1, v71, v100);
											v169 = ceq_r(v167, R([vdupq_n_u32(0); 1]));
											v170 = and_r(v164, v169);
											v171 = orr_r(v162, v170);
											v172 = bic_r(v164, v171);
											v173 = bic_r(v172, v83);
											v174 = any(&v173);
											if v174 {
												v178 = i36652f760ca8c752(cx, fp.wrapping_add(13824), v173, a0, a1, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v84);
												v179 = bsl_r(v173, v178, v84);
												if a3 {
													v182 = bsl_r(v173, v178, v85);
													v183 = orr_r(v83, v173);
													(v145, v146, v147) = (v183, v179, v182);
													break 'b21;
												} else {
													(v145, v146, v147) = (v83, v179, v85);
													break 'b21;
												}
											} else {
												(v145, v146, v147) = (v83, v84, v85);
												break 'b21;
											}
										} else {
											(v145, v146, v147) = (v83, v84, v85);
											break 'b21;
										}
									} else {
										(v145, v146, v147) = (v83, v84, v85);
										break 'b21;
									}
								}
								v148 = bic_r(v96, v145);
								v149 = any(&v148);
								if v149 {
									v186 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v190 = lda_u32(add64(v60, cat_w(add_r(v186, v115), R([vdupq_n_u32(0); 1]))), v148);
									(v81, v82, v83, v84, v85) = (v148, v190, v145, v146, v147);
									continue 'l6;
								} else {
									(v88, v89, v90) = (v145, v146, v147);
									break 'b11;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b11;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b11;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = bsl_r(v91, v89, v90);
					v57 = v92;
					break 'b5;
				}
			} else {
				v57 = a6;
				break 'b5;
			}
		} else {
			v57 = a6;
			break 'b5;
		}
	}
	return v57;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02ae18b4a347a74(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R([{ let r = 0usize; vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), R([vdupq_n_u32(0); 1]))), v30);
				v58 = i6b17791b47469065(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i831eddf5a9f55d66(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie06db13f6885db70(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v9: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v129: bool;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v262: bool;
	let mut v157: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v290: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v184: bool;
	let mut v304: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v306: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v186: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v322: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v331: u64;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v213: bool;
	let mut v341: u32;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v361: bool;
	let mut v476: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v373: R<2>;
	let mut v376: R<1>;
	let mut v384: R<2>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	'b4: {
		v9 = k;
		v36 = add64(a0, splat64(352u64 as u64));
		v37 = lda_u32(v36, v9);
		v39 = ceq_r(v37, splat(4294967295u32 as u32));
		v40 = and_r(v9, v39);
		v41 = bic_r(v9, v40);
		v42 = any(&v41);
		if v42 {
			v45 = lda_u32(add64(a0, splat64(304u64 as u64)), v41);
			(v50, v51) = (v41, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v52 = any(&v50);
					if v52 {
						'b10: {
							v76 = clt_r(v51, v45);
							v77 = v76;
							v78 = and_r(v50, v77);
							v80 = lda_u32(add64(a1, splat64(56u64 as u64)), v78);
							v82 = and_r(v76, clt_r(v51, v80));
							v83 = v82;
							v84 = and_r(v50, v83);
							v85 = any(&v84);
							if v85 {
								v89 = lda_u64(add64(a1, splat64(24u64 as u64)), v84);
								v92 = lda_u8(add64(v89, cat_w(v51, R([vdupq_n_u32(0); 1]))), v84);
								v93 = v92;
								v95 = lda_u64(add64(a0, splat64(280u64 as u64)), v84);
								v102 = bsl_r(v84, ceq_r(v93, and_r((lo::<1, 2>(shrv64(v95, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v82);
								v105 = v102;
								break 'b10;
							} else {
								v105 = v82;
								break 'b10;
							}
						}
						v106 = v105;
						v107 = and_r(v50, v106);
						v108 = any(&v107);
						if v108 {
							v111 = bsl_r(v107, add_r(v51, splat(1u32 as u32)), v51);
							v112 = bic_r(v107, v40);
							(v50, v51) = (v112, v111);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b16: {
					v54 = ceq_r(v51, v45);
					v55 = v54;
					v56 = and_r(v41, v55);
					v58 = lda_u32(add64(a1, splat64(56u64 as u64)), v56);
					v60 = and_r(v54, clt_r(v45, v58));
					v61 = v60;
					v62 = and_r(v41, v61);
					v64 = lda_u64(add64(a1, splat64(24u64 as u64)), v62);
					v67 = lda_u8_o(add64(v64, cat_w(v45, R([vdupq_n_u32(0); 1]))), v62);
					v68 = v67;
					v69 = lda_u32(v36, v62);
					v72 = and_r(v60, ceq_r(v68, v69));
					v73 = and_r(v41, v72);
					v74 = any(&v73);
					if v74 {
						v116 = lda_u32(add64(a1, splat64(44u64 as u64)), v73);
						v117 = add64(a1, splat64(48u64 as u64));
						v118 = lda_u32(v117, v73);
						(v126, v127, v128) = (v73, v116, v118);
						'l15: loop {
							'b23: {
								v129 = any(&v126);
								if v129 {
									v136 = clt_r(v127, v128);
									v137 = and_r(v126, v136);
									v138 = any(&v137);
									if v138 {
										v142 = R([{ let r = 0usize; vshlq_u32(add_r(v127, v128).0[r], vdupq_n_s32(-1)) }]);
										v143 = i159147456afd710f(cx, fp.wrapping_add(6144), v137, a0, a1, v142, v45);
										v145 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v143.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
										v146 = and_r(v137, v145);
										v147 = bic_r(v137, v145);
										v149 = bsl_r(v146, add_r(v142, splat(1u32 as u32)), v127);
										v150 = bsl_r(v147, v142, v128);
										v151 = bic_r(v137, v40);
										(v126, v127, v128) = (v151, v149, v150);
										continue 'l15;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
							v131 = bic_r(v73, v40);
							v132 = lda_u32(v117, v131);
							v133 = bsl_r(v131, v132, v128);
							(v154, v155, v156) = (v131, v127, v133);
							'l25: loop {
								'b35: {
									v157 = any(&v154);
									if v157 {
										v163 = clt_r(v155, v156);
										v164 = and_r(v154, v163);
										v165 = any(&v164);
										if v165 {
											v169 = R([{ let r = 0usize; vshlq_u32(add_r(v155, v156).0[r], vdupq_n_s32(-1)) }]);
											v170 = i159147456afd710f(cx, fp.wrapping_add(6144), v164, a0, a1, v169, v45);
											v172 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v170.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v173 = and_r(v164, v172);
											v174 = bic_r(v164, v172);
											v176 = bsl_r(v173, add_r(v169, splat(1u32 as u32)), v155);
											v177 = bsl_r(v174, v169, v156);
											v178 = bic_r(v164, v40);
											(v154, v155, v156) = (v178, v176, v177);
											continue 'l25;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								}
								v159 = bsl_r(v131, v127, v155);
								v160 = bsl_r(v131, v155, v156);
								(v181, v182, v183) = (v131, v159, v160);
								'l38: loop {
									'b46: {
										v184 = any(&v181);
										if v184 {
											v189 = clt_r(v182, v183);
											v190 = and_r(v181, v189);
											v191 = any(&v190);
											if v191 {
												v195 = R([{ let r = 0usize; vshlq_u32(add_r(v182, v183).0[r], vdupq_n_s32(-1)) }]);
												v196 = lda_u32(v36, v190);
												v197 = i68e35512911ef231(cx, fp.wrapping_add(6144), v190, a1, v195, v196);
												v199 = lda_u64(add64(a0, splat64(360u64 as u64)), v190);
												v201 = lt64s(v197, v199);
												v202 = and_r(v190, v201);
												v203 = bic_r(v190, v201);
												v205 = bsl_r(v202, add_r(v195, splat(1u32 as u32)), v182);
												v206 = bsl_r(v203, v195, v183);
												v207 = bic_r(v190, v40);
												(v181, v182, v183) = (v207, v205, v206);
												continue 'l38;
											} else {
												break 'b46;
											}
										} else {
											break 'b46;
										}
									}
									v186 = bsl_r(v131, v155, v183);
									(v210, v211, v212) = (v131, v182, v186);
									'l50: loop {
										'b62: {
											v213 = any(&v210);
											if v213 {
												v227 = clt_r(v211, v212);
												v228 = and_r(v210, v227);
												v229 = any(&v228);
												if v229 {
													v233 = R([{ let r = 0usize; vshlq_u32(add_r(v211, v212).0[r], vdupq_n_s32(-1)) }]);
													v234 = lda_u32(v36, v228);
													v235 = i68e35512911ef231(cx, fp.wrapping_add(6144), v228, a1, v233, v234);
													v237 = lda_u64(add64(a0, splat64(368u64 as u64)), v228);
													v239 = ge64s(v237, v235);
													v240 = and_r(v228, v239);
													v241 = bic_r(v228, v239);
													v243 = bsl_r(v240, add_r(v233, splat(1u32 as u32)), v211);
													v244 = bsl_r(v241, v233, v212);
													v245 = bic_r(v228, v40);
													(v210, v211, v212) = (v245, v243, v244);
													continue 'l50;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										sta_u32(add64(a0, splat64(320u64 as u64)), v131, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(336u64 as u64)), v131, v45);
										sta_u32(add64(a0, splat64(328u64 as u64)), v131, v182);
										sta_u32(add64(a0, splat64(332u64 as u64)), v131, v211);
										v223 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										v224 = orr_r(v40, v131);
										(v121, v122) = (v224, v223);
										break 'b16;
									}
								}
							}
						}
					} else {
						(v121, v122) = (v40, splat(if false { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v123 = bic_r(v41, v121);
				v124 = any(&v123);
				if v124 {
					v249 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v123), R([vdupq_n_u32(0); 1]));
					v250 = v249;
					v251 = bic_r(v123, v250);
					v252 = lda_u64(a1, v251);
					v254 = lda_u32_o(add64(v252, splat64(36u64 as u64)), v251);
					v255 = bsl_r(v251, v254, splat(0u32 as u32));
					(v258, v259, v260, v261) = (v123, 0u32, v121, v122);
					'l24: loop {
						'b32: {
							v262 = any(&v258);
							if v262 {
								v270 = clt_r(splat(v259 as u32), v255);
								v271 = and_r(v258, v270);
								v272 = any(&v271);
								if v272 {
									'b39: {
										v275 = ia753f02077f7267c(cx, fp.wrapping_add(6144), v271, a1, v259);
										v277 = lda_u32(add64(v275, splat64(4u64 as u64)), v271);
										v278 = ceq_r(v277, splat(2u32 as u32));
										v279 = v278;
										v280 = and_r(v271, v279);
										v282 = lda_u32(add64(v275, splat64(0u64 as u64)), v280);
										v284 = and_r(v278, cgt_r(v282, v45));
										v285 = v284;
										v286 = and_r(v271, v285);
										v287 = any(&v286);
										if v287 {
											v290 = add64(v275, splat64(8u64 as u64));
											v294 = lda_u16(add64(v290, cat_w(mul_r(splat(2u32 as u32), v45), R([vdupq_n_u32(0); 1]))), v286);
											v295 = v294;
											v296 = lda_u32(v36, v286);
											v298 = bsl_r(v286, ceq_r(v295, v296), v284);
											(v301, v302, v303) = (v271, 0u32, v298);
											break 'b39;
										} else {
											(v301, v302, v303) = (v271, 0u32, v284);
											break 'b39;
										}
									}
									'l39: loop {
										'b49: {
											v304 = any(&v301);
											if v304 {
												v317 = and_r(clt_r(splat(v302 as u32), v45), v303);
												v318 = and_r(v301, v317);
												v319 = any(&v318);
												if v319 {
													v322 = add64(v275, splat64(8u64 as u64));
													v326 = lda_u16(add64(v322, splat64(((2u32.wrapping_mul(v302) as u64)) as u64)), v318);
													v327 = v326;
													v329 = lda_u64(add64(a0, splat64(280u64 as u64)), v318);
													v331 = (4u32.wrapping_mul(v302) as u64);
													v336 = bsl_r(v318, ceq_r(v327, and_r((lo::<1, 2>(shr64(v329, (v331 as u32) % 64))), splat(15u32 as u32))), v303);
													v337 = bic_r(v318, v260);
													v338 = any(&v337);
													if v338 {
														v341 = v302.wrapping_add(1u32);
														(v301, v302, v303) = (v337, v341, v336);
														continue 'l39;
													} else {
														v306 = v336;
														break 'b49;
													}
												} else {
													v306 = v303;
													break 'b49;
												}
											} else {
												v306 = v303;
												break 'b49;
											}
										}
										'b59: {
											v307 = bic_r(v271, v260);
											v309 = ceq_r(v306, R([vdupq_n_u32(0); 1]));
											v310 = and_r(v307, v309);
											v311 = bic_r(v307, v310);
											v312 = bic_r(v311, v260);
											v313 = any(&v312);
											if v313 {
												'b63: {
													sta_u32(add64(a0, splat64(320u64 as u64)), v312, splat(4u32 as u32));
													v347 = cne_r(v45, splat(0u32 as u32));
													v348 = and_r(v312, v347);
													v349 = bic_r(v312, v347);
													v350 = any(&v348);
													if v350 {
														ia6790d07528d5b05(cx, fp.wrapping_add(6144), v348, a0, v275);
														break 'b63;
													} else {
														break 'b63;
													}
												}
												'b68: {
													v361 = any(&v349);
													if v361 {
														v363 = lda_u64(a1, v349);
														v364 = v275;
														v366 = sub64(v364, v363);
														v368 = lo::<1, 2>(({ let w0 = l64(v366); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
														v369 = add64(a0, splat64(340u64 as u64));
														v370 = add_r(v368, splat(40u32 as u32));
														v373 = cat_w(and_r(v370, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
														v376 = lda_u32(add64(v363, cat_w(v370, R([vdupq_n_u32(0); 1]))), v349);
														sta_u32(v369, v349, (lo::<1, 2>(add64(v373, mul64(sx64(v376), splat64((4i64 as i64) as u64))))));
														sta_u32(add64(a0, splat64(328u64 as u64)), v349, splat(0u32 as u32));
														v384 = add64(a0, splat64(332u64 as u64));
														v388 = lda_u32(add64(v363, cat_w(add_r(v370, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v349);
														sta_u32(v384, v349, v388);
														break 'b68;
													} else {
														break 'b68;
													}
												}
												v392 = add64(a0, splat64(328u64 as u64));
												v393 = lda_u32(v392, v312);
												v394 = add64(a0, splat64(332u64 as u64));
												v395 = lda_u32(v394, v312);
												v396 = lda_u32(v394, v312);
												(v398, v399, v400) = (v312, v393, v395);
												'l69: loop {
													'b74: {
														v401 = any(&v398);
														if v401 {
															v406 = clt_r(v399, v400);
															v407 = and_r(v398, v406);
															v408 = any(&v407);
															if v408 {
																v412 = R([{ let r = 0usize; vshlq_u32(add_r(v399, v400).0[r], vdupq_n_s32(-1)) }]);
																v414 = lda_u64(add64(a0, splat64(184u64 as u64)), v407);
																v416 = lda_u32(add64(a0, splat64(340u64 as u64)), v407);
																v421 = lda_u32(add64(v414, cat_w(add_r(v416, mul_r(splat(4u32 as u32), v412)), R([vdupq_n_u32(0); 1]))), v407);
																v422 = lda_u32(v36, v407);
																v423 = i68e35512911ef231(cx, fp.wrapping_add(6144), v407, a1, v421, v422);
																v425 = lda_u64(add64(a0, splat64(360u64 as u64)), v407);
																v427 = lt64s(v423, v425);
																v428 = and_r(v407, v427);
																v429 = bic_r(v407, v427);
																v431 = bsl_r(v428, add_r(v412, splat(1u32 as u32)), v399);
																v432 = bsl_r(v429, v412, v400);
																v433 = bic_r(v407, v260);
																(v398, v399, v400) = (v433, v431, v432);
																continue 'l69;
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													}
													sta_u32(v392, v312, v399);
													(v436, v437, v438) = (v312, v399, v396);
													'l75: loop {
														'b80: {
															v439 = any(&v436);
															if v439 {
																v446 = clt_r(v437, v438);
																v447 = and_r(v436, v446);
																v448 = any(&v447);
																if v448 {
																	v452 = R([{ let r = 0usize; vshlq_u32(add_r(v437, v438).0[r], vdupq_n_s32(-1)) }]);
																	v454 = lda_u64(add64(a0, splat64(184u64 as u64)), v447);
																	v456 = lda_u32(add64(a0, splat64(340u64 as u64)), v447);
																	v461 = lda_u32(add64(v454, cat_w(add_r(v456, mul_r(splat(4u32 as u32), v452)), R([vdupq_n_u32(0); 1]))), v447);
																	v462 = lda_u32(v36, v447);
																	v463 = i68e35512911ef231(cx, fp.wrapping_add(6144), v447, a1, v461, v462);
																	v465 = lda_u64(add64(a0, splat64(368u64 as u64)), v447);
																	v467 = ge64s(v465, v463);
																	v468 = and_r(v447, v467);
																	v469 = bic_r(v447, v467);
																	v471 = bsl_r(v468, add_r(v452, splat(1u32 as u32)), v437);
																	v472 = bsl_r(v469, v452, v438);
																	v473 = bic_r(v447, v260);
																	(v436, v437, v438) = (v473, v471, v472);
																	continue 'l75;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														}
														sta_u32(v394, v312, v437);
														v442 = bsl_r(v312, splat(if true { u32::MAX } else { 0 }), v261);
														v443 = orr_r(v260, v312);
														(v353, v354) = (v443, v442);
														break 'b59;
													}
												}
											} else {
												(v353, v354) = (v260, v261);
												break 'b59;
											}
										}
										v355 = bic_r(v271, v353);
										v356 = any(&v355);
										if v356 {
											v476 = v259.wrapping_add(1u32);
											(v258, v259, v260, v261) = (v355, v476, v353, v354);
											continue 'l24;
										} else {
											(v264, v265) = (v353, v354);
											break 'b32;
										}
									}
								} else {
									(v264, v265) = (v260, v261);
									break 'b32;
								}
							} else {
								(v264, v265) = (v260, v261);
								break 'b32;
							}
						}
						v266 = bic_r(v123, v264);
						v267 = bsl_r(v266, splat(if false { u32::MAX } else { 0 }), v265);
						v48 = v267;
						break 'b4;
					}
				} else {
					v48 = v122;
					break 'b4;
				}
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v48;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0a7d106ed0db412(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R([{ let r = 0usize; vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R([{ let r = 0usize; vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), splat(8u32 as u32));
	v57 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0c3ec2cb85a28d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = icf4e1a1928d3c175(cx, fp.wrapping_add(17920), v1, a0, ((v55 as u32)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, splat64(v23.wrapping_add(((v29 as u64))) as u64), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, splat64(v37.wrapping_add(((v43 as u64))) as u64), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, splat64(v57 as u64), |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	id8ea2ff8939861fd(cx, fp.wrapping_add(31232), v1, v72, splat64(v49 as u64), add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 176);
	cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((fp as u64).wrapping_add(6400), 176);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

