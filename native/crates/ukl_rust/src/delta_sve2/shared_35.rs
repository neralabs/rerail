//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6a86653b81a9c3f0(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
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
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20992), v13);
	v70 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = ia215259217eebe44(cx, fp.wrapping_add(20992), v13, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = i6506bd37c82c5674(cx, fp.wrapping_add(20992), v13, v75);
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
							v130 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v129);
							v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v134 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v138 = v132.wrapping_add(128u32.wrapping_mul(v134.wrapping_mul(8u32).wrapping_add(0u32)));
							if v119 {
								v146 = 0u32;
								'l15: loop {
									v148 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v149 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v148);
									v150 = 4u32.wrapping_mul(v146);
									v153 = v149.wrapping_add(((344u32.wrapping_add(v150) as u64)));
									v154 = (((v128 as u64)) as *const u32).read_unaligned();
									v155 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v154);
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
						v164 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v163);
						v165 = (((v162 as u64)) as *const u32).read_unaligned();
						v166 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v165);
						v168 = (((v166.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v164, v168);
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
							v183 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v182);
							v185 = (((v183.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v187 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v191 = v185.wrapping_add(128u32.wrapping_mul(v187.wrapping_mul(8u32).wrapping_add(1u32)));
							if v119 {
								v199 = 0u32;
								'l26: loop {
									v201 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v202 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v201);
									v203 = 4u32.wrapping_mul(v199);
									v206 = v202.wrapping_add(((344u32.wrapping_add(v203) as u64)));
									v207 = (((v181 as u64)) as *const u32).read_unaligned();
									v208 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v207);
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
						v217 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v218);
						v221 = (((v219.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v217, v221);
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
							v236 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v235);
							v238 = (((v236.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v240 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v244 = v238.wrapping_add(128u32.wrapping_mul(v240.wrapping_mul(8u32).wrapping_add(2u32)));
							if v119 {
								v252 = 0u32;
								'l39: loop {
									v254 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v255 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v254);
									v256 = 4u32.wrapping_mul(v252);
									v259 = v255.wrapping_add(((344u32.wrapping_add(v256) as u64)));
									v260 = (((v234 as u64)) as *const u32).read_unaligned();
									v261 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v260);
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
						v270 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v269);
						v271 = (((v268 as u64)) as *const u32).read_unaligned();
						v272 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v271);
						v274 = (((v272.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v270, v274);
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
							v289 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v288);
							v291 = (((v289.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v293 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v297 = v291.wrapping_add(128u32.wrapping_mul(v293.wrapping_mul(8u32).wrapping_add(3u32)));
							if v119 {
								v305 = 0u32;
								'l52: loop {
									v307 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v307);
									v309 = 4u32.wrapping_mul(v305);
									v312 = v308.wrapping_add(((344u32.wrapping_add(v309) as u64)));
									v313 = (((v287 as u64)) as *const u32).read_unaligned();
									v314 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v313);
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
						v323 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v322);
						v324 = (((v321 as u64)) as *const u32).read_unaligned();
						v325 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v324);
						v327 = (((v325.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v323, v327);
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
							v342 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v341);
							v344 = (((v342.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v346 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v350 = v344.wrapping_add(128u32.wrapping_mul(v346.wrapping_mul(8u32).wrapping_add(4u32)));
							if v119 {
								v358 = 0u32;
								'l65: loop {
									v360 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v361 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v360);
									v362 = 4u32.wrapping_mul(v358);
									v365 = v361.wrapping_add(((344u32.wrapping_add(v362) as u64)));
									v366 = (((v340 as u64)) as *const u32).read_unaligned();
									v367 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v366);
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
						v376 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v375);
						v377 = (((v374 as u64)) as *const u32).read_unaligned();
						v378 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v377);
						v380 = (((v378.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v376, v380);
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
							v395 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v394);
							v397 = (((v395.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v399 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v403 = v397.wrapping_add(128u32.wrapping_mul(v399.wrapping_mul(8u32).wrapping_add(5u32)));
							if v119 {
								v411 = 0u32;
								'l78: loop {
									v413 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v414 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v413);
									v415 = 4u32.wrapping_mul(v411);
									v418 = v414.wrapping_add(((344u32.wrapping_add(v415) as u64)));
									v419 = (((v393 as u64)) as *const u32).read_unaligned();
									v420 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v419);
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
						v429 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v428);
						v430 = (((v427 as u64)) as *const u32).read_unaligned();
						v431 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v430);
						v433 = (((v431.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v429, v433);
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
							v448 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v447);
							v450 = (((v448.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v452 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v456 = v450.wrapping_add(128u32.wrapping_mul(v452.wrapping_mul(8u32).wrapping_add(6u32)));
							if v119 {
								v464 = 0u32;
								'l91: loop {
									v466 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v467 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v466);
									v468 = 4u32.wrapping_mul(v464);
									v471 = v467.wrapping_add(((344u32.wrapping_add(v468) as u64)));
									v472 = (((v446 as u64)) as *const u32).read_unaligned();
									v473 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v472);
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
						v482 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v481);
						v483 = (((v480 as u64)) as *const u32).read_unaligned();
						v484 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v483);
						v486 = (((v484.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v482, v486);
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
						v501 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v500);
						v503 = (((v501.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v505 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v509 = v503.wrapping_add(128u32.wrapping_mul(v505.wrapping_mul(8u32).wrapping_add(7u32)));
						if v119 {
							v512 = 0u32;
							'l103: loop {
								v514 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v515 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v514);
								v516 = 4u32.wrapping_mul(v512);
								v519 = v515.wrapping_add(((344u32.wrapping_add(v516) as u64)));
								v520 = (((v499 as u64)) as *const u32).read_unaligned();
								v521 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v520);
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
					v530 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v118, v67, v529);
					v531 = (((v528 as u64)) as *const u32).read_unaligned();
					v532 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v118, v74, v531);
					v534 = (((v532.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v118, v530, v534);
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

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ae7865b0fe9c5fe(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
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
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = if4d177b29973b08b(cx, fp.wrapping_add(8704), v4, a0, v19);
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

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b1d25589991847e(cx: Cx) {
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
	ia5de568eba29d26f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cache_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b299c3f242bb8cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i5a21bc2a2b96d634(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = ife86d45e0a0732ad(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `po_kind`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b406b661e3d6b5c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	v0 = k;
	v5 = lda_u64(a1, v0);
	v6 = add64(a1, splat64(72u64 as u64));
	v7 = lda_u64(a1, v0);
	v8 = i21558bbe6d4d75ad(cx, fp.wrapping_add(11776), v0, a0, v7, v6, a2);
	v9 = i060c71cb3b38f618(cx, fp.wrapping_add(11776), v0, a0, v5, v6, v8);
	return v9;
}

/// `enc_raw`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b5b2773b1cd2a80(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v172 = fla((fp as u64).wrapping_add(0), 4);
		v173 = (fp as u64).wrapping_add(0);
		v174 = a1.wrapping_sub(v173);
		v175 = add64(v172, splat64(v174 as u64));
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v30 = add_r(v29, a2);
			v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v33 = i773cc761e5a0cbbf(cx, fp.wrapping_add(13312), v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(v175, splat64(384u64 as u64));
					v51 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v73 = i9ad522aaee75f25e(cx, fp.wrapping_add(13312), v44, v71, v72);
					v74 = i773cc761e5a0cbbf(cx, fp.wrapping_add(13312), v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b67b32eb6b8bdc8(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	icaa1a21a27a549fb(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `choice_const`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b6ba8943de18d04(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: i64) {
	let mut v3: R<2>;
	let mut v17: u64;
	v3 = k;
	v17 = (fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b917f4e7a6c4d23(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	ie53d3025947d15ff(cx, fp.wrapping_add(26624), v3, a0, a1, a2, true);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ieb18acef1b9e67bd(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = i7e778346a79e589a(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `text_utf8`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6ba19ce53bffab13(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `probe_cmp`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6bcecfb04f07675d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: i32;
	let mut v31: R<2>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<2>;
	let mut v41: R<2>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = ia441a663eb7900e7(cx, fp.wrapping_add(4608), v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = ia48e139383c72acc(cx, fp.wrapping_add(4608), v1, a0, v17);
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

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6bda93bae06b84d5(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i7e282d258a0cd579(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c04d720798548a4(cx: Cx) {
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
	if7e78e64b1f3417f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c065f924cce728f(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i9712fb20aea336ae(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c1a22091d719e55(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<2>;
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
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v1, a0, ((v57 as u32)));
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
	ie9c0ea6dceb6574a(cx, fp.wrapping_add(36864), v1, v74, v51, v60.wrapping_add(40u64));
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

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c38f57c0dfe1585(cx: Cx) {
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
	i9e84f2139073030e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c96377b27888cee(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c9d1c9865652d8a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i85e04518d080bba0(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `names_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6cabf219c186f276(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v14 = ie1893b1eb6ea903c(cx, fp.wrapping_add(6656), v1, a0, a1);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = lda_u64(a0, v1);
		stj_u64(v1, v19, |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = add64(a0, splat64(8u64 as u64));
		v23 = lda_u64(v22, v1);
		v24 = add64(a0, splat64(40u64 as u64));
		v25 = lda_u64(v22, v1);
		v26 = i5917ee1c462ec034(cx, fp.wrapping_add(8192), v1, v23, v24, v25, a1);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = lda_u64(v22, v1);
		v30 = lda_u64(v22, v1);
		v31 = i0fe4212da286afd3(cx, fp.wrapping_add(8192), v1, v29, v24, v30, a1);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = ie1893b1eb6ea903c(cx, fp.wrapping_add(7680), v53, a0, a1);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = lda_u64(v22, v71);
							v79 = lda_u64(v22, v71);
							v80 = i9a2b0a774d236a4a(cx, fp.wrapping_add(6656), v71, v78, v24, v79, a1);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = i1db5aa9d53c6bfcd(cx, fp.wrapping_add(5632), v1, a0, a1, add64(v16, splat64(24u64 as u64)));
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d7f5aa4791cce27(cx: Cx) {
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
	i1713b09ff91b2f6f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6da17706253af1bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v54: bool;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v65: bool;
	let mut v57: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v63: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u32;
	let mut v71: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v95: bool;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v93: bool;
	'b3: {
		v6 = k;
		v17 = (fp as u64).wrapping_add(7424);
		v18 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(40448), v6, a0, a1, a2, true);
		v20 = (fp as u64).wrapping_add(60416);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		v24 = (((v18.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v25 = (fp as u64).wrapping_add(21248);
		v26 = a1.wrapping_add(4u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v28 = if4d177b29973b08b(cx, fp.wrapping_add(40448), v6, a0, v27);
		v29 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(40448), v6, v28, v24);
		v31 = (fp as u64).wrapping_add(43520);
		core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		core::ptr::copy((v29 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v35 = (((v29.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v36 = (((v26 as u64)) as *const u32).read_unaligned();
		v37 = if4d177b29973b08b(cx, fp.wrapping_add(40448), v6, a0, v36);
		v38 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
		v40 = (((v38 as u64)) as *const u64).read_unaligned();
		v42 = (((v40.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 0u32)) {
			v54 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v47 = (((v38 as u64)) as *const u64).read_unaligned();
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v50 = v35.wrapping_add(24u64);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				if ((v51 >= v49)) {
					v65 = false;
					break 'b6;
				} else {
					v57 = 16u32.wrapping_mul(v51);
					(((v50 as u64)) as *mut u32).write_unaligned(v57);
					v59 = v35.wrapping_add(28u64);
					v60 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v59 as u64)) as *mut u32).write_unaligned(((v60 ^ 1u32)));
					v63 = (v57 < v49);
					v65 = v63;
					break 'b6;
				}
			}
			'b9: {
				v66 = (fp as u64).wrapping_add(26112);
				ibe55576298da7a80(cx, fp.wrapping_add(40448), v6, v17);
				v68 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 216);
				v70 = (((v66 as u64)) as *const u32).read_unaligned();
				v71 = (fp as u64).wrapping_add(33024);
				ibe55576298da7a80(cx, fp.wrapping_add(40448), v6, v17);
				core::ptr::copy((v68 as u64) as *const u8, (v71 as u64) as *mut u8, 216);
				v75 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v76 = v70.wrapping_add(v75);
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v78 = (((v38 as u64)) as *const u64).read_unaligned();
				v80 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v81 = v76.wrapping_mul(v80);
				v82 = v35.wrapping_add(32u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				if ((v83 >= v81)) {
					v95 = false;
					break 'b9;
				} else {
					v87 = 16u32.wrapping_mul(v83);
					(((v82 as u64)) as *mut u32).write_unaligned(v87);
					v89 = v35.wrapping_add(36u64);
					v90 = (((v89 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(((v90 ^ 1u32)));
					v93 = (v87 < v81);
					v95 = v93;
					break 'b9;
				}
			}
			if v65 {
				v54 = v65;
				break 'b3;
			} else {
				v54 = v95;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6db29143cbf533b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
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
		ie53d3025947d15ff(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v25);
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

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6dc481f388c9b8f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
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
		ie53d3025947d15ff(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v25);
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

/// `order_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e3a9af99d830be6(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v152: bool;
	let mut v153: R<2>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: bool;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v168: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v62, v68);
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
					(v83, v84) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v90 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v62, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v62, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v62, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v136 = bic_r(v62, v113);
							if v115 {
								v141 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v147 = (fp as u64).wrapping_add(32512);
								ia6e8f67f0443ae83(cx, fp.wrapping_add(37888), v114, v145, v141, v144);
								v149 = (fp as u64).wrapping_add(52224);
								core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 144);
								v152 = ((((v147.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v153 = bsl_r(v114, splat(if v152 { u32::MAX } else { 0 }), v84);
								v155 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v156 = if4d177b29973b08b(cx, fp.wrapping_add(37888), v114, v145, v155);
								v157 = v152;
								if v157 {
									(v160, v161) = (0u32, v153);
									break 'b27;
								} else {
									(v160, v161) = (1u32, v153);
									break 'b27;
								}
							} else {
								(v160, v161) = (v45, v84);
								break 'b27;
							}
						}
						v163 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v160 as u32)))[first(&v62) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v62, v91, v163);
						if v63 {
							v168 = v83.wrapping_add(1u32);
							if v63 {
								if ((v168 < v48)) {
									(v83, v84) = (v168, v161);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `own_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e3e7fa204140f76(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v3: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	'b3: {
		v3 = k;
		v20 = add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64));
		v22 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v3);
		v23 = lo::<2, 4>(v22);
		v25 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v26 = fla((fp as u64).wrapping_add(15104), 64);
		v27 = (l64(a1)[first(&v3) & 7] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			id9db68f59a71ab43(cx, fp.wrapping_add(25600), v3, a1, v25);
			v34 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			i22d96c7c8f2830dc(cx, fp.wrapping_add(25600), v3, v27, v25);
			v38 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v42 = ld_u32(((fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	v44 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v46 = lda_u32_o(add64(v44, splat64(12u64 as u64)), v3);
	v47 = cne_r(v46, splat(0u32 as u32));
	v48 = fla((fp as u64).wrapping_add(7168), 248);
	v49 = add64(v48, splat64(32u64 as u64));
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v51 = fla((fp as u64).wrapping_add(17408), 248);
	cpy(at((fp as u64).wrapping_add(17408).wrapping_add(32u64), iota(0), 248), at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), &v3, 216);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u64(v3, v20, |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v23, |j| (((fp as u64).wrapping_add(17408).wrapping_add(16u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v42, |j| (((fp as u64).wrapping_add(17408).wrapping_add(20u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u8(v3, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(17408).wrapping_add(24u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	return ;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6e4a2755a0fe8b3f(cx: Cx) {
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
	icc844c45a4d3e251(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

