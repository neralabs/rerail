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
pub(super) unsafe fn i5044cd172bd24cc9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: u32;
	let mut v160: u32;
	let mut v132: R<1>;
	let mut v161: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: bool;
	let mut v163: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v230: R<2>;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v242: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v250: u64;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v254: u64;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v262: u64;
	let mut v263: u64;
	let mut v264: i64;
	let mut v268: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v283: R<2>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v301: bool;
	let mut v293: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v322: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v426: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v427: R<1>;
	let mut v428: u64;
	let mut v491: bool;
	let mut v346: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v405: R<1>;
	let mut v434: R<1>;
	let mut v448: R<1>;
	let mut v436: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: u64;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: u32;
	let mut v446: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v359: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: u32;
	let mut v463: R<1>;
	let mut v464: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: u32;
	let mut v469: R<1>;
	let mut v470: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v370: R<1>;
	let mut v374: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v477: R<1>;
	let mut v506: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v480: u32;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v401: R<1>;
	let mut v522: u32;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v529: R<2>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v563: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	v14 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a5, a3, v72);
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
			v137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156, v157, v158, v159, v160) = (v14, 0u32, splat(v47 as u32), splat(v47 as u32), 4294967295u32, v47);
			'l14: loop {
				'b19: {
					v161 = any(&v155);
					if v161 {
						v170 = splat(if ((v156 < v153)) { u32::MAX } else { 0 });
						v171 = and_r(v155, v170);
						v172 = any(&v171);
						v174 = any(&v171);
						if v174 {
							'b24: {
								v177 = add_r(splat(v156 as u32), a30);
								v178 = clt_r(v177, splat(v153 as u32));
								v179 = v178;
								v180 = and_r(v171, v179);
								v181 = any(&v180);
								if v181 {
									v187 = bsl_r(v180, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v157);
									v191 = add_r(v187, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v177), splat(0u32 as u32))));
									v194 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v180, v191), 1);
									v196 = bsl_r(v180, ceq_r(v194, splat(4294967295u32 as u32)), v178);
									(v199, v200) = (v196, v187);
									break 'b24;
								} else {
									(v199, v200) = (v178, v157);
									break 'b24;
								}
							}
							v201 = v199;
							v202 = and_r(v171, v201);
							v203 = bic_r(v171, v201);
							v205 = bsl_r(v203, splat(4294967295u32 as u32), bsl_r(v202, v177, v158));
							v206 = i62caff7bb7d0bb39(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v171, v205, a30, a31, a27);
							v208 = splat(if ((v206 < v159)) { u32::MAX } else { 0 });
							v209 = and_r(v171, v208);
							v210 = bic_r(v171, v208);
							v212 = if any(&v210) { v159 } else { (if any(&v209) { v206 } else { v160 }) };
							v213 = if any(&v171) { v212 } else { v159 };
							if v174 {
								v216 = if any(&v171) { v156.wrapping_add(a31) } else { v156 };
								(v155, v156, v157, v158, v159, v160) = (v171, v216, v200, v205, v213, v212);
								continue 'l14;
							} else {
								v163 = v213;
								break 'b19;
							}
						} else {
							v163 = v159;
							break 'b19;
						}
					} else {
						v163 = v159;
						break 'b19;
					}
				}
				'b27: {
					v165 = splat(if ((v163 != 4294967295u32)) { u32::MAX } else { 0 });
					v166 = and_r(v14, v165);
					v167 = any(&v166);
					if v167 {
						v220 = cne_r(a30, splat(0u32 as u32));
						v221 = and_r(v166, v220);
						v222 = bic_r(v166, v221);
						v223 = any(&v222);
						if v223 {
							v230 = fla((cx.fp as u64).wrapping_add(29184), 4);
							{ let i = words1(iota(0)); stj_u32(v222, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29184)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v232 = (cx.fp as u64).wrapping_add(22528);
							v233 = (cx.fp as u64).wrapping_add(28928);
							v234 = ie14c34d1554b5062(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v222, v66, v80, v83, v163, v232, v233);
							v235 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::write_bytes((v235 as u64) as *mut u8, 0, 136);
							core::ptr::write_bytes((v235 as u64) as *mut u8, 0, 32);
							(((v235 as u64)) as *mut u32).write_unaligned(0u32);
							v239 = (cx.fp as u64).wrapping_add(29728);
							core::ptr::write_bytes((v239 as u64) as *mut u8, 0, 32);
							(((v239 as u64)) as *mut u32).write_unaligned(0u32);
							v242 = (cx.fp as u64).wrapping_add(29760);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 64);
							(((v242 as u64)) as *mut u64).write_unaligned(0u64);
							v245 = (cx.fp as u64).wrapping_add(29824);
							(((v245 as u64)) as *mut u8).write_unaligned((false as u8));
							v247 = (cx.fp as u64).wrapping_add(29828);
							(((v247 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v249 = v137.wrapping_add(328u64);
							v250 = (l64(v230)[first(&v222) & 15] as u64);
							v251 = ia4f2c39bbf6d33af(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v222, v232, v235, v234, v250);
							v252 = (words1(v251)[first(&v222) & 15] as u32);
							(((v249 as u64)) as *mut u32).write_unaligned(v252);
							v254 = v137.wrapping_add(320u64);
							v255 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(29184)) as *const u32).add(16 * r))));
							v256 = (((cx.fp as u64).wrapping_add(29184).wrapping_add(first(&v222) as u64 * 4)) as *const u32).read_unaligned();
							(((v254 as u64)) as *mut u64).write_unaligned(((v256 as u64)));
							v259 = v137.wrapping_add(332u64);
							v260 = (((v233 as u64)) as *const u32).read_unaligned();
							(((v259 as u64)) as *mut u32).write_unaligned(v260);
							v262 = v137.wrapping_add(344u64);
							v263 = (cx.fp as u64).wrapping_add(22696);
							v264 = (((v263 as u64)) as *const i64).read_unaligned();
							(((v262 as u64)) as *mut i64).write_unaligned(v264);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v268 = orr_r(v221, v222);
							v226 = v268;
							break 'b27;
						} else {
							v226 = v221;
							break 'b27;
						}
					} else {
						v226 = v49;
						break 'b27;
					}
				}
				v227 = bic_r(v14, v226);
				v228 = any(&v227);
				if v228 {
					(v273, v274) = (v227, splat(0u32 as u32));
					'l32: loop {
						'b37: {
							v275 = any(&v273);
							if v275 {
								v278 = clt_r(v274, splat(8u32 as u32));
								v279 = and_r(v273, v278);
								v280 = any(&v279);
								if v280 {
									v283 = fla((cx.fp as u64).wrapping_add(22528), 32);
									sta_u32(add64(v283, mul64(cat_w(v274, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v279, splat(0u32 as u32));
									v288 = bic_r(v279, v226);
									v289 = any(&v288);
									if v289 {
										v293 = bsl_r(v288, add_r(v274, splat(1u32 as u32)), v274);
										(v273, v274) = (v288, v293);
										continue 'l32;
									} else {
										(v296, v297, v298, v299, v300) = (v227, splat(0u32 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
										break 'b37;
									}
								} else {
									(v296, v297, v298, v299, v300) = (v227, splat(0u32 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
									break 'b37;
								}
							} else {
								(v296, v297, v298, v299, v300) = (v227, splat(0u32 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b44: {
								v301 = any(&v296);
								if v301 {
									v307 = clt_r(v297, splat(v153 as u32));
									v308 = and_r(v296, v307);
									v309 = any(&v308);
									v311 = any(&v308);
									if v311 {
										v314 = add_r(v297, a30);
										(v317, v318, v319, v320, v321) = (v308, splat(0u32 as u32), v298, v299, v300);
										'l45: loop {
											'b55: {
												v322 = any(&v317);
												if v322 {
													v331 = clt_r(v318, splat(8u32 as u32));
													v332 = and_r(v317, v331);
													v333 = any(&v332);
													if v333 {
														'b67: {
															v337 = clt_r(v314, splat(v153 as u32));
															v338 = and_r(v332, v337);
															v339 = bic_r(v332, v337);
															v340 = any(&v338);
															if v340 {
																v346 = bsl_r(v338, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v319);
																v350 = add_r(v346, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v314), v318)));
																v353 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v338, v350), 1);
																v354 = bsl_r(v338, v353, v320);
																(v357, v358) = (v354, v346);
																break 'b67;
															} else {
																(v357, v358) = (v320, v319);
																break 'b67;
															}
														}
														'b76: {
															v359 = bsl_r(v339, splat(0u32 as u32), v357);
															v360 = fla((cx.fp as u64).wrapping_add(24576), 8);
															v361 = fla((cx.fp as u64).wrapping_add(24832), 8);
															iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v332, v359, a30, a31, a27);
															v363 = fla((cx.fp as u64).wrapping_add(37888), 8);
															cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(37888), &v332, 8);
															cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(24832), &v332, 8);
															if v340 {
																v370 = bsl_r(v338, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v321);
																v374 = add_r(v370, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v314), v318)));
																v376 = add64(splat64(v137 as u64), cat_w(v374, R([vdupq_n_u32(0); 1])));
																v377 = fla((cx.fp as u64).wrapping_add(22528), 32);
																v381 = lda_u32(add64(v377, mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v338);
																v382 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 8);
																{ let i = words1(v374); stj_u32(v338, add_r(v381, v382), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v387 = v370;
																break 'b76;
															} else {
																v387 = v321;
																break 'b76;
															}
														}
														v388 = fla((cx.fp as u64).wrapping_add(22528), 32);
														v391 = add64(v388, mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v392 = fla((cx.fp as u64).wrapping_add(24580), 8);
														v393 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 8);
														v394 = lda_u32(v391, v332);
														sta_u32(v391, v332, add_r(v394, v393));
														v397 = bic_r(v332, v226);
														v398 = any(&v397);
														if v398 {
															v401 = bsl_r(v397, add_r(v318, splat(1u32 as u32)), v318);
															(v317, v318, v319, v320, v321) = (v397, v401, v358, v359, v387);
															continue 'l45;
														} else {
															(v324, v325, v326) = (v358, v359, v387);
															break 'b55;
														}
													} else {
														(v324, v325, v326) = (v319, v320, v321);
														break 'b55;
													}
												} else {
													(v324, v325, v326) = (v319, v320, v321);
													break 'b55;
												}
											}
											v327 = bic_r(v308, v226);
											v328 = any(&v327);
											if v328 {
												v405 = bsl_r(v327, add_r(v297, splat(a31 as u32)), v297);
												(v296, v297, v298, v299, v300) = (v327, v405, v324, v325, v326);
												continue 'l37;
											} else {
												break 'b44;
											}
										}
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
							'b52: {
								v303 = and_r(v227, v94);
								v304 = any(&v303);
								if v304 {
									'b57: {
										if v304 {
											(v412, v413, v414, v415, v416, v417) = (v303, splat(0u32 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(0u32 as u32));
											'l56: loop {
												'b68: {
													v418 = fla((cx.fp as u64).wrapping_add(22528), 32);
													v420 = mul64(cat_w(v413, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
													v421 = add64(v418, v420);
													v422 = lda_u32(v421, v412);
													v423 = (words1(v422)[first(&v412) & 15] as u32);
													if ((v423 == 0u32)) {
														v434 = bsl_r(v412, splat(0u32 as u32), v414);
														v448 = v434;
														break 'b68;
													} else {
														v436 = add_r(splat(4u32 as u32), v413);
														v440 = ld_u32(base_on(&v412, 0u64.wrapping_add((v80 as u64))), ix_on(v412, v436), 4);
														v441 = (words1(v440)[first(&v412) & 15] as u32);
														v442 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v412, v66, v441);
														v443 = lda_u32(v421, v412);
														v444 = (words1(v443)[first(&v412) & 15] as u32);
														v445 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v412, v442, v444);
														v446 = bsl_r(v412, splat(v445 as u32), v414);
														v448 = v446;
														break 'b68;
													}
												}
												{ let i = words1(v413); stj_u32(v412, v448, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v452 = add_r(splat(352u32 as u32), mul_r(splat(4u32 as u32), v413));
												v454 = add64(splat64(v137 as u64), cat_w(v452, R([vdupq_n_u32(0); 1])));
												v456 = ceq_r(v448, splat(4294967295u32 as u32));
												v457 = and_r(v412, v456);
												v458 = bic_r(v412, v456);
												v459 = bsl_r(v457, splat(4294967295u32 as u32), v415);
												v460 = lda_u32(v421, v458);
												v461 = (words1(v460)[first(&v458) & 15] as u32);
												v463 = bsl_r(v458, add_r(v448, splat(v461 as u32)), v459);
												v464 = (words1(v463)[first(&v412) & 15] as u32);
												{ let i = words1(v452); stj_u32(v412, splat(v464 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v466 = bsl_r(v457, splat(0u32 as u32), v416);
												v467 = lda_u32(v421, v458);
												v468 = (words1(v467)[first(&v458) & 15] as u32);
												v469 = bsl_r(v458, splat(v468 as u32), v466);
												v470 = (words1(v469)[first(&v412) & 15] as u32);
												v472 = bsl_r(v412, add_r(v417, splat(v470 as u32)), v417);
												v473 = bic_r(v412, v226);
												v474 = any(&v473);
												if v474 {
													v477 = bsl_r(v473, add_r(v413, splat(1u32 as u32)), v413);
													if v474 {
														v480 = (words1(v477)[first(&v473) & 15] as u32);
														if ((v480 < 8u32)) {
															(v412, v413, v414, v415, v416, v417) = (v473, v477, v448, v463, v469, v472);
															continue 'l56;
														} else {
															v426 = v472;
															break 'b57;
														}
													} else {
														v426 = v472;
														break 'b57;
													}
												} else {
													v426 = v472;
													break 'b57;
												}
											}
										} else {
											v426 = splat(0u32 as u32);
											break 'b57;
										}
									}
									v427 = bic_r(v303, v226);
									v428 = v137.wrapping_add(336u64);
									if any(&v427) { (((v428 as u64)) as *mut u64).write_unaligned((l64(cat_w(v426, R([vdupq_n_u32(0); 1])))[last(&v427)] as u64)); }
									break 'b52;
								} else {
									break 'b52;
								}
							}
							(v486, v487, v488, v489, v490) = (v227, a30, splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
							'l58: loop {
								v491 = any(&v486);
								if v491 {
									v494 = clt_r(v487, splat(v153 as u32));
									v495 = and_r(v486, v494);
									v496 = any(&v495);
									if v496 {
										(v501, v502, v503, v504, v505) = (v495, splat(0u32 as u32), v488, v489, v490);
										'l75: loop {
											'b87: {
												v506 = any(&v501);
												if v506 {
													v515 = clt_r(v502, splat(8u32 as u32));
													v516 = and_r(v501, v515);
													v517 = any(&v516);
													if v517 {
														'b92: {
															v522 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
															v523 = bsl_r(v516, splat(v522 as u32), v503);
															v526 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v487), v502));
															v527 = add_r(v523, v526);
															v529 = add64(splat64(v137 as u64), cat_w(v527, R([vdupq_n_u32(0); 1])));
															v532 = add64(splat64(a28 as u64), mul64(cat_w(v502, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v533 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v516, v502), 4);
															v535 = ceq_r(v533, splat(4294967295u32 as u32));
															v536 = and_r(v516, v535);
															v537 = bic_r(v516, v535);
															v538 = bsl_r(v536, splat(4294967295u32 as u32), v504);
															v539 = any(&v537);
															if v539 {
																v542 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v537, v502), 4);
																v543 = bsl_r(v537, splat(v522 as u32), v505);
																v544 = add_r(v543, v526);
																v547 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v537, v544), 1);
																v549 = bsl_r(v537, add_r(v542, v547), v538);
																(v552, v553) = (v549, v543);
																break 'b92;
															} else {
																(v552, v553) = (v538, v505);
																break 'b92;
															}
														}
														{ let i = words1(v527); stj_u32(v516, v552, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v555 = bic_r(v516, v226);
														v556 = any(&v555);
														if v556 {
															v559 = bsl_r(v555, add_r(v502, splat(1u32 as u32)), v502);
															(v501, v502, v503, v504, v505) = (v555, v559, v523, v552, v553);
															continue 'l75;
														} else {
															(v508, v509, v510) = (v523, v552, v553);
															break 'b87;
														}
													} else {
														(v508, v509, v510) = (v503, v504, v505);
														break 'b87;
													}
												} else {
													(v508, v509, v510) = (v503, v504, v505);
													break 'b87;
												}
											}
											v511 = bic_r(v495, v226);
											v512 = any(&v511);
											if v512 {
												v563 = bsl_r(v511, add_r(v487, splat(a31 as u32)), v487);
												(v486, v487, v488, v489, v490) = (v511, v563, v508, v509, v510);
												continue 'l58;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5059f0a356991c0c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a5)[first(&v1) & 15] as u64);
		v20 = eq64(a5, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				if a3 {
					v31 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v35 = v31;
					break 'b6;
				} else {
					v33 = lda_u32(a1, v1);
					v35 = v33;
					break 'b6;
				}
			}
			'b9: {
				if a3 {
					v37 = lda_u32(a1, v1);
					v42 = v37;
					break 'b9;
				} else {
					v40 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
					v42 = v40;
					break 'b9;
				}
			}
			'b12: {
				v43 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v35, a4);
				v44 = ceq_r(v43, R([vdupq_n_u32(0); 1]));
				v45 = v44;
				v46 = bic_r(v1, v45);
				v47 = any(&v46);
				if v47 {
					v49 = i18a603bf0eb5d494(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v46, a0, v42, a4);
					v50 = bsl_r(v46, v49, v44);
					v53 = v50;
					break 'b12;
				} else {
					v53 = v44;
					break 'b12;
				}
			}
			v54 = v53;
			v55 = and_r(v1, v54);
			v56 = bic_r(v1, v55);
			v57 = any(&v56);
			if v57 {
				'b17: {
					v59 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, a0, v35, a4);
					v60 = fla((cx.fp as u64).wrapping_add(14592), 80);
					v61 = (l64(a0)[first(&v56) & 15] as u64);
					v63 = eq64(a0, splat64(v61 as u64));
					v64 = bic_r(v56, v63);
					v65 = any(&v64);
					if v65 {
						i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, a0, v59);
						v69 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v56, 80);
						break 'b17;
					} else {
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, v61, v59);
						v73 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v56, 80);
						break 'b17;
					}
				}
				'b22: {
					v76 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v56, v60, a4, splat(a2 as u32));
					sta_u64(a5, v56, v76);
					v78 = lda_u64(a5, v56);
					v79 = (words1(v42)[first(&v56) & 15] as u32);
					v80 = ice281be856f0a059(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v56, a0, v79, a2, v78);
					v81 = ceq_r(v80, R([vdupq_n_u32(0); 1]));
					v82 = v81;
					v83 = and_r(v56, v82);
					v84 = any(&v83);
					if v84 {
						'b23: {
							v86 = lda_u64(a5, v83);
							v87 = fla((cx.fp as u64).wrapping_add(14592), 352);
							v88 = fla((cx.fp as u64).wrapping_add(25856), 352);
							v89 = (l64(a0)[first(&v83) & 15] as u64);
							v91 = eq64(a0, splat64(v89 as u64));
							v92 = bic_r(v83, v91);
							v93 = any(&v92);
							if v93 {
								ia5d5610e901ff77f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v83, a0, v35, a2, v86);
								v100 = fla((cx.fp as u64).wrapping_add(67072), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67072), &v83, 352);
								break 'b23;
							} else {
								i84f43b044f1c257b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v83, v89, v35, a2, v86);
								v104 = fla((cx.fp as u64).wrapping_add(67072), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67072), &v83, 352);
								break 'b23;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v83, 352);
						v108 = id2836391664ed4b4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v83, v87);
						v110 = bsl_r(v83, ceq_r(v108, a4), v81);
						v96 = v110;
						break 'b22;
					} else {
						v96 = v81;
						break 'b22;
					}
				}
				v97 = bsl_r(v56, v96, splat(if false { u32::MAX } else { 0 }));
				v28 = v97;
				break 'b5;
			} else {
				v28 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = idf77d6765d025c00(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3, a4, v18);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i509a5f62af9a6ae0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v16: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v141: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v16 = 0i64;
		v17 = (l64(a0)[first(&v1) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = (l64(a1)[first(&v1) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(240u64 as u64)), v1);
			v30 = add64(a1, splat64(20u64 as u64));
			v31 = lda_u32(v30, v1);
			v34 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v31, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
			(v40, v41, v42) = (v1, v34, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v40);
					if v43 {
						v70 = cgt_r(sub_r(v41, v42), splat(1u32 as u32));
						v71 = and_r(v40, v70);
						v72 = any(&v71);
						if v72 {
							v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v42, v41).0[r], vdupq_n_s32(-1))));
							v78 = lda_u32(add64(a1, splat64(24u64 as u64)), v71);
							v80 = lda_u32(add64(a1, splat64(28u64 as u64)), v71);
							v86 = lda_u32(add64(v29, cat_w(add_r(add_r(v78, mul_r(v76, v80)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
							v88 = cle_r(v86, a2);
							v89 = and_r(v71, v88);
							v90 = bic_r(v71, v88);
							v91 = bsl_r(v89, v76, v42);
							v92 = bsl_r(v90, v76, v41);
							(v40, v41, v42) = (v71, v92, v91);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v45 = mul_r(v42, splat(128u32 as u32));
					v46 = lda_u32(v30, v1);
					v47 = add_r(v45, splat(128u32 as u32));
					v49 = clt_r(v46, v47);
					v50 = bic_r(v1, v49);
					v51 = bsl_r(v50, v47, v46);
					v53 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
					v55 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
					v61 = lda_u32(add64(v29, cat_w(add_r(add_r(v53, mul_r(v42, v55)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
					v63 = cgt_r(v45, splat(0u32 as u32));
					v64 = and_r(v1, v63);
					v65 = bic_r(v1, v63);
					v66 = any(&v64);
					if v66 {
						v96 = i64aaaba6a74b9047(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v64, a0, a1, sub_r(v45, splat(1u32 as u32)));
						v99 = v96;
						break 'b12;
					} else {
						v99 = splat64(v16 as u64);
						break 'b12;
					}
				}
				v100 = bsl_w(v65, splat64((0i64 as i64) as u64), v99);
				(v102, v103, v104, v105, v106, v107) = (v1, v45, v100, v61, splat(v8 as u32), v5);
				'l13: loop {
					'b18: {
						v108 = any(&v102);
						if v108 {
							v116 = clt_r(v103, v51);
							v117 = and_r(v102, v116);
							v118 = any(&v117);
							if v118 {
								v121 = i64aaaba6a74b9047(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, a0, a1, v103);
								v122 = ceq_r(v103, splat(0u32 as u32));
								v125 = orr_r(v122, ne64(v121, v104));
								v126 = and_r(v117, v125);
								v128 = ceq_r(v105, a2);
								v129 = and_r(v126, v128);
								v130 = bsl_r(v129, v103, v106);
								v131 = orr_r(v107, v129);
								v132 = bic_r(v126, v131);
								v134 = bsl_r(v132, add_r(v105, splat(1u32 as u32)), v105);
								v135 = bic_r(v117, v131);
								v136 = bsl_w(v135, v121, v104);
								v137 = any(&v135);
								if v137 {
									v141 = bsl_r(v135, add_r(v103, splat(1u32 as u32)), v103);
									(v102, v103, v104, v105, v106, v107) = (v135, v141, v136, v134, v130, v131);
									continue 'l13;
								} else {
									(v110, v111) = (v131, v130);
									break 'b18;
								}
							} else {
								(v110, v111) = (v107, v106);
								break 'b18;
							}
						} else {
							(v110, v111) = (v107, v106);
							break 'b18;
						}
					}
					v112 = bic_r(v1, v110);
					v113 = bsl_r(v112, v51, v111);
					v38 = v113;
					break 'b4;
				}
			}
		} else {
			v36 = i58eff861fbe31aaa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, v21, a2);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i509eda1007307fa2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i1cb95fff31ecc09e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50a48bbd5bf5cd18(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v36: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 1]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 1]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i9b9bfa6fb8be0de0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50f6a9e2ef90d938(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i90d50f1e99db9fa7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5118b47317156422(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let b = bits(&v0); let x = (a2 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(((a1 as u64))) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
	return v6;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51355a7becee6073(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 16]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51467cab82ad1503(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `k0_atom`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51806fc2c1e548ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = i2bd62979367c3f2d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i91acbf90fbc5333c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = id8fa6b3a7e38ec16(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i6d18665b4c46395c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51bb240535e77173(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i91d9f29e655dc068(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51c0aa9d24595903(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v54: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25088);
		v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v29);
		v31 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v14 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (cx.fp as u64).wrapping_add(28416);
		i418f871f84ca4c3b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v30, v8, v35);
		v38 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 104);
		core::ptr::copy((v36 as u64) as *const u8, (v27 as u64) as *mut u8, 104);
		core::ptr::copy((v14 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v42 = (((v31 as u64)) as *const u64).read_unaligned();
		v44 = (((v42.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v44 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v48 = (cx.fp as u64).wrapping_add(25188);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(25176);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = v49.wrapping_mul(v51);
			v54 = v52;
			break 'b3;
		}
	}
	return v54;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51d8653eda2a1eff(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f85a2f8ee43301(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i522af1cc5d1e9e2c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524a0c83849e6844(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v141: u32;
	let mut v149: u32;
	let mut v144: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v162: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v177: u32;
	let mut v203: u32;
	let mut v198: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v216: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u64;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v249: u32;
	let mut v231: u32;
	let mut v257: u32;
	let mut v252: u32;
	let mut v259: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v285: u32;
	let mut v311: u32;
	let mut v306: u32;
	let mut v313: u32;
	let mut v314: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v324: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v357: u32;
	let mut v339: u32;
	let mut v365: u32;
	let mut v360: u32;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v388: u64;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: u32;
	let mut v411: u32;
	let mut v393: u32;
	let mut v419: u32;
	let mut v414: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v432: u32;
	let mut v435: u64;
	let mut v436: u32;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v455: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v459: u32;
	let mut v461: u32;
	let mut v465: u32;
	let mut v447: u32;
	let mut v473: u32;
	let mut v468: u32;
	let mut v475: u32;
	let mut v476: u64;
	let mut v477: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v486: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v492: u64;
	let mut v493: u32;
	let mut v494: u64;
	let mut v496: u64;
	let mut v509: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v513: u32;
	let mut v515: u32;
	let mut v519: u32;
	let mut v501: u32;
	let mut v522: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v535: u32;
	let mut v538: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v541: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v545: u64;
	let mut v550: u32;
	v11 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v11, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v11, v110);
		v112 = bic_r(v11, v111);
		v113 = any(&v112);
		if v113 {
			'b15: {
				v124 = v82.wrapping_add(16u64);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v125.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v131 = v79.wrapping_add(0u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v132);
						v135 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v141 = v135.wrapping_add(128u32.wrapping_mul(v137.wrapping_mul(8u32).wrapping_add(0u32)));
						if v113 {
							v149 = 0u32;
							'l16: loop {
								v151 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v151);
								v153 = 4u32.wrapping_mul(v149);
								v156 = v152.wrapping_add(((344u32.wrapping_add(v153) as u64)));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v157);
								v162 = (((v158.wrapping_add(((v141.wrapping_add(v153) as u64))) as u64)) as *const u32).read_unaligned();
								(((v156 as u64)) as *mut u32).write_unaligned(v162);
								if v113 {
									v177 = v149.wrapping_add(1u32);
									if v113 {
										if ((v177 < 32u32)) {
											v149 = v177;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v165 = v79.wrapping_add(8u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v166);
					v168 = (((v65 as u64)) as *const u64).read_unaligned();
					v169 = (((v165 as u64)) as *const u32).read_unaligned();
					v170 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v168, v169);
					v172 = (((v170.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v167, v172);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v144 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v144.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v185 = v79.wrapping_add(0u64);
						v186 = (((v185 as u64)) as *const u32).read_unaligned();
						v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v186);
						v189 = (((v187.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v191 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v195 = v189.wrapping_add(128u32.wrapping_mul(v191.wrapping_mul(8u32).wrapping_add(1u32)));
						if v113 {
							v203 = 0u32;
							'l27: loop {
								v205 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v205);
								v207 = 4u32.wrapping_mul(v203);
								v210 = v206.wrapping_add(((344u32.wrapping_add(v207) as u64)));
								v211 = (((v185 as u64)) as *const u32).read_unaligned();
								v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v211);
								v216 = (((v212.wrapping_add(((v195.wrapping_add(v207) as u64))) as u64)) as *const u32).read_unaligned();
								(((v210 as u64)) as *mut u32).write_unaligned(v216);
								if v113 {
									v231 = v203.wrapping_add(1u32);
									if v113 {
										if ((v231 < 32u32)) {
											v203 = v231;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v219 = v79.wrapping_add(12u64);
					v220 = (((v219 as u64)) as *const u32).read_unaligned();
					v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v220);
					v222 = (((v65 as u64)) as *const u64).read_unaligned();
					v223 = (((v219 as u64)) as *const u32).read_unaligned();
					v224 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v222, v223);
					v226 = (((v224.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v221, v226);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v198 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v239 = v79.wrapping_add(0u64);
						v240 = (((v239 as u64)) as *const u32).read_unaligned();
						v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v240);
						v243 = (((v241.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v245 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v249 = v243.wrapping_add(128u32.wrapping_mul(v245.wrapping_mul(8u32).wrapping_add(2u32)));
						if v113 {
							v257 = 0u32;
							'l40: loop {
								v259 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v260 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v259);
								v261 = 4u32.wrapping_mul(v257);
								v264 = v260.wrapping_add(((344u32.wrapping_add(v261) as u64)));
								v265 = (((v239 as u64)) as *const u32).read_unaligned();
								v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v265);
								v270 = (((v266.wrapping_add(((v249.wrapping_add(v261) as u64))) as u64)) as *const u32).read_unaligned();
								(((v264 as u64)) as *mut u32).write_unaligned(v270);
								if v113 {
									v285 = v257.wrapping_add(1u32);
									if v113 {
										if ((v285 < 32u32)) {
											v257 = v285;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v273 = v79.wrapping_add(16u64);
					v274 = (((v273 as u64)) as *const u32).read_unaligned();
					v275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v274);
					v276 = (((v65 as u64)) as *const u64).read_unaligned();
					v277 = (((v273 as u64)) as *const u32).read_unaligned();
					v278 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v276, v277);
					v280 = (((v278.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v275, v280);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v252 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v252.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v293 = v79.wrapping_add(0u64);
						v294 = (((v293 as u64)) as *const u32).read_unaligned();
						v295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v294);
						v297 = (((v295.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v299 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v303 = v297.wrapping_add(128u32.wrapping_mul(v299.wrapping_mul(8u32).wrapping_add(3u32)));
						if v113 {
							v311 = 0u32;
							'l53: loop {
								v313 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v314 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v313);
								v315 = 4u32.wrapping_mul(v311);
								v318 = v314.wrapping_add(((344u32.wrapping_add(v315) as u64)));
								v319 = (((v293 as u64)) as *const u32).read_unaligned();
								v320 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v319);
								v324 = (((v320.wrapping_add(((v303.wrapping_add(v315) as u64))) as u64)) as *const u32).read_unaligned();
								(((v318 as u64)) as *mut u32).write_unaligned(v324);
								if v113 {
									v339 = v311.wrapping_add(1u32);
									if v113 {
										if ((v339 < 32u32)) {
											v311 = v339;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v327 = v79.wrapping_add(20u64);
					v328 = (((v327 as u64)) as *const u32).read_unaligned();
					v329 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v328);
					v330 = (((v65 as u64)) as *const u64).read_unaligned();
					v331 = (((v327 as u64)) as *const u32).read_unaligned();
					v332 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v330, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v329, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v306 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v306.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v79.wrapping_add(0u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v113 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v368 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v113 {
									v393 = v365.wrapping_add(1u32);
									if v113 {
										if ((v393 < 32u32)) {
											v365 = v393;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v381 = v79.wrapping_add(24u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v382);
					v384 = (((v65 as u64)) as *const u64).read_unaligned();
					v385 = (((v381 as u64)) as *const u32).read_unaligned();
					v386 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v384, v385);
					v388 = (((v386.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v383, v388);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v401 = v79.wrapping_add(0u64);
						v402 = (((v401 as u64)) as *const u32).read_unaligned();
						v403 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v402);
						v405 = (((v403.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v407 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v411 = v405.wrapping_add(128u32.wrapping_mul(v407.wrapping_mul(8u32).wrapping_add(5u32)));
						if v113 {
							v419 = 0u32;
							'l79: loop {
								v421 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v422 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v421);
								v423 = 4u32.wrapping_mul(v419);
								v426 = v422.wrapping_add(((344u32.wrapping_add(v423) as u64)));
								v427 = (((v401 as u64)) as *const u32).read_unaligned();
								v428 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v427);
								v432 = (((v428.wrapping_add(((v411.wrapping_add(v423) as u64))) as u64)) as *const u32).read_unaligned();
								(((v426 as u64)) as *mut u32).write_unaligned(v432);
								if v113 {
									v447 = v419.wrapping_add(1u32);
									if v113 {
										if ((v447 < 32u32)) {
											v419 = v447;
											continue 'l79;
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
						} else {
							break 'b80;
						}
					}
					v435 = v79.wrapping_add(28u64);
					v436 = (((v435 as u64)) as *const u32).read_unaligned();
					v437 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v436);
					v438 = (((v65 as u64)) as *const u64).read_unaligned();
					v439 = (((v435 as u64)) as *const u32).read_unaligned();
					v440 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v438, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v437, v442);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v414 = (((v124 as u64)) as *const u32).read_unaligned();
				if ((((v414.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v455 = v79.wrapping_add(0u64);
						v456 = (((v455 as u64)) as *const u32).read_unaligned();
						v457 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v456);
						v459 = (((v457.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v461 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v465 = v459.wrapping_add(128u32.wrapping_mul(v461.wrapping_mul(8u32).wrapping_add(6u32)));
						if v113 {
							v473 = 0u32;
							'l92: loop {
								v475 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v476 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v475);
								v477 = 4u32.wrapping_mul(v473);
								v480 = v476.wrapping_add(((344u32.wrapping_add(v477) as u64)));
								v481 = (((v455 as u64)) as *const u32).read_unaligned();
								v482 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v481);
								v486 = (((v482.wrapping_add(((v465.wrapping_add(v477) as u64))) as u64)) as *const u32).read_unaligned();
								(((v480 as u64)) as *mut u32).write_unaligned(v486);
								if v113 {
									v501 = v473.wrapping_add(1u32);
									if v113 {
										if ((v501 < 32u32)) {
											v473 = v501;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v489 = v79.wrapping_add(32u64);
					v490 = (((v489 as u64)) as *const u32).read_unaligned();
					v491 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v490);
					v492 = (((v65 as u64)) as *const u64).read_unaligned();
					v493 = (((v489 as u64)) as *const u32).read_unaligned();
					v494 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v492, v493);
					v496 = (((v494.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v491, v496);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v468 = (((v124 as u64)) as *const u32).read_unaligned();
			if ((((v468.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v509 = v79.wrapping_add(0u64);
					v510 = (((v509 as u64)) as *const u32).read_unaligned();
					v511 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v510);
					v513 = (((v511.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v515 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v519 = v513.wrapping_add(128u32.wrapping_mul(v515.wrapping_mul(8u32).wrapping_add(7u32)));
					if v113 {
						v522 = 0u32;
						'l104: loop {
							v524 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v525 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v524);
							v526 = 4u32.wrapping_mul(v522);
							v529 = v525.wrapping_add(((344u32.wrapping_add(v526) as u64)));
							v530 = (((v509 as u64)) as *const u32).read_unaligned();
							v531 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v530);
							v535 = (((v531.wrapping_add(((v519.wrapping_add(v526) as u64))) as u64)) as *const u32).read_unaligned();
							(((v529 as u64)) as *mut u32).write_unaligned(v535);
							if v113 {
								v550 = v522.wrapping_add(1u32);
								if v113 {
									if ((v550 < 32u32)) {
										v522 = v550;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v538 = v79.wrapping_add(36u64);
				v539 = (((v538 as u64)) as *const u32).read_unaligned();
				v540 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v65, v539);
				v541 = (((v65 as u64)) as *const u64).read_unaligned();
				v542 = (((v538 as u64)) as *const u32).read_unaligned();
				v543 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v541, v542);
				v545 = (((v543.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i34f8d0fc56527a3f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v540, v545);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52526747f4a150b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i4f5d854b89f13482(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i03f6c021f1b383ab(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i03c428b34d3f2aff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5258e88401486be5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = i59228f523a92bc0e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
		v24 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = ic846caa0c7b634e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i528b3739a70a8dcd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = i3ad0f59ae9f02f47(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i3ad0f59ae9f02f47(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v23 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52e7553c6e82137c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			v27 = lda_u32(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
			v28 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v27);
			v30 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i2f511c9a0992f9b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `wave_head_size`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52ecae238985bd4d(cx: Cx) {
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
	icedcde455d13262e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530ae8f134d9c236(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = ((a2 as i64)).wrapping_sub(v13);
			v26 = bsl_r(v18, splat(((v22.checked_div(((a4 as i64))).unwrap_or(0) as i32)) as u32), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b95515068319fd(cx: Cx) {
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
	i199fd9e8afb10337(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

