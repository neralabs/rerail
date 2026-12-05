//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_scan_inner`, called.
pub(super) unsafe fn id838d89472c8bf49(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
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
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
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
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v160: u32;
	let mut v132: R<2>;
	let mut v161: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v174: bool;
	let mut v163: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v226: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v230: R<4>;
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
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v262: u64;
	let mut v263: u64;
	let mut v264: i64;
	let mut v268: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v283: R<4>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v301: bool;
	let mut v293: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v322: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v426: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v418: R<4>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: R<2>;
	let mut v423: u32;
	let mut v427: R<2>;
	let mut v428: u64;
	let mut v491: bool;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v405: R<2>;
	let mut v434: R<2>;
	let mut v448: R<2>;
	let mut v436: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: u64;
	let mut v443: R<2>;
	let mut v444: u32;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v363: R<4>;
	let mut v452: R<2>;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v463: R<2>;
	let mut v464: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: u32;
	let mut v469: R<2>;
	let mut v470: u32;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v370: R<2>;
	let mut v374: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v387: R<2>;
	let mut v477: R<2>;
	let mut v506: bool;
	let mut v388: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v480: u32;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v401: R<2>;
	let mut v522: u32;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<4>;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v563: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	v14 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, a5, a3, v72);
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
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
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
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v14, v66, v144);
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
							v206 = ifeadf9330d32d62f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v171, v205, a30, a31, a27);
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
							{ let i = words2(iota(0)); stj_u32(v222, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29184)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v232 = (cx.fp as u64).wrapping_add(22528);
							v233 = (cx.fp as u64).wrapping_add(28928);
							v234 = i4c887abb54279d7a(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v222, v66, v80, v83, v163, v232, v233);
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
							v250 = (l64(v230)[first(&v222) & 7] as u64);
							v251 = i871dee8bdf17a303(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v222, v232, v235, v234, v250);
							v252 = (words2(v251)[first(&v222) & 7] as u32);
							(((v249 as u64)) as *mut u32).write_unaligned(v252);
							v254 = v137.wrapping_add(320u64);
							v255 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(29184)) as *const u32).add(4 * r))));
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
									sta_u32(add64(v283, mul64(cat_w(v274, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v279, splat(0u32 as u32));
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
															i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v332, v359, a30, a31, a27);
															v363 = fla((cx.fp as u64).wrapping_add(37888), 8);
															cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(37888), &v332, 8);
															cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(24832), &v332, 8);
															if v340 {
																v370 = bsl_r(v338, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v321);
																v374 = add_r(v370, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v314), v318)));
																v376 = add64(splat64(v137 as u64), cat_w(v374, R([vdupq_n_u32(0); 2])));
																v377 = fla((cx.fp as u64).wrapping_add(22528), 32);
																v381 = lda_u32(add64(v377, mul64(cat_w(v318, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v338);
																v382 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 8);
																{ let i = words2(v374); stj_u32(v338, add_r(v381, v382), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v387 = v370;
																break 'b76;
															} else {
																v387 = v321;
																break 'b76;
															}
														}
														v388 = fla((cx.fp as u64).wrapping_add(22528), 32);
														v391 = add64(v388, mul64(cat_w(v318, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
													v420 = mul64(cat_w(v413, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
													v421 = add64(v418, v420);
													v422 = lda_u32(v421, v412);
													v423 = (words2(v422)[first(&v412) & 7] as u32);
													if ((v423 == 0u32)) {
														v434 = bsl_r(v412, splat(0u32 as u32), v414);
														v448 = v434;
														break 'b68;
													} else {
														v436 = add_r(splat(4u32 as u32), v413);
														v440 = ld_u32(base_on(&v412, 0u64.wrapping_add((v80 as u64))), ix_on(v412, v436), 4);
														v441 = (words2(v440)[first(&v412) & 7] as u32);
														v442 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v412, v66, v441);
														v443 = lda_u32(v421, v412);
														v444 = (words2(v443)[first(&v412) & 7] as u32);
														v445 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v412, v442, v444);
														v446 = bsl_r(v412, splat(v445 as u32), v414);
														v448 = v446;
														break 'b68;
													}
												}
												{ let i = words2(v413); stj_u32(v412, v448, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v452 = add_r(splat(352u32 as u32), mul_r(splat(4u32 as u32), v413));
												v454 = add64(splat64(v137 as u64), cat_w(v452, R([vdupq_n_u32(0); 2])));
												v456 = ceq_r(v448, splat(4294967295u32 as u32));
												v457 = and_r(v412, v456);
												v458 = bic_r(v412, v456);
												v459 = bsl_r(v457, splat(4294967295u32 as u32), v415);
												v460 = lda_u32(v421, v458);
												v461 = (words2(v460)[first(&v458) & 7] as u32);
												v463 = bsl_r(v458, add_r(v448, splat(v461 as u32)), v459);
												v464 = (words2(v463)[first(&v412) & 7] as u32);
												{ let i = words2(v452); stj_u32(v412, splat(v464 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v466 = bsl_r(v457, splat(0u32 as u32), v416);
												v467 = lda_u32(v421, v458);
												v468 = (words2(v467)[first(&v458) & 7] as u32);
												v469 = bsl_r(v458, splat(v468 as u32), v466);
												v470 = (words2(v469)[first(&v412) & 7] as u32);
												v472 = bsl_r(v412, add_r(v417, splat(v470 as u32)), v417);
												v473 = bic_r(v412, v226);
												v474 = any(&v473);
												if v474 {
													v477 = bsl_r(v473, add_r(v413, splat(1u32 as u32)), v413);
													if v474 {
														v480 = (words2(v477)[first(&v473) & 7] as u32);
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
									if any(&v427) { (((v428 as u64)) as *mut u64).write_unaligned((l64(cat_w(v426, R([vdupq_n_u32(0); 2])))[last(&v427)] as u64)); }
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
															v529 = add64(splat64(v137 as u64), cat_w(v527, R([vdupq_n_u32(0); 2])));
															v532 = add64(splat64(a28 as u64), mul64(cat_w(v502, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
														{ let i = words2(v527); stj_u32(v516, v552, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `merge_digests_items`'s chunk of every lane.
pub(super) unsafe fn id8e0805622962a44(cx: Cx) {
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
	ica76f9c831bbd0b8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_header_inner`, called.
pub(super) unsafe fn id9020533e53c4467(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v40: R<2>;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v151: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v152: R<2>;
	let mut v154: u64;
	let mut v155: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u64;
	let mut v300: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v307: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u64;
	let mut v358: u32;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v414: u32;
	let mut v415: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v422: u32;
	let mut v423: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v434: u32;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v444: u32;
	let mut v449: u64;
	let mut v450: u32;
	let mut v451: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v462: u32;
	let mut v463: u64;
	let mut v466: u32;
	let mut v467: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v486: u32;
	let mut v487: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u32;
	let mut v507: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v514: u32;
	let mut v515: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v534: u32;
	let mut v535: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v546: u32;
	let mut v547: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v554: u32;
	let mut v555: u64;
	let mut v558: u32;
	let mut v559: u64;
	let mut v562: u32;
	let mut v563: u64;
	let mut v566: u32;
	let mut v567: u64;
	let mut v570: u32;
	let mut v571: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v580: u64;
	let mut v581: u32;
	let mut v582: u64;
	let mut v584: u64;
	let mut v588: u32;
	let mut v593: u64;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: u32;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v606: u32;
	let mut v607: u64;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u64;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: u32;
	let mut v631: u64;
	let mut v634: u32;
	let mut v635: u64;
	let mut v638: u32;
	let mut v639: u64;
	let mut v642: u32;
	let mut v643: u64;
	let mut v646: u32;
	let mut v647: u64;
	let mut v650: u32;
	let mut v651: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v658: u32;
	let mut v659: u64;
	let mut v662: u32;
	let mut v663: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v674: u32;
	let mut v675: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v682: u32;
	let mut v683: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v690: u32;
	let mut v691: u64;
	let mut v694: u32;
	let mut v695: u64;
	let mut v698: u32;
	let mut v699: u64;
	let mut v702: u32;
	let mut v703: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v710: u32;
	let mut v711: u64;
	let mut v714: u32;
	let mut v715: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v722: u32;
	let mut v723: u64;
	let mut v724: u64;
	let mut v725: u32;
	let mut v726: u64;
	let mut v728: u64;
	let mut v732: u32;
	let mut v737: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v866: u32;
	let mut v867: u64;
	let mut v868: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u64;
	let mut v876: u32;
	let mut v881: u64;
	let mut v882: u32;
	let mut v883: u64;
	let mut v886: u32;
	let mut v887: u64;
	let mut v890: u32;
	let mut v891: u64;
	let mut v894: u32;
	let mut v895: u64;
	let mut v898: u32;
	let mut v899: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v914: u32;
	let mut v915: u64;
	let mut v918: u32;
	let mut v919: u64;
	let mut v922: u32;
	let mut v923: u64;
	let mut v926: u32;
	let mut v927: u64;
	let mut v930: u32;
	let mut v931: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v938: u32;
	let mut v939: u64;
	let mut v942: u32;
	let mut v943: u64;
	let mut v946: u32;
	let mut v947: u64;
	let mut v950: u32;
	let mut v951: u64;
	let mut v954: u32;
	let mut v955: u64;
	let mut v958: u32;
	let mut v959: u64;
	let mut v962: u32;
	let mut v963: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v970: u32;
	let mut v971: u64;
	let mut v974: u32;
	let mut v975: u64;
	let mut v978: u32;
	let mut v979: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v986: u32;
	let mut v987: u64;
	let mut v990: u32;
	let mut v991: u64;
	let mut v994: u32;
	let mut v995: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1002: u32;
	let mut v1003: u64;
	let mut v1006: u32;
	let mut v1007: u64;
	let mut v1010: u32;
	let mut v1011: u64;
	let mut v1012: u64;
	let mut v1013: u32;
	let mut v1014: u64;
	let mut v1016: u64;
	let mut v1020: u32;
	let mut v1025: u64;
	let mut v1026: u32;
	let mut v1027: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1034: u32;
	let mut v1035: u64;
	let mut v1038: u32;
	let mut v1039: u64;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1046: u32;
	let mut v1047: u64;
	let mut v1050: u32;
	let mut v1051: u64;
	let mut v1054: u32;
	let mut v1055: u64;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1074: u32;
	let mut v1075: u64;
	let mut v1078: u32;
	let mut v1079: u64;
	let mut v1082: u32;
	let mut v1083: u64;
	let mut v1086: u32;
	let mut v1087: u64;
	let mut v1090: u32;
	let mut v1091: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1098: u32;
	let mut v1099: u64;
	let mut v1102: u32;
	let mut v1103: u64;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1110: u32;
	let mut v1111: u64;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1130: u32;
	let mut v1131: u64;
	let mut v1134: u32;
	let mut v1135: u64;
	let mut v1138: u32;
	let mut v1139: u64;
	let mut v1142: u32;
	let mut v1143: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1150: u32;
	let mut v1151: u64;
	let mut v1154: u32;
	let mut v1155: u64;
	let mut v1156: u64;
	let mut v1157: u32;
	let mut v1158: u64;
	let mut v1160: u64;
	let mut v1164: u32;
	let mut v1169: u64;
	let mut v1170: u32;
	let mut v1171: u64;
	let mut v1174: u32;
	let mut v1175: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1182: u32;
	let mut v1183: u64;
	let mut v1186: u32;
	let mut v1187: u64;
	let mut v1190: u32;
	let mut v1191: u64;
	let mut v1194: u32;
	let mut v1195: u64;
	let mut v1198: u32;
	let mut v1199: u64;
	let mut v1202: u32;
	let mut v1203: u64;
	let mut v1206: u32;
	let mut v1207: u64;
	let mut v1210: u32;
	let mut v1211: u64;
	let mut v1214: u32;
	let mut v1215: u64;
	let mut v1218: u32;
	let mut v1219: u64;
	let mut v1222: u32;
	let mut v1223: u64;
	let mut v1226: u32;
	let mut v1227: u64;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1234: u32;
	let mut v1235: u64;
	let mut v1238: u32;
	let mut v1239: u64;
	let mut v1242: u32;
	let mut v1243: u64;
	let mut v1246: u32;
	let mut v1247: u64;
	let mut v1250: u32;
	let mut v1251: u64;
	let mut v1254: u32;
	let mut v1255: u64;
	let mut v1258: u32;
	let mut v1259: u64;
	let mut v1262: u32;
	let mut v1263: u64;
	let mut v1266: u32;
	let mut v1267: u64;
	let mut v1270: u32;
	let mut v1271: u64;
	let mut v1274: u32;
	let mut v1275: u64;
	let mut v1278: u32;
	let mut v1279: u64;
	let mut v1282: u32;
	let mut v1283: u64;
	let mut v1286: u32;
	let mut v1287: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1294: u32;
	let mut v1295: u64;
	let mut v1298: u32;
	let mut v1299: u64;
	let mut v1300: u64;
	let mut v1301: u32;
	let mut v1302: u64;
	let mut v1304: u64;
	v40 = k;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64).wrapping_add(7936);
	v96 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	core::ptr::copy((v96 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	v101 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(8u32) as u32), a28);
			v128 = (((v119.wrapping_add((((0u32.wrapping_add(v94) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v123, splat(v128 as u32));
			v130 = v129;
			v131 = bic_r(v40, v130);
			v132 = any(&v131);
			if v132 {
				'b8: {
					v135 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v136 = (v135 != 0u32);
					if v136 {
						v151 = splat(if v136 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v147 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v149 = bsl_r(v131, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v151 = v149;
						break 'b8;
					}
				}
				v152 = bsl_r(v131, v151, v129);
				v139 = v152;
				break 'b7;
			} else {
				v139 = v129;
				break 'b7;
			}
		}
		v140 = v139;
		v141 = and_r(v40, v140);
		v142 = bic_r(v40, v141);
		v143 = any(&v142);
		if v143 {
			'b13: {
				v154 = v112.wrapping_add(16u64);
				v155 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v155.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v161 = v109.wrapping_add(16u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v162);
					(((v163.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v166 = (((v161 as u64)) as *const u32).read_unaligned();
					v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v166);
					(((v167.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v161 as u64)) as *const u32).read_unaligned();
					v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v170);
					(((v171.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v161 as u64)) as *const u32).read_unaligned();
					v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v174);
					(((v175.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v161 as u64)) as *const u32).read_unaligned();
					v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v178);
					(((v179.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v161 as u64)) as *const u32).read_unaligned();
					v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v182);
					(((v183.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v161 as u64)) as *const u32).read_unaligned();
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v186);
					(((v187.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v161 as u64)) as *const u32).read_unaligned();
					v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v190);
					(((v191.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v161 as u64)) as *const u32).read_unaligned();
					v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v194);
					(((v195.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v161 as u64)) as *const u32).read_unaligned();
					v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v198);
					(((v199.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v161 as u64)) as *const u32).read_unaligned();
					v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v202);
					(((v203.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v161 as u64)) as *const u32).read_unaligned();
					v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v206);
					(((v207.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v161 as u64)) as *const u32).read_unaligned();
					v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v210);
					(((v211.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v214 = (((v161 as u64)) as *const u32).read_unaligned();
					v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v214);
					(((v215.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v161 as u64)) as *const u32).read_unaligned();
					v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v218);
					(((v219.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v161 as u64)) as *const u32).read_unaligned();
					v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v222);
					(((v223.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v161 as u64)) as *const u32).read_unaligned();
					v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v226);
					(((v227.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v161 as u64)) as *const u32).read_unaligned();
					v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v230);
					(((v231.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v161 as u64)) as *const u32).read_unaligned();
					v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v234);
					(((v235.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v161 as u64)) as *const u32).read_unaligned();
					v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v238);
					(((v239.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v161 as u64)) as *const u32).read_unaligned();
					v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v242);
					(((v243.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v161 as u64)) as *const u32).read_unaligned();
					v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v246);
					(((v247.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v161 as u64)) as *const u32).read_unaligned();
					v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v250);
					(((v251.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v161 as u64)) as *const u32).read_unaligned();
					v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v254);
					(((v255.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v161 as u64)) as *const u32).read_unaligned();
					v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v258);
					(((v259.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v161 as u64)) as *const u32).read_unaligned();
					v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v262);
					(((v263.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v161 as u64)) as *const u32).read_unaligned();
					v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v266);
					(((v267.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v161 as u64)) as *const u32).read_unaligned();
					v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v270);
					(((v271.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v161 as u64)) as *const u32).read_unaligned();
					v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v274);
					(((v275.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v161 as u64)) as *const u32).read_unaligned();
					v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v278);
					(((v279.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v161 as u64)) as *const u32).read_unaligned();
					v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v282);
					(((v283.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v161 as u64)) as *const u32).read_unaligned();
					v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v286);
					(((v287.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v161 as u64)) as *const u32).read_unaligned();
					v291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v290);
					v292 = (((v95 as u64)) as *const u64).read_unaligned();
					v293 = (((v161 as u64)) as *const u32).read_unaligned();
					v294 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v292, v293);
					v296 = (((v294.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v291, v296);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v300 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v300.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v305 = v109.wrapping_add(20u64);
					v306 = (((v305 as u64)) as *const u32).read_unaligned();
					v307 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v306);
					(((v307.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v310 = (((v305 as u64)) as *const u32).read_unaligned();
					v311 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v310);
					(((v311.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v314 = (((v305 as u64)) as *const u32).read_unaligned();
					v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v314);
					(((v315.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v318 = (((v305 as u64)) as *const u32).read_unaligned();
					v319 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v318);
					(((v319.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v322 = (((v305 as u64)) as *const u32).read_unaligned();
					v323 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v322);
					(((v323.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v326 = (((v305 as u64)) as *const u32).read_unaligned();
					v327 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v326);
					(((v327.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v330 = (((v305 as u64)) as *const u32).read_unaligned();
					v331 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v330);
					(((v331.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v334 = (((v305 as u64)) as *const u32).read_unaligned();
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v334);
					(((v335.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v338 = (((v305 as u64)) as *const u32).read_unaligned();
					v339 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v338);
					(((v339.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v342 = (((v305 as u64)) as *const u32).read_unaligned();
					v343 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v342);
					(((v343.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v346 = (((v305 as u64)) as *const u32).read_unaligned();
					v347 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v346);
					(((v347.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v350 = (((v305 as u64)) as *const u32).read_unaligned();
					v351 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v350);
					(((v351.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v354 = (((v305 as u64)) as *const u32).read_unaligned();
					v355 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v354);
					(((v355.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v358 = (((v305 as u64)) as *const u32).read_unaligned();
					v359 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v358);
					(((v359.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v362 = (((v305 as u64)) as *const u32).read_unaligned();
					v363 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v362);
					(((v363.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v366 = (((v305 as u64)) as *const u32).read_unaligned();
					v367 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v366);
					(((v367.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v370 = (((v305 as u64)) as *const u32).read_unaligned();
					v371 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v370);
					(((v371.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v374 = (((v305 as u64)) as *const u32).read_unaligned();
					v375 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v374);
					(((v375.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v378 = (((v305 as u64)) as *const u32).read_unaligned();
					v379 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v378);
					(((v379.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v382 = (((v305 as u64)) as *const u32).read_unaligned();
					v383 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v382);
					(((v383.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v386 = (((v305 as u64)) as *const u32).read_unaligned();
					v387 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v386);
					(((v387.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v390 = (((v305 as u64)) as *const u32).read_unaligned();
					v391 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v390);
					(((v391.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v394 = (((v305 as u64)) as *const u32).read_unaligned();
					v395 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v394);
					(((v395.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v398 = (((v305 as u64)) as *const u32).read_unaligned();
					v399 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v398);
					(((v399.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v402 = (((v305 as u64)) as *const u32).read_unaligned();
					v403 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v402);
					(((v403.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v406 = (((v305 as u64)) as *const u32).read_unaligned();
					v407 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v406);
					(((v407.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v410 = (((v305 as u64)) as *const u32).read_unaligned();
					v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v410);
					(((v411.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v414 = (((v305 as u64)) as *const u32).read_unaligned();
					v415 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v414);
					(((v415.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v418 = (((v305 as u64)) as *const u32).read_unaligned();
					v419 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v418);
					(((v419.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v422 = (((v305 as u64)) as *const u32).read_unaligned();
					v423 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v422);
					(((v423.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v426 = (((v305 as u64)) as *const u32).read_unaligned();
					v427 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v426);
					(((v427.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v430 = (((v305 as u64)) as *const u32).read_unaligned();
					v431 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v430);
					(((v431.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v434 = (((v305 as u64)) as *const u32).read_unaligned();
					v435 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v434);
					v436 = (((v95 as u64)) as *const u64).read_unaligned();
					v437 = (((v305 as u64)) as *const u32).read_unaligned();
					v438 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v436, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v435, v440);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v444 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v444.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v449 = v109.wrapping_add(24u64);
					v450 = (((v449 as u64)) as *const u32).read_unaligned();
					v451 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v450);
					(((v451.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v454 = (((v449 as u64)) as *const u32).read_unaligned();
					v455 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v454);
					(((v455.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v458 = (((v449 as u64)) as *const u32).read_unaligned();
					v459 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v458);
					(((v459.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v462 = (((v449 as u64)) as *const u32).read_unaligned();
					v463 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v462);
					(((v463.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v466 = (((v449 as u64)) as *const u32).read_unaligned();
					v467 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v466);
					(((v467.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v470 = (((v449 as u64)) as *const u32).read_unaligned();
					v471 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v470);
					(((v471.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v474 = (((v449 as u64)) as *const u32).read_unaligned();
					v475 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v474);
					(((v475.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v478 = (((v449 as u64)) as *const u32).read_unaligned();
					v479 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v478);
					(((v479.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v482 = (((v449 as u64)) as *const u32).read_unaligned();
					v483 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v482);
					(((v483.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v486 = (((v449 as u64)) as *const u32).read_unaligned();
					v487 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v486);
					(((v487.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v490 = (((v449 as u64)) as *const u32).read_unaligned();
					v491 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v490);
					(((v491.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v494 = (((v449 as u64)) as *const u32).read_unaligned();
					v495 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v494);
					(((v495.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v498 = (((v449 as u64)) as *const u32).read_unaligned();
					v499 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v498);
					(((v499.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v502 = (((v449 as u64)) as *const u32).read_unaligned();
					v503 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v502);
					(((v503.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v506 = (((v449 as u64)) as *const u32).read_unaligned();
					v507 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v506);
					(((v507.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v510 = (((v449 as u64)) as *const u32).read_unaligned();
					v511 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v510);
					(((v511.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v514 = (((v449 as u64)) as *const u32).read_unaligned();
					v515 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v514);
					(((v515.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v518 = (((v449 as u64)) as *const u32).read_unaligned();
					v519 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v518);
					(((v519.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v522 = (((v449 as u64)) as *const u32).read_unaligned();
					v523 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v522);
					(((v523.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v526 = (((v449 as u64)) as *const u32).read_unaligned();
					v527 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v526);
					(((v527.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v530 = (((v449 as u64)) as *const u32).read_unaligned();
					v531 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v530);
					(((v531.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v534 = (((v449 as u64)) as *const u32).read_unaligned();
					v535 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v534);
					(((v535.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v538 = (((v449 as u64)) as *const u32).read_unaligned();
					v539 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v538);
					(((v539.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v542 = (((v449 as u64)) as *const u32).read_unaligned();
					v543 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v542);
					(((v543.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v546 = (((v449 as u64)) as *const u32).read_unaligned();
					v547 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v546);
					(((v547.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v550 = (((v449 as u64)) as *const u32).read_unaligned();
					v551 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v550);
					(((v551.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v554 = (((v449 as u64)) as *const u32).read_unaligned();
					v555 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v554);
					(((v555.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v558 = (((v449 as u64)) as *const u32).read_unaligned();
					v559 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v558);
					(((v559.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v562 = (((v449 as u64)) as *const u32).read_unaligned();
					v563 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v562);
					(((v563.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v566 = (((v449 as u64)) as *const u32).read_unaligned();
					v567 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v566);
					(((v567.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v570 = (((v449 as u64)) as *const u32).read_unaligned();
					v571 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v570);
					(((v571.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v574 = (((v449 as u64)) as *const u32).read_unaligned();
					v575 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v574);
					(((v575.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v578 = (((v449 as u64)) as *const u32).read_unaligned();
					v579 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v578);
					v580 = (((v95 as u64)) as *const u64).read_unaligned();
					v581 = (((v449 as u64)) as *const u32).read_unaligned();
					v582 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v580, v581);
					v584 = (((v582.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v579, v584);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v588 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v588.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v593 = v109.wrapping_add(28u64);
					v594 = (((v593 as u64)) as *const u32).read_unaligned();
					v595 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v594);
					(((v595.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v598 = (((v593 as u64)) as *const u32).read_unaligned();
					v599 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v598);
					(((v599.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v602 = (((v593 as u64)) as *const u32).read_unaligned();
					v603 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v602);
					(((v603.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v606 = (((v593 as u64)) as *const u32).read_unaligned();
					v607 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v606);
					(((v607.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v610 = (((v593 as u64)) as *const u32).read_unaligned();
					v611 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v610);
					(((v611.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v614 = (((v593 as u64)) as *const u32).read_unaligned();
					v615 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v614);
					(((v615.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v618 = (((v593 as u64)) as *const u32).read_unaligned();
					v619 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v618);
					(((v619.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v622 = (((v593 as u64)) as *const u32).read_unaligned();
					v623 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v622);
					(((v623.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v626 = (((v593 as u64)) as *const u32).read_unaligned();
					v627 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v626);
					(((v627.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v630 = (((v593 as u64)) as *const u32).read_unaligned();
					v631 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v630);
					(((v631.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v634 = (((v593 as u64)) as *const u32).read_unaligned();
					v635 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v634);
					(((v635.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v638 = (((v593 as u64)) as *const u32).read_unaligned();
					v639 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v638);
					(((v639.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v642 = (((v593 as u64)) as *const u32).read_unaligned();
					v643 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v642);
					(((v643.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v646 = (((v593 as u64)) as *const u32).read_unaligned();
					v647 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v646);
					(((v647.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v650 = (((v593 as u64)) as *const u32).read_unaligned();
					v651 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v650);
					(((v651.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v654 = (((v593 as u64)) as *const u32).read_unaligned();
					v655 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v654);
					(((v655.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v658 = (((v593 as u64)) as *const u32).read_unaligned();
					v659 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v658);
					(((v659.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v662 = (((v593 as u64)) as *const u32).read_unaligned();
					v663 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v662);
					(((v663.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v666 = (((v593 as u64)) as *const u32).read_unaligned();
					v667 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v666);
					(((v667.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v670 = (((v593 as u64)) as *const u32).read_unaligned();
					v671 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v670);
					(((v671.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v674 = (((v593 as u64)) as *const u32).read_unaligned();
					v675 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v674);
					(((v675.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v678 = (((v593 as u64)) as *const u32).read_unaligned();
					v679 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v678);
					(((v679.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v682 = (((v593 as u64)) as *const u32).read_unaligned();
					v683 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v682);
					(((v683.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v686 = (((v593 as u64)) as *const u32).read_unaligned();
					v687 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v686);
					(((v687.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v690 = (((v593 as u64)) as *const u32).read_unaligned();
					v691 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v690);
					(((v691.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v694 = (((v593 as u64)) as *const u32).read_unaligned();
					v695 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v694);
					(((v695.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v698 = (((v593 as u64)) as *const u32).read_unaligned();
					v699 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v698);
					(((v699.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v702 = (((v593 as u64)) as *const u32).read_unaligned();
					v703 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v702);
					(((v703.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v706 = (((v593 as u64)) as *const u32).read_unaligned();
					v707 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v706);
					(((v707.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v710 = (((v593 as u64)) as *const u32).read_unaligned();
					v711 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v710);
					(((v711.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v714 = (((v593 as u64)) as *const u32).read_unaligned();
					v715 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v714);
					(((v715.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v718 = (((v593 as u64)) as *const u32).read_unaligned();
					v719 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v718);
					(((v719.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v722 = (((v593 as u64)) as *const u32).read_unaligned();
					v723 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v722);
					v724 = (((v95 as u64)) as *const u64).read_unaligned();
					v725 = (((v593 as u64)) as *const u32).read_unaligned();
					v726 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v724, v725);
					v728 = (((v726.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v723, v728);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v732 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v732.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v737 = v109.wrapping_add(32u64);
					v738 = (((v737 as u64)) as *const u32).read_unaligned();
					v739 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v738);
					(((v739.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v742 = (((v737 as u64)) as *const u32).read_unaligned();
					v743 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v742);
					(((v743.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v746 = (((v737 as u64)) as *const u32).read_unaligned();
					v747 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v746);
					(((v747.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v750 = (((v737 as u64)) as *const u32).read_unaligned();
					v751 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v750);
					(((v751.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v754 = (((v737 as u64)) as *const u32).read_unaligned();
					v755 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v754);
					(((v755.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v758 = (((v737 as u64)) as *const u32).read_unaligned();
					v759 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v758);
					(((v759.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v762 = (((v737 as u64)) as *const u32).read_unaligned();
					v763 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v762);
					(((v763.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v766 = (((v737 as u64)) as *const u32).read_unaligned();
					v767 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v766);
					(((v767.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v770 = (((v737 as u64)) as *const u32).read_unaligned();
					v771 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v770);
					(((v771.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v774 = (((v737 as u64)) as *const u32).read_unaligned();
					v775 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v774);
					(((v775.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v778 = (((v737 as u64)) as *const u32).read_unaligned();
					v779 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v778);
					(((v779.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v782 = (((v737 as u64)) as *const u32).read_unaligned();
					v783 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v782);
					(((v783.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v786 = (((v737 as u64)) as *const u32).read_unaligned();
					v787 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v786);
					(((v787.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v790 = (((v737 as u64)) as *const u32).read_unaligned();
					v791 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v790);
					(((v791.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v794 = (((v737 as u64)) as *const u32).read_unaligned();
					v795 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v794);
					(((v795.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v798 = (((v737 as u64)) as *const u32).read_unaligned();
					v799 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v798);
					(((v799.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v802 = (((v737 as u64)) as *const u32).read_unaligned();
					v803 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v802);
					(((v803.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v806 = (((v737 as u64)) as *const u32).read_unaligned();
					v807 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v806);
					(((v807.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v810 = (((v737 as u64)) as *const u32).read_unaligned();
					v811 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v810);
					(((v811.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v814 = (((v737 as u64)) as *const u32).read_unaligned();
					v815 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v814);
					(((v815.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v818 = (((v737 as u64)) as *const u32).read_unaligned();
					v819 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v818);
					(((v819.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v822 = (((v737 as u64)) as *const u32).read_unaligned();
					v823 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v822);
					(((v823.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v826 = (((v737 as u64)) as *const u32).read_unaligned();
					v827 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v826);
					(((v827.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v830 = (((v737 as u64)) as *const u32).read_unaligned();
					v831 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v830);
					(((v831.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v834 = (((v737 as u64)) as *const u32).read_unaligned();
					v835 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v834);
					(((v835.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v838 = (((v737 as u64)) as *const u32).read_unaligned();
					v839 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v838);
					(((v839.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v842 = (((v737 as u64)) as *const u32).read_unaligned();
					v843 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v842);
					(((v843.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v846 = (((v737 as u64)) as *const u32).read_unaligned();
					v847 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v846);
					(((v847.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v850 = (((v737 as u64)) as *const u32).read_unaligned();
					v851 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v850);
					(((v851.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v854 = (((v737 as u64)) as *const u32).read_unaligned();
					v855 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v854);
					(((v855.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v858 = (((v737 as u64)) as *const u32).read_unaligned();
					v859 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v858);
					(((v859.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v862 = (((v737 as u64)) as *const u32).read_unaligned();
					v863 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v862);
					(((v863.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v866 = (((v737 as u64)) as *const u32).read_unaligned();
					v867 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v866);
					v868 = (((v95 as u64)) as *const u64).read_unaligned();
					v869 = (((v737 as u64)) as *const u32).read_unaligned();
					v870 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v868, v869);
					v872 = (((v870.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v867, v872);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v876 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v876.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v881 = v109.wrapping_add(36u64);
					v882 = (((v881 as u64)) as *const u32).read_unaligned();
					v883 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v882);
					(((v883.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v886 = (((v881 as u64)) as *const u32).read_unaligned();
					v887 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v886);
					(((v887.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v890 = (((v881 as u64)) as *const u32).read_unaligned();
					v891 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v890);
					(((v891.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v894 = (((v881 as u64)) as *const u32).read_unaligned();
					v895 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v894);
					(((v895.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v898 = (((v881 as u64)) as *const u32).read_unaligned();
					v899 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v898);
					(((v899.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v902 = (((v881 as u64)) as *const u32).read_unaligned();
					v903 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v902);
					(((v903.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v906 = (((v881 as u64)) as *const u32).read_unaligned();
					v907 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v906);
					(((v907.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v910 = (((v881 as u64)) as *const u32).read_unaligned();
					v911 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v910);
					(((v911.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v914 = (((v881 as u64)) as *const u32).read_unaligned();
					v915 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v914);
					(((v915.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v918 = (((v881 as u64)) as *const u32).read_unaligned();
					v919 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v918);
					(((v919.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v922 = (((v881 as u64)) as *const u32).read_unaligned();
					v923 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v922);
					(((v923.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v926 = (((v881 as u64)) as *const u32).read_unaligned();
					v927 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v926);
					(((v927.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v930 = (((v881 as u64)) as *const u32).read_unaligned();
					v931 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v930);
					(((v931.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v934 = (((v881 as u64)) as *const u32).read_unaligned();
					v935 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v934);
					(((v935.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v938 = (((v881 as u64)) as *const u32).read_unaligned();
					v939 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v938);
					(((v939.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v942 = (((v881 as u64)) as *const u32).read_unaligned();
					v943 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v942);
					(((v943.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v946 = (((v881 as u64)) as *const u32).read_unaligned();
					v947 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v946);
					(((v947.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v950 = (((v881 as u64)) as *const u32).read_unaligned();
					v951 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v950);
					(((v951.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v954 = (((v881 as u64)) as *const u32).read_unaligned();
					v955 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v954);
					(((v955.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v958 = (((v881 as u64)) as *const u32).read_unaligned();
					v959 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v958);
					(((v959.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v962 = (((v881 as u64)) as *const u32).read_unaligned();
					v963 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v962);
					(((v963.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v966 = (((v881 as u64)) as *const u32).read_unaligned();
					v967 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v966);
					(((v967.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v970 = (((v881 as u64)) as *const u32).read_unaligned();
					v971 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v970);
					(((v971.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v974 = (((v881 as u64)) as *const u32).read_unaligned();
					v975 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v974);
					(((v975.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v978 = (((v881 as u64)) as *const u32).read_unaligned();
					v979 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v978);
					(((v979.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v982 = (((v881 as u64)) as *const u32).read_unaligned();
					v983 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v982);
					(((v983.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v986 = (((v881 as u64)) as *const u32).read_unaligned();
					v987 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v986);
					(((v987.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v990 = (((v881 as u64)) as *const u32).read_unaligned();
					v991 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v990);
					(((v991.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v994 = (((v881 as u64)) as *const u32).read_unaligned();
					v995 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v994);
					(((v995.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v998 = (((v881 as u64)) as *const u32).read_unaligned();
					v999 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v998);
					(((v999.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1002 = (((v881 as u64)) as *const u32).read_unaligned();
					v1003 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1002);
					(((v1003.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1006 = (((v881 as u64)) as *const u32).read_unaligned();
					v1007 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1006);
					(((v1007.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1010 = (((v881 as u64)) as *const u32).read_unaligned();
					v1011 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1010);
					v1012 = (((v95 as u64)) as *const u64).read_unaligned();
					v1013 = (((v881 as u64)) as *const u32).read_unaligned();
					v1014 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1012, v1013);
					v1016 = (((v1014.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1011, v1016);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1020 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v1020.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1025 = v109.wrapping_add(40u64);
					v1026 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1027 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1026);
					(((v1027.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1030 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1031 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1030);
					(((v1031.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1034 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1035 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1034);
					(((v1035.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1038 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1039 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1038);
					(((v1039.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1042 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1043 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1042);
					(((v1043.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1046 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1047 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1046);
					(((v1047.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1050 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1051 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1050);
					(((v1051.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1054 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1055 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1054);
					(((v1055.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1058 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1059 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1058);
					(((v1059.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1062 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1063 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1062);
					(((v1063.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1066 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1067 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1066);
					(((v1067.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1070 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1071 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1070);
					(((v1071.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1074 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1075 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1074);
					(((v1075.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1078 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1079 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1078);
					(((v1079.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1082 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1083 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1082);
					(((v1083.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1086 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1087 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1086);
					(((v1087.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1090 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1091 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1090);
					(((v1091.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1094 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1095 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1094);
					(((v1095.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1098 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1099 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1098);
					(((v1099.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1102 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1103 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1102);
					(((v1103.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1106 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1107 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1106);
					(((v1107.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1110 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1110);
					(((v1111.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1114 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1114);
					(((v1115.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1118 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1118);
					(((v1119.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1122 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1122);
					(((v1123.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1126 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1126);
					(((v1127.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1130 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1130);
					(((v1131.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1134 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1134);
					(((v1135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1138 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1138);
					(((v1139.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1142 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1142);
					(((v1143.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1146 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1146);
					(((v1147.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1150 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1150);
					(((v1151.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1154 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1154);
					v1156 = (((v95 as u64)) as *const u64).read_unaligned();
					v1157 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1158 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1156, v1157);
					v1160 = (((v1158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1155, v1160);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1164 = (((v154 as u64)) as *const u32).read_unaligned();
			if ((((v1164.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1169 = v109.wrapping_add(44u64);
				v1170 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1170);
				(((v1171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
				v1174 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1174);
				(((v1175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1178 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1178);
				(((v1179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1182 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1182);
				(((v1183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1186 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1186);
				(((v1187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1190 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1190);
				(((v1191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1194 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1194);
				(((v1195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1198 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1198);
				(((v1199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1202 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1202);
				(((v1203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1206 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1206);
				(((v1207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1210 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1210);
				(((v1211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1214 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1214);
				(((v1215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1218 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1218);
				(((v1219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
				v1222 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1222);
				(((v1223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1226 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1226);
				(((v1227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1230 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1230);
				(((v1231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1234 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1234);
				(((v1235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1238 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1238);
				(((v1239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1242 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1242);
				(((v1243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1246 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1246);
				(((v1247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1250 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1250);
				(((v1251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1254 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1254);
				(((v1255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1258 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1258);
				(((v1259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1262 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1262);
				(((v1263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1266 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1266);
				(((v1267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1270 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1270);
				(((v1271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1274 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1274);
				(((v1275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1278 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1278);
				(((v1279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1282 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1282);
				(((v1283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1286 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1286);
				(((v1287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1290 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1290);
				(((v1291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1294 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1294);
				(((v1295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1298 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1299 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1298);
				v1300 = (((v95 as u64)) as *const u64).read_unaligned();
				v1301 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1302 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1300, v1301);
				v1304 = (((v1302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1299, v1304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_stats_inner`, called.
pub(super) unsafe fn id90d0019eb1b884d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(71680);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(74240), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(74240), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(57856), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(57856), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(54784), 64);
			cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(34304), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(54784)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i058451c2e0d9d496(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v143, v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(80384), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(80384), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v7, 104);
			v154 = fla((cx.fp as u64).wrapping_add(45312), 280);
			ic211a6f534490eb2(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v121, v139);
			v156 = fla((cx.fp as u64).wrapping_add(78848), 280);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(78848), &v7, 280);
			i7ae2c53956d56eb5(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v7, v139, v140, v154, v78, a30, a31, a28);
			return ;
		}
	}
}

