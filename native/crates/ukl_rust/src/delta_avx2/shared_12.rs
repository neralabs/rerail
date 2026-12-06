//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce8253f848ef084(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v122: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v146: u32;
	let mut v141: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v159: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v173: u32;
	let mut v199: u32;
	let mut v194: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: u32;
	let mut v244: u32;
	let mut v226: u32;
	let mut v252: u32;
	let mut v247: u32;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v265: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v274: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v293: u32;
	let mut v297: u32;
	let mut v279: u32;
	let mut v305: u32;
	let mut v300: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v318: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v327: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v344: u32;
	let mut v346: u32;
	let mut v350: u32;
	let mut v332: u32;
	let mut v358: u32;
	let mut v353: u32;
	let mut v360: u32;
	let mut v361: u64;
	let mut v362: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v371: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v393: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v397: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v385: u32;
	let mut v411: u32;
	let mut v406: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: u32;
	let mut v418: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v433: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v450: u32;
	let mut v452: u32;
	let mut v456: u32;
	let mut v438: u32;
	let mut v464: u32;
	let mut v459: u32;
	let mut v466: u32;
	let mut v467: u64;
	let mut v468: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v477: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v486: u64;
	let mut v499: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v503: u32;
	let mut v505: u32;
	let mut v509: u32;
	let mut v491: u32;
	let mut v512: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v516: u32;
	let mut v519: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v525: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v534: u64;
	let mut v539: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20992), v13);
	v70 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v13, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v13, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v96 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v104 = v97;
				break 'b5;
			} else {
				v101 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v102 = (v101 != 0u32);
				v104 = v102;
				break 'b5;
			}
		}
		if v104 {
			return ;
		} else {
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v13, v116);
			v118 = bic_r(v13, v117);
			v119 = any(&v118);
			if v119 {
				'b14: {
					v121 = v86.wrapping_add(16u64);
					v122 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v128 = v83.wrapping_add(52u64);
							v129 = (((v128 as u64)) as *const u32).read_unaligned();
							v130 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v129);
							v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v134 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v138 = v132.wrapping_add(128u32.wrapping_mul(v134.wrapping_mul(8u32).wrapping_add(0u32)));
							if v119 {
								v146 = 0u32;
								'l15: loop {
									v148 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v149 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v148);
									v150 = 4u32.wrapping_mul(v146);
									v153 = v149.wrapping_add(((344u32.wrapping_add(v150) as u64)));
									v154 = (((v128 as u64)) as *const u32).read_unaligned();
									v155 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v154);
									v159 = (((v155.wrapping_add(((v138.wrapping_add(v150) as u64))) as u64)) as *const u32).read_unaligned();
									(((v153 as u64)) as *mut u32).write_unaligned(v159);
									if v119 {
										v173 = v146.wrapping_add(1u32);
										if v119 {
											if ((v173 < 32u32)) {
												v146 = v173;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v162 = v83.wrapping_add(20u64);
						v163 = (((v162 as u64)) as *const u32).read_unaligned();
						v164 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v163);
						v165 = (((v162 as u64)) as *const u32).read_unaligned();
						v166 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v165);
						v168 = (((v166.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v164, v168);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v141 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v141.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v181 = v83.wrapping_add(52u64);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							v183 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v182);
							v185 = (((v183.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v187 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v191 = v185.wrapping_add(128u32.wrapping_mul(v187.wrapping_mul(8u32).wrapping_add(1u32)));
							if v119 {
								v199 = 0u32;
								'l26: loop {
									v201 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v202 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v201);
									v203 = 4u32.wrapping_mul(v199);
									v206 = v202.wrapping_add(((344u32.wrapping_add(v203) as u64)));
									v207 = (((v181 as u64)) as *const u32).read_unaligned();
									v208 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v207);
									v212 = (((v208.wrapping_add(((v191.wrapping_add(v203) as u64))) as u64)) as *const u32).read_unaligned();
									(((v206 as u64)) as *mut u32).write_unaligned(v212);
									if v119 {
										v226 = v199.wrapping_add(1u32);
										if v119 {
											if ((v226 < 32u32)) {
												v199 = v226;
												continue 'l26;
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
							} else {
								break 'b27;
							}
						}
						v215 = v83.wrapping_add(24u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v218);
						v221 = (((v219.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v217, v221);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v194 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v194.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v234 = v83.wrapping_add(52u64);
							v235 = (((v234 as u64)) as *const u32).read_unaligned();
							v236 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v235);
							v238 = (((v236.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v240 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v244 = v238.wrapping_add(128u32.wrapping_mul(v240.wrapping_mul(8u32).wrapping_add(2u32)));
							if v119 {
								v252 = 0u32;
								'l39: loop {
									v254 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v255 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v254);
									v256 = 4u32.wrapping_mul(v252);
									v259 = v255.wrapping_add(((344u32.wrapping_add(v256) as u64)));
									v260 = (((v234 as u64)) as *const u32).read_unaligned();
									v261 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v260);
									v265 = (((v261.wrapping_add(((v244.wrapping_add(v256) as u64))) as u64)) as *const u32).read_unaligned();
									(((v259 as u64)) as *mut u32).write_unaligned(v265);
									if v119 {
										v279 = v252.wrapping_add(1u32);
										if v119 {
											if ((v279 < 32u32)) {
												v252 = v279;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v268 = v83.wrapping_add(28u64);
						v269 = (((v268 as u64)) as *const u32).read_unaligned();
						v270 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v269);
						v271 = (((v268 as u64)) as *const u32).read_unaligned();
						v272 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v271);
						v274 = (((v272.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v270, v274);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v247 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v247.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v287 = v83.wrapping_add(52u64);
							v288 = (((v287 as u64)) as *const u32).read_unaligned();
							v289 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v288);
							v291 = (((v289.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v293 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v297 = v291.wrapping_add(128u32.wrapping_mul(v293.wrapping_mul(8u32).wrapping_add(3u32)));
							if v119 {
								v305 = 0u32;
								'l52: loop {
									v307 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v307);
									v309 = 4u32.wrapping_mul(v305);
									v312 = v308.wrapping_add(((344u32.wrapping_add(v309) as u64)));
									v313 = (((v287 as u64)) as *const u32).read_unaligned();
									v314 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v313);
									v318 = (((v314.wrapping_add(((v297.wrapping_add(v309) as u64))) as u64)) as *const u32).read_unaligned();
									(((v312 as u64)) as *mut u32).write_unaligned(v318);
									if v119 {
										v332 = v305.wrapping_add(1u32);
										if v119 {
											if ((v332 < 32u32)) {
												v305 = v332;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v321 = v83.wrapping_add(32u64);
						v322 = (((v321 as u64)) as *const u32).read_unaligned();
						v323 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v322);
						v324 = (((v321 as u64)) as *const u32).read_unaligned();
						v325 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v324);
						v327 = (((v325.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v323, v327);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v300 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v300.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v340 = v83.wrapping_add(52u64);
							v341 = (((v340 as u64)) as *const u32).read_unaligned();
							v342 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v341);
							v344 = (((v342.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v346 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v350 = v344.wrapping_add(128u32.wrapping_mul(v346.wrapping_mul(8u32).wrapping_add(4u32)));
							if v119 {
								v358 = 0u32;
								'l65: loop {
									v360 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v361 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v360);
									v362 = 4u32.wrapping_mul(v358);
									v365 = v361.wrapping_add(((344u32.wrapping_add(v362) as u64)));
									v366 = (((v340 as u64)) as *const u32).read_unaligned();
									v367 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v366);
									v371 = (((v367.wrapping_add(((v350.wrapping_add(v362) as u64))) as u64)) as *const u32).read_unaligned();
									(((v365 as u64)) as *mut u32).write_unaligned(v371);
									if v119 {
										v385 = v358.wrapping_add(1u32);
										if v119 {
											if ((v385 < 32u32)) {
												v358 = v385;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v374 = v83.wrapping_add(36u64);
						v375 = (((v374 as u64)) as *const u32).read_unaligned();
						v376 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v375);
						v377 = (((v374 as u64)) as *const u32).read_unaligned();
						v378 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v377);
						v380 = (((v378.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v376, v380);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v353 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v353.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v393 = v83.wrapping_add(52u64);
							v394 = (((v393 as u64)) as *const u32).read_unaligned();
							v395 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v394);
							v397 = (((v395.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v399 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v403 = v397.wrapping_add(128u32.wrapping_mul(v399.wrapping_mul(8u32).wrapping_add(5u32)));
							if v119 {
								v411 = 0u32;
								'l78: loop {
									v413 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v414 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v413);
									v415 = 4u32.wrapping_mul(v411);
									v418 = v414.wrapping_add(((344u32.wrapping_add(v415) as u64)));
									v419 = (((v393 as u64)) as *const u32).read_unaligned();
									v420 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v419);
									v424 = (((v420.wrapping_add(((v403.wrapping_add(v415) as u64))) as u64)) as *const u32).read_unaligned();
									(((v418 as u64)) as *mut u32).write_unaligned(v424);
									if v119 {
										v438 = v411.wrapping_add(1u32);
										if v119 {
											if ((v438 < 32u32)) {
												v411 = v438;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v427 = v83.wrapping_add(40u64);
						v428 = (((v427 as u64)) as *const u32).read_unaligned();
						v429 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v428);
						v430 = (((v427 as u64)) as *const u32).read_unaligned();
						v431 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v430);
						v433 = (((v431.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v429, v433);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v406 = (((v121 as u64)) as *const u32).read_unaligned();
					if ((((v406.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v446 = v83.wrapping_add(52u64);
							v447 = (((v446 as u64)) as *const u32).read_unaligned();
							v448 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v447);
							v450 = (((v448.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v452 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v456 = v450.wrapping_add(128u32.wrapping_mul(v452.wrapping_mul(8u32).wrapping_add(6u32)));
							if v119 {
								v464 = 0u32;
								'l91: loop {
									v466 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v467 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v466);
									v468 = 4u32.wrapping_mul(v464);
									v471 = v467.wrapping_add(((344u32.wrapping_add(v468) as u64)));
									v472 = (((v446 as u64)) as *const u32).read_unaligned();
									v473 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v472);
									v477 = (((v473.wrapping_add(((v456.wrapping_add(v468) as u64))) as u64)) as *const u32).read_unaligned();
									(((v471 as u64)) as *mut u32).write_unaligned(v477);
									if v119 {
										v491 = v464.wrapping_add(1u32);
										if v119 {
											if ((v491 < 32u32)) {
												v464 = v491;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v480 = v83.wrapping_add(44u64);
						v481 = (((v480 as u64)) as *const u32).read_unaligned();
						v482 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v481);
						v483 = (((v480 as u64)) as *const u32).read_unaligned();
						v484 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v483);
						v486 = (((v484.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v482, v486);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v459 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v459.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v499 = v83.wrapping_add(52u64);
						v500 = (((v499 as u64)) as *const u32).read_unaligned();
						v501 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v500);
						v503 = (((v501.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v505 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v509 = v503.wrapping_add(128u32.wrapping_mul(v505.wrapping_mul(8u32).wrapping_add(7u32)));
						if v119 {
							v512 = 0u32;
							'l103: loop {
								v514 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v515 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v514);
								v516 = 4u32.wrapping_mul(v512);
								v519 = v515.wrapping_add(((344u32.wrapping_add(v516) as u64)));
								v520 = (((v499 as u64)) as *const u32).read_unaligned();
								v521 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v520);
								v525 = (((v521.wrapping_add(((v509.wrapping_add(v516) as u64))) as u64)) as *const u32).read_unaligned();
								(((v519 as u64)) as *mut u32).write_unaligned(v525);
								if v119 {
									v539 = v512.wrapping_add(1u32);
									if v119 {
										if ((v539 < 32u32)) {
											v512 = v539;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v528 = v83.wrapping_add(48u64);
					v529 = (((v528 as u64)) as *const u32).read_unaligned();
					v530 = i3da52405010071fc(cx, fp.wrapping_add(20992), v118, v67, v529);
					v531 = (((v528 as u64)) as *const u32).read_unaligned();
					v532 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v118, v74, v531);
					v534 = (((v532.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20992), v118, v530, v534);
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

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cfd57ec5bcf531d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d208b9ddd558820(cx: Cx) {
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
	ia30e14a10e223b8c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d7a561fa27875b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da2454da8c064bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v53: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ddd7e17f316535b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e29f2a296f2374b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v2, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v2, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e3ce64380fdd7f8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v248: u64;
	let mut v43: R<2>;
	let mut v249: u64;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v250: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v251: u64;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v190: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v176: R<1>;
	let mut v203: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v221: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v230: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v239: R<1>;
	let mut v246: R<1>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v29 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v5, a0, v28, a6, 2u32);
		v30 = i644a3c7a633dea71(cx, fp.wrapping_add(20480), v5, a0, v28, a6, 3u32);
		v31 = i644a3c7a633dea71(cx, fp.wrapping_add(12800), v5, a0, v28, a6, 4u32);
		v32 = i644a3c7a633dea71(cx, fp.wrapping_add(12800), v5, a0, v28, a6, 5u32);
		v34 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v37 = eq64(v31, splat64(((v34 as i64)) as u64));
		v38 = and_r(v5, v37);
		v39 = any(&v38);
		if v39 {
			v41 = i81dc68fad5120f60(cx, fp.wrapping_add(12800), v38, a0, a4, a5, v29, v30);
			v42 = fla((fp as u64).wrapping_add(10496), 4);
			v248 = (fp as u64).wrapping_add(10496);
			v43 = fla((fp as u64).wrapping_add(10752), 4);
			v249 = (fp as u64).wrapping_add(10752);
			v44 = i8cfa4916eee1d88c(cx, fp.wrapping_add(12800), v38, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a4, a5, a6, v41, v248, v249);
			v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
			v47 = and_r(v38, v46);
			v48 = bic_r(v38, v47);
			v49 = any(&v48);
			if v49 {
				v57 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v58 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v59 = fla((fp as u64).wrapping_add(11008), 4);
				v250 = (fp as u64).wrapping_add(11008);
				v60 = i347ea1030b3f388e(cx, fp.wrapping_add(12800), v48, splat64(a1 as u64), v32, v41, v57, v58, v250);
				v62 = bsl_r(v48, cne_r(v60, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v63 = orr_r(v47, v48);
				(v52, v53) = (v63, v62);
				break 'b5;
			} else {
				(v52, v53) = (v47, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v52, v53) = (v16, splat(if v22 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b10: {
		v54 = bic_r(v5, v52);
		v55 = any(&v54);
		if v55 {
			'b13: {
				v66 = i707a05f3f122f915(cx, fp.wrapping_add(12800), v54, a1, v31, v32);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v54, v68);
				v70 = any(&v69);
				if v70 {
					'b14: {
						v75 = id34213f3d9281998(cx, fp.wrapping_add(12800), v69, a0, a1, a2, a3, a4, a5, a6);
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v86 = i8cfeb13546c3a1bc(cx, fp.wrapping_add(12800), v77, a0, a1, a2, a3, a4, a5, a6);
							v88 = bsl_r(v77, ceq_r(v86, R([vdupq_n_u32(0); 1])), v75);
							v91 = v88;
							break 'b14;
						} else {
							v91 = v75;
							break 'b14;
						}
					}
					v92 = bsl_r(v69, v91, v53);
					v93 = orr_r(v52, v69);
					(v81, v82) = (v93, v92);
					break 'b13;
				} else {
					(v81, v82) = (v52, v53);
					break 'b13;
				}
			}
			v83 = bic_r(v54, v81);
			v84 = any(&v83);
			if v84 {
				v95 = fla((fp as u64).wrapping_add(10752), 4);
				{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v83, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v97 = fla((fp as u64).wrapping_add(11008), 4);
				v98 = i81dc68fad5120f60(cx, fp.wrapping_add(12800), v83, a0, a4, a5, v29, v30);
				{ let v = v98; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v83, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				(v102, v103, v104, v105, v106) = (v83, v82, v81, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l17: loop {
					'b22: {
						v107 = any(&v102);
						if v107 {
							v116 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v117 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v119 = clt_r(v116, v117);
							v120 = and_r(v102, v119);
							v121 = any(&v120);
							if v121 {
								'b29: {
									v124 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v126 = ie95b333a2a17db71(cx, fp.wrapping_add(12800), v120, a0, a4, a5, v29, v30, cat_w(v124, R([vdupq_n_u32(0); 1])));
									v128 = ceq_r(v126, splat(4294967295u32 as u32));
									v129 = and_r(v120, v128);
									v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v103);
									v131 = orr_r(v104, v129);
									v132 = bic_r(v120, v131);
									v133 = any(&v132);
									if v133 {
										v136 = cat_w(v126, R([vdupq_n_u32(0); 1]));
										v137 = fla((fp as u64).wrapping_add(11520), 4);
										v251 = (fp as u64).wrapping_add(11520);
										v138 = i9fe7c9540716f6d5(cx, fp.wrapping_add(12800), v132, splat64(a0 as u64), a4, v136, v251);
										v140 = ceq_r(v138, splat(0u32 as u32));
										v141 = and_r(v132, v140);
										v142 = bsl_r(v141, splat(if false { u32::MAX } else { 0 }), v130);
										v143 = orr_r(v131, v141);
										v144 = bic_r(v132, v143);
										v145 = any(&v144);
										if v145 {
											'b38: {
												v155 = ceq_r(v138, splat(1u32 as u32));
												v156 = v155;
												v157 = and_r(v144, v156);
												v158 = any(&v157);
												if v158 {
													v161 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v162 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(12800), v157, splat64(a1 as u64), a2, a3, v161);
													v164 = bsl_r(v157, ceq_r(v162, splat(4294967295u32 as u32)), v155);
													v167 = v164;
													break 'b38;
												} else {
													v167 = v155;
													break 'b38;
												}
											}
											v168 = v167;
											v169 = and_r(v144, v168);
											v170 = bsl_r(v169, splat(if true { u32::MAX } else { 0 }), v105);
											v172 = ceq_r(v138, splat(6u32 as u32));
											v173 = and_r(v144, v172);
											v174 = bsl_r(v173, splat(if true { u32::MAX } else { 0 }), v106);
											(v148, v149, v150, v151) = (v143, v142, v170, v174);
											break 'b29;
										} else {
											(v148, v149, v150, v151) = (v143, v142, v105, v106);
											break 'b29;
										}
									} else {
										(v148, v149, v150, v151) = (v131, v130, v105, v106);
										break 'b29;
									}
								}
								v152 = bic_r(v120, v148);
								v153 = any(&v152);
								if v153 {
									v176 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = add_r(v176, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									(v102, v103, v104, v105, v106) = (v152, v149, v148, v150, v151);
									continue 'l17;
								} else {
									(v109, v110, v111, v112) = (v148, v150, v149, v151);
									break 'b22;
								}
							} else {
								(v109, v110, v111, v112) = (v104, v105, v103, v106);
								break 'b22;
							}
						} else {
							(v109, v110, v111, v112) = (v104, v105, v103, v106);
							break 'b22;
						}
					}
					v113 = bic_r(v83, v109);
					v114 = any(&v113);
					if v114 {
						v181 = v110;
						v182 = and_r(v113, v181);
						v183 = bsl_r(v182, splat(if false { u32::MAX } else { 0 }), v111);
						v184 = orr_r(v109, v182);
						v185 = bic_r(v113, v184);
						v186 = any(&v185);
						if v186 {
							v190 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
							v193 = eq64(v31, splat64(((v190 as i64)) as u64));
							v194 = and_r(v185, v193);
							v196 = bsl_r(v194, ceq_r(v112, R([vdupq_n_u32(0); 1])), v183);
							v197 = orr_r(v184, v194);
							v198 = bic_r(v185, v197);
							v199 = any(&v198);
							if v199 {
								'b43: {
									v203 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
									v205 = eq64(v31, splat64(((v203 as i64)) as u64));
									v206 = v205;
									v207 = bic_r(v198, v206);
									v208 = any(&v207);
									if v208 {
										'b46: {
											v211 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
											v212 = and_r(v112, v211);
											v214 = and_r(v212, ceq_r(a8, R([vdupq_n_u32(0); 1])));
											v215 = v214;
											v216 = bic_r(v207, v215);
											v217 = any(&v216);
											if v217 {
												'b49: {
													v223 = v211;
													v224 = and_r(v216, v223);
													v225 = any(&v224);
													if v225 {
														'b50: {
															v232 = eq64(v32, a9);
															v233 = v232;
															v234 = bic_r(v224, v233);
															v235 = any(&v234);
															if v235 {
																v241 = ib8d8030f930995dd(cx, fp.wrapping_add(12800), v234, a0, v32);
																v242 = bsl_r(v234, v241, v232);
																v245 = v242;
																break 'b50;
															} else {
																v245 = v232;
																break 'b50;
															}
														}
														v246 = bsl_r(v224, v245, v211);
														v238 = v246;
														break 'b49;
													} else {
														v238 = v211;
														break 'b49;
													}
												}
												v239 = bsl_r(v216, v238, v214);
												v228 = v239;
												break 'b46;
											} else {
												v228 = v214;
												break 'b46;
											}
										}
										v230 = bsl_r(v207, ceq_r(v228, R([vdupq_n_u32(0); 1])), v205);
										v220 = v230;
										break 'b43;
									} else {
										v220 = v205;
										break 'b43;
									}
								}
								v221 = bsl_r(v198, v220, v196);
								v73 = v221;
								break 'b10;
							} else {
								v73 = v196;
								break 'b10;
							}
						} else {
							v73 = v183;
							break 'b10;
						}
					} else {
						v73 = v111;
						break 'b10;
					}
				}
			} else {
				v73 = v82;
				break 'b10;
			}
		} else {
			v73 = v53;
			break 'b10;
		}
	}
	return v73;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e7037d5c4c42d65(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v36: u32;
	let mut v39: u32;
	v1 = k;
	v9 = add64(a0, splat64(324u64 as u64));
	v10 = lda_u32(v9, v1);
	v11 = lda_u32(v9, v1);
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v11, a1), splat(0u32 as u32))));
	(v17, v18) = (v1, 0u32);
	'l1: loop {
		v19 = any(&v17);
		if v19 {
			v22 = clt_r(splat(v18 as u32), v10);
			v23 = and_r(v17, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = add64(a0, cat_w(add_r(v15, splat(4u32.wrapping_mul(v18) as u32)), R([vdupq_n_u32(0); 1])));
					if ((v18 == 0u32)) {
						v36 = 4294967295u32;
						break 'b8;
					} else {
						v36 = 0u32;
						break 'b8;
					}
				}
				sta_u32(v30, v23, splat(v36 as u32));
				if v24 {
					v39 = v18.wrapping_add(1u32);
					(v17, v18) = (v23, v39);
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

/// `wv_key_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e9cef0f8b145824(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v31: R<1>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, 0u32, v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(splat(v25 as u32), a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, splat64((((v25 as u64)).wrapping_mul(8u64)) as u64)), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<1, 2>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<1, 2>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v55 = v25.wrapping_add(1u32);
								(v24, v25, v26) = (v35, v55, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i80d4faece0369b16(cx, fp.wrapping_add(0), v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `sk_label_grow`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ed47af462e918dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
										continue 'l7;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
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
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i6b43fc5b32940f21(cx, fp.wrapping_add(2048), v4, a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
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

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f2b6781d6e6ec6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i020a3a000bdafbcf(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<1, 2>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5d9d3f2d5e239e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v137: u32;
	let mut v195: u32;
	let mut v185: u32;
	let mut v151: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v182: u32;
	let mut v187: u32;
	let mut v192: bool;
	let mut v183: u32;
	let mut v173: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v176: u32;
	let mut v224: u32;
	let mut v217: u32;
	let mut v230: u32;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(22528), v7);
	v60 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(22528), v7, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(22528), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v7, v104);
			v106 = bic_r(v7, v105);
			v107 = any(&v106);
			if v107 {
				v110 = cne_r(v97, splat(0u32 as u32));
				v111 = and_r(v106, v110);
				v112 = orr_r(v105, v111);
				v113 = bic_r(v106, v112);
				v114 = any(&v113);
				if v114 {
					'b16: {
						v118 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = i3da52405010071fc(cx, fp.wrapping_add(22528), v113, v57, v118);
						v121 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v122 = i3da52405010071fc(cx, fp.wrapping_add(22528), v113, v57, v121);
						v123 = (((v74 as u64)) as *const u32).read_unaligned();
						if v114 {
							v144 = v119.wrapping_add(320u64);
							v145 = (((v144 as u64)) as *const u32).read_unaligned();
							if ((0u32 < v145)) {
								(v126, v127, v128) = (0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v129 = v119.wrapping_add(324u64);
										v130 = (((v129 as u64)) as *const u32).read_unaligned();
										v137 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v130.wrapping_mul(v126).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v137.wrapping_shr(28u32 as u32) == 6u32)) {
											v151 = (((v129 as u64)) as *const u32).read_unaligned();
											v158 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v151.wrapping_mul(v126).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v159 = if32143b614476747(cx, fp.wrapping_add(22528), v113, v122, v158, v123);
											v163 = (((v122.wrapping_add(((v159.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v164 = v127.wrapping_add(1u32);
											if ((v163 > v128)) {
												(v168, v169) = (v164, v163);
												break 'b27;
											} else {
												(v168, v169) = (v164, v128);
												break 'b27;
											}
										} else {
											(v168, v169) = (v127, v128);
											break 'b27;
										}
									}
									if v114 {
										v173 = v126.wrapping_add(1u32);
										if v114 {
											v176 = (((v144 as u64)) as *const u32).read_unaligned();
											if ((v173 < v176)) {
												(v126, v127, v128) = (v173, v168, v169);
												continue 'l17;
											} else {
												(v141, v142) = (v168, v169);
												break 'b16;
											}
										} else {
											(v141, v142) = (v168, v169);
											break 'b16;
										}
									} else {
										(v141, v142) = (v168, v169);
										break 'b16;
									}
								}
							} else {
								(v141, v142) = (0u32, 0u32);
								break 'b16;
							}
						} else {
							(v141, v142) = (0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v114 {
							v195 = 2u32.wrapping_mul(v141);
							if ((16u32 < v195)) {
								v182 = 16u32;
								'l28: loop {
									v183 = v182.wrapping_mul(2u32);
									if v114 {
										if ((v183 < v195)) {
											v182 = v183;
											continue 'l28;
										} else {
											v185 = v183;
											break 'b24;
										}
									} else {
										v185 = v183;
										break 'b24;
									}
								}
							} else {
								v185 = 16u32;
								break 'b24;
							}
						} else {
							v185 = 16u32;
							break 'b24;
						}
					}
					v187 = 384u32.wrapping_add(16u32.wrapping_mul(v185));
					v192 = i420471b791297785(cx, fp.wrapping_add(22528), v113, v82, 4u32, ((v187.wrapping_add(8u32.wrapping_mul(v142).wrapping_mul(v185)) as u64)));
					if ((!v192)) {
						return ;
					} else {
						if v114 {
							v209 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = i3da52405010071fc(cx, fp.wrapping_add(22528), v113, v57, v209);
							(((v210.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v185);
							(((v210.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v142);
							if v114 {
								v224 = 4u32.wrapping_mul(v185);
								if ((0u32 < v224)) {
									v217 = 0u32;
									'l47: loop {
										(((v210.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v217)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v114 {
											v230 = v217.wrapping_add(1u32);
											if v114 {
												if ((v230 < v224)) {
													v217 = v230;
													continue 'l47;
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

/// `wv_claimant`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f62ca85c6d0cf14(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v51: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v59: u32;
	let mut v61: bool;
	let mut v64: bool;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v51 = 4294967295u32;
			break 'b3;
		} else {
			v34 = i4340669c4a25ad1d(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v51 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v38 = (((v21 as u64)) as *const u32).read_unaligned();
					v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v46 = if32143b614476747(cx, fp.wrapping_add(10752), v1, a1, v45, a9);
					v47 = idc6efa43e6681cd7(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9, a10);
					v48 = i164d26026a9f1b0e(cx, fp.wrapping_add(10752), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
					v49 = (v48 != 4294967295u32);
					if v49 {
						v59 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v48).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v61 = (v59 == a8.wrapping_add(1u32));
						v64 = v61;
						break 'b8;
					} else {
						v64 = v49;
						break 'b8;
					}
				}
				if v64 {
					v51 = v48;
					break 'b3;
				} else {
					v51 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v51;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f69abe14cc27761(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let mut v0: R<1>;
	let mut v43: u64;
	v0 = k;
	v43 = (fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7d24e8848487b3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
								v142 = i650936778820355d(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `consolidate_stats_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7f40a3d0d1f151(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(55808), v6);
	v55 = (fp as u64).wrapping_add(72704);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i1589d6829c219f01(cx, fp.wrapping_add(55808), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i31c96e1c255d59d3(cx, fp.wrapping_add(55808), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			icb147acc183b4abf(cx, fp.wrapping_add(55808), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(75776), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(75776), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i3da52405010071fc(cx, fp.wrapping_add(55808), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			id73a473afb4cb312(cx, fp.wrapping_add(55808), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(58880), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(58880), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i3da52405010071fc(cx, fp.wrapping_add(55808), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i3da52405010071fc(cx, fp.wrapping_add(55808), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			ia9d46fb9902e031a(cx, fp.wrapping_add(55808), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(81920), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(81920), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			v154 = fla((fp as u64).wrapping_add(45824), 288);
			i4b81f8d35cd89f83(cx, fp.wrapping_add(55808), v6, v121, splat64(v139 as u64));
			v156 = fla((fp as u64).wrapping_add(80896), 288);
			cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(80896), &v6, 288);
			id24b985d2991787e(cx, fp.wrapping_add(55808), v6, splat64(v139 as u64), v140, v154, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fbf4fccf61dfe87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fdf608205c36f88(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v12: bool;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v30: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v12 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u32).read_unaligned();
		if v12 {
			v30 = a2;
			break 'b3;
		} else {
			v22 = v14.wrapping_sub(v16);
			v24 = clt_r(a2, splat(v22 as u32));
			v25 = and_r(v0, v24);
			v26 = add_r(splat(v16 as u32), a2);
			v27 = bic_r(v0, v25);
			v28 = any(&v27);
			if v28 {
				v32 = sub_r(a2, splat(v22 as u32));
				(v35, v36, v37, v38, v39, v40) = (v27, splat(v18 as u32), splat(v7 as u32), v32, v26, v25);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v19 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla((fp as u64).wrapping_add(6912), 80);
									v55 = fla((fp as u64).wrapping_add(9472), 80);
									i835d92126de305a2(cx, fp.wrapping_add(13312), v50, a0, v36);
									v57 = fla((fp as u64).wrapping_add(22016), 80);
									cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v50, 80);
									cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v50, 80);
									v61 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v62 = bsl_r(v50, v61, v37);
									v63 = i139457cbe751d7ee(cx, fp.wrapping_add(13312), v50, v54);
									v65 = clt_r(v38, v63);
									v66 = and_r(v50, v65);
									v67 = any(&v66);
									if v67 {
										v70 = ica612cb901535735(cx, fp.wrapping_add(13312), v66, splat64(a0 as u64), v54, v38);
										v72 = clt_r(v70, splat(v16 as u32));
										v73 = bic_r(v66, v72);
										v75 = bsl_r(v66, bsl_r(v73, splat(4294967295u32 as u32), v70), v39);
										v76 = orr_r(v40, v66);
										(v79, v80) = (v76, v75);
										break 'b14;
									} else {
										(v79, v80) = (v40, v39);
										break 'b14;
									}
								}
								v81 = bic_r(v50, v79);
								v83 = bsl_r(v81, sub_r(v38, v63), v38);
								v84 = bsl_r(v81, v62, v36);
								(v35, v36, v37, v38, v39, v40) = (v81, v84, v62, v83, v80, v79);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v27, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v30 = v44;
					break 'b3;
				}
			} else {
				v30 = v26;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2019d1fb90eb6880(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i0a97b5dd1487c527(cx, fp.wrapping_add(62464), v2, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(62464), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(62464), v2, v26, v22);
		v29 = (fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = i3da52405010071fc(cx, fp.wrapping_add(62464), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(62464);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (fp as u64).wrapping_add(25600);
				i51982775fbd0472d(cx, fp.wrapping_add(62464), v2, v13);
				v48 = (fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (fp as u64).wrapping_add(32512);
				i51982775fbd0472d(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (fp as u64).wrapping_add(39424);
				i51982775fbd0472d(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (fp as u64).wrapping_add(46336);
				i2865a0af09e97875(cx, fp.wrapping_add(62464), v2, v13, v33);
				v75 = (fp as u64).wrapping_add(99840);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 480);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = i82a11ea577231726(cx, fp.wrapping_add(62464), v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2025a517edc23d0c(cx: Cx) {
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
	i89b466bdb9506695(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2032b3530aa5753e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: i32;
	let mut v31: R<1>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<1>;
	let mut v41: R<1>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = if6753f5de551142e(cx, fp.wrapping_add(4608), v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v1, a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2038aa69780055a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), [(v29.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

