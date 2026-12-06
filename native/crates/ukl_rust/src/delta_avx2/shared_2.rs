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
pub(super) unsafe fn i0498c0c607e15e10(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
							v130 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v129);
							v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v134 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v138 = v132.wrapping_add(128u32.wrapping_mul(v134.wrapping_mul(8u32).wrapping_add(0u32)));
							if v119 {
								v146 = 0u32;
								'l15: loop {
									v148 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v149 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v148);
									v150 = 4u32.wrapping_mul(v146);
									v153 = v149.wrapping_add(((344u32.wrapping_add(v150) as u64)));
									v154 = (((v128 as u64)) as *const u32).read_unaligned();
									v155 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v154);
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
						v164 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v163);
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
							v183 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v182);
							v185 = (((v183.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v187 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v191 = v185.wrapping_add(128u32.wrapping_mul(v187.wrapping_mul(8u32).wrapping_add(1u32)));
							if v119 {
								v199 = 0u32;
								'l26: loop {
									v201 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v202 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v201);
									v203 = 4u32.wrapping_mul(v199);
									v206 = v202.wrapping_add(((344u32.wrapping_add(v203) as u64)));
									v207 = (((v181 as u64)) as *const u32).read_unaligned();
									v208 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v207);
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
						v217 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v216);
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
							v236 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v235);
							v238 = (((v236.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v240 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v244 = v238.wrapping_add(128u32.wrapping_mul(v240.wrapping_mul(8u32).wrapping_add(2u32)));
							if v119 {
								v252 = 0u32;
								'l39: loop {
									v254 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v255 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v254);
									v256 = 4u32.wrapping_mul(v252);
									v259 = v255.wrapping_add(((344u32.wrapping_add(v256) as u64)));
									v260 = (((v234 as u64)) as *const u32).read_unaligned();
									v261 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v260);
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
						v270 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v269);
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
							v289 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v288);
							v291 = (((v289.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v293 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v297 = v291.wrapping_add(128u32.wrapping_mul(v293.wrapping_mul(8u32).wrapping_add(3u32)));
							if v119 {
								v305 = 0u32;
								'l52: loop {
									v307 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v307);
									v309 = 4u32.wrapping_mul(v305);
									v312 = v308.wrapping_add(((344u32.wrapping_add(v309) as u64)));
									v313 = (((v287 as u64)) as *const u32).read_unaligned();
									v314 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v313);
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
						v323 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v322);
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
							v342 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v341);
							v344 = (((v342.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v346 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v350 = v344.wrapping_add(128u32.wrapping_mul(v346.wrapping_mul(8u32).wrapping_add(4u32)));
							if v119 {
								v358 = 0u32;
								'l65: loop {
									v360 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v361 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v360);
									v362 = 4u32.wrapping_mul(v358);
									v365 = v361.wrapping_add(((344u32.wrapping_add(v362) as u64)));
									v366 = (((v340 as u64)) as *const u32).read_unaligned();
									v367 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v366);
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
						v376 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v375);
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
							v395 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v394);
							v397 = (((v395.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v399 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v403 = v397.wrapping_add(128u32.wrapping_mul(v399.wrapping_mul(8u32).wrapping_add(5u32)));
							if v119 {
								v411 = 0u32;
								'l78: loop {
									v413 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v414 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v413);
									v415 = 4u32.wrapping_mul(v411);
									v418 = v414.wrapping_add(((344u32.wrapping_add(v415) as u64)));
									v419 = (((v393 as u64)) as *const u32).read_unaligned();
									v420 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v419);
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
						v429 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v428);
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
							v448 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v447);
							v450 = (((v448.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v452 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v456 = v450.wrapping_add(128u32.wrapping_mul(v452.wrapping_mul(8u32).wrapping_add(6u32)));
							if v119 {
								v464 = 0u32;
								'l91: loop {
									v466 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v467 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v466);
									v468 = 4u32.wrapping_mul(v464);
									v471 = v467.wrapping_add(((344u32.wrapping_add(v468) as u64)));
									v472 = (((v446 as u64)) as *const u32).read_unaligned();
									v473 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v472);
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
						v482 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v481);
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
						v501 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v500);
						v503 = (((v501.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v505 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v509 = v503.wrapping_add(128u32.wrapping_mul(v505.wrapping_mul(8u32).wrapping_add(7u32)));
						if v119 {
							v512 = 0u32;
							'l103: loop {
								v514 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v515 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v514);
								v516 = 4u32.wrapping_mul(v512);
								v519 = v515.wrapping_add(((344u32.wrapping_add(v516) as u64)));
								v520 = (((v499 as u64)) as *const u32).read_unaligned();
								v521 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v520);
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
					v530 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v118, v67, v529);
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

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04c34db089ef8fd6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i050adff3dac88a21(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
		i7031be93a97dc2ea(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i66e97e4abdc83e73(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i66e97e4abdc83e73(cx, fp.wrapping_add(26112), v2, a0, v25);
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

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05133d68c87c0c7b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v95: bool;
	let mut v86: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i4779da3d6f952a06(cx, fp.wrapping_add(34816), v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = iadb44487dcdbb175(cx, fp.wrapping_add(33280), v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = ia159b13efcc5ed9d(cx, fp.wrapping_add(33280), v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((fp as u64).wrapping_add(8448), 368);
				v54 = fla((fp as u64).wrapping_add(20224), 368);
				i6478fa3e6437ff89(cx, fp.wrapping_add(33280), v50, a0, v22, v20, a2, v24);
				v56 = fla((fp as u64).wrapping_add(52224), 368);
				cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(52224), &v50, 368);
				cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20224), &v50, 368);
				v59 = i4275b09f1e4bbbbe(cx, fp.wrapping_add(33280), v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											'b21: {
												v95 = (v82 < v24);
												if v95 {
													v98 = bsl_r(v81, v83, splat(if v95 { u32::MAX } else { 0 }));
													v101 = v98;
													break 'b21;
												} else {
													v101 = splat(if v95 { u32::MAX } else { 0 });
													break 'b21;
												}
											}
											v102 = v101;
											v103 = and_r(v81, v102);
											v104 = any(&v103);
											if v104 {
												v107 = i8c31abe23b302fd0(cx, fp.wrapping_add(33280), v103, add64(v53, splat64(184u64 as u64)), v63, splat(v82 as u32));
												v108 = ie250cbed1a946b99(cx, fp.wrapping_add(33280), v103, v20, a2, v82);
												v110 = bsl_r(v103, eq64(v107, v108), v83);
												v111 = bic_r(v103, v64);
												v112 = any(&v111);
												if v112 {
													v115 = v82.wrapping_add(1u32);
													(v81, v82, v83) = (v111, v115, v110);
													continue 'l15;
												} else {
													v86 = v110;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v118 = i4275b09f1e4bbbbe(cx, fp.wrapping_add(33280), v92, v53);
										(v62, v63, v64, v65) = (v92, v118, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i051dd2357f05f43a(cx: Cx) {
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
	i1a2dff14efd184d6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i057d7157a9e1bfe4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		i7031be93a97dc2ea(cx, fp.wrapping_add(39936), v2, a0, a1, a2, true);
		v14 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i66e97e4abdc83e73(cx, fp.wrapping_add(39936), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(39936), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = i66e97e4abdc83e73(cx, fp.wrapping_add(39936), v2, a0, v30);
		v32 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (fp as u64).wrapping_add(25600);
			i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v11);
			v55 = (fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (fp as u64).wrapping_add(32512);
			i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `po_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05dfba6d3dcf976d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v39: u64;
	let mut v8: R<2>;
	let mut v40: u64;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v7 = fla((fp as u64).wrapping_add(9216), 4);
		v39 = (fp as u64).wrapping_add(9216);
		v8 = fla((fp as u64).wrapping_add(9472), 4);
		v40 = (fp as u64).wrapping_add(9472);
		v9 = i1ac93c1b2e9483d4(cx, fp.wrapping_add(10752), v1, a0, a1, splat(a2 as u32), v39, v40);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r))));
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(8 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = ib03b4169c35ebd31(cx, fp.wrapping_add(10752), v26, a0, v23, 0u64, 0u32);
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061316d634fdf45d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v33: u64;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<1, 2>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i0824e91c531cd1cd(cx, fp.wrapping_add(9216), v28, a0, a3, v36);
					v38 = i0824e91c531cd1cd(cx, fp.wrapping_add(9216), v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i064132091a4df6d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v59: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((fp as u64).wrapping_add(1792), 4);
		v59 = (fp as u64).wrapping_add(1792);
		v15 = i211924a6b0f1fa16(cx, fp.wrapping_add(3072), v0, a0, a5, v59, a6);
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u64(add64(a0, splat64(176u64 as u64)), v19);
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			i844e8279e65f8141(cx, fp.wrapping_add(3072), v19, a1, 1u32, v23, v24, v25, splat64(v26 as u64), a4, v27);
			v29 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v31 = lda_u64(add64(a0, splat64(184u64 as u64)), v19);
			v33 = iae4991df8c978d15(cx, fp.wrapping_add(3072), v19, a0, a1, a2, a3, a5, v29, eq64(a4, v31), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = if8caebb08d86f953(cx, fp.wrapping_add(3072), v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = if0f0057212a99f2f(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i066685b73e39e7e8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i9bccdd10436a75ea(cx, fp.wrapping_add(12288), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i067df48eef16ca5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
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
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0690ead83f286e06(cx: Cx) {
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
	if7d0bd48720023c5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06bb8dded5f05b8f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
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
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ide3ef94b772ad34e(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i623a474d608c4bad(cx, fp.wrapping_add(0), v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06bc7f4bb7316f40(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = i92b1a4b225c671dc(cx, fp.wrapping_add(4096), v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `phase_pscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06e6856eb740f2be(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v25: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v107: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v96: u32;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(splat(v21 as u32), v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(splat(v21 as u32), a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 1]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = fla((fp as u64).wrapping_add(4608), 8);
						v53 = fla((fp as u64).wrapping_add(4864), 8);
						i2ee68e75e51aa43e(cx, fp.wrapping_add(5632), v34, v51, a2, a3, a4);
						v55 = fla((fp as u64).wrapping_add(8704), 8);
						cpyb((fp as u64).wrapping_add(4864), (fp as u64).wrapping_add(8704), &v34, 8);
						cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(4864), &v34, 8);
						v58 = any(&v41);
						if v58 {
							'b14: {
								v62 = cne_r(v51, splat(0u32 as u32));
								v63 = and_r(v41, v62);
								v64 = any(&v63);
								if v64 {
									v72 = lda_u64(a0, v63);
									v74 = lda_u32(add64(a0, splat64(56u64 as u64)), v63);
									v75 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v72, cat_w(add_r(v74, mul_r(splat(4u32 as u32), add_r(v22, v75))), R([vdupq_n_u32(0); 1]))), v63, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v84 = lda_u64(a0, v41);
							v86 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v89 = add64(v84, cat_w(add_r(v86, v46), R([vdupq_n_u32(0); 1])));
							v90 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v89, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v67 = fla((fp as u64).wrapping_add(4612), 8);
					v68 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v70 = bsl_r(v34, add_r(v22, v68), v22);
					if v35 {
						v96 = v21.wrapping_add(a3);
						(v20, v21, v22) = (v34, v96, v70);
						continue 'l1;
					} else {
						v25 = v70;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v99 = lda_u64(a0, v29);
			v101 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32_o(add64(v99, cat_w(add_r(v101, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 1]))), v29, v18);
			v107 = lda_u64(a0, v29);
			sta_u32_o(add64(v107, splat64(20u64 as u64)), v29, v25);
			v111 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v112 = (v111 as u32);
			v113 = (words1(v25)[first(&v29) & 7] as u32);
			v114 = i89a2e853f32f7073(cx, fp.wrapping_add(5632), v29, a1, a5, 1u32, v112, v113);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06ec2926b6ea5dce(cx: Cx) {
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
	i09d1df1aaaa06cd2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_group_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f74a909eec2acb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a6), 1);
		v19 = cne_r(v18, splat(2u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a5), splat(0u32 as u32))));
			v32 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v21, v29), 1);
			v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v36 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), v32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v36), 1);
			v40 = add_r(v39, splat(20u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v40), 1);
			v45 = bsl_r(v21, ceq_r(v43, splat(0u32 as u32)), v19);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v19;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = and_r(v2, v49);
		v51 = bic_r(v2, v50);
		v52 = any(&v51);
		if v52 {
			v54 = fla((fp as u64).wrapping_add(8704), 4);
			{ let p = ((fp as u64).wrapping_add(8704)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v56 = fla((fp as u64).wrapping_add(8960), 4);
			{ let p = ((fp as u64).wrapping_add(8960)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v58 = fla((fp as u64).wrapping_add(27904), 288);
			i852177f66d222ca2(cx, fp.wrapping_add(46592), v51, a0, a1, a2, a4, a5, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v60 = fla((fp as u64).wrapping_add(66048), 288);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66048), &v51, 288);
			v62 = fla((fp as u64).wrapping_add(37376), 288);
			cpyb((fp as u64).wrapping_add(37376), (fp as u64).wrapping_add(27904), &v51, 288);
			v64 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(37376), &v51, 288);
			v66 = i44f472ea15f8c04b(cx, fp.wrapping_add(19456), v51, v64, a6, v54, v56);
			v67 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8960)) as *const u32).add(8 * r))));
			v69 = cne_r(v66, splat(4294967295u32 as u32));
			v70 = and_r(v51, v69);
			v71 = bic_r(v51, v69);
			v72 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8704)) as *const u32).add(8 * r))));
			v75 = bsl_r(v51, add_r(v67, bsl_r(v71, splat(0u32 as u32), v72)), splat(0u32 as u32));
			v78 = v75;
			break 'b6;
		} else {
			v78 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v78;
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0709ede7f94b5ef8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v280: u64;
	let mut v104: R<2>;
	let mut v281: u64;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v282: u64;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v208: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v253: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<1>;
	let mut v262: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v271: R<1>;
	let mut v278: R<1>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v27 = (l64(a0)[first(&v5) & 7] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v5, v29);
		v31 = (l64(a1)[first(&v5) & 7] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = add64(a0, splat64(180u64 as u64));
				v39 = lda_u32(v38, v5);
				v40 = i04206014f8d441b1(cx, fp.wrapping_add(30208), v5, a0, v39, a6);
				v41 = fla((fp as u64).wrapping_add(26880), 80);
				v42 = any(&v30);
				if v42 {
					icd2307a64da2c4b5(cx, fp.wrapping_add(30208), v5, a0, v40);
					v49 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b6;
				} else {
					id0c556777846919c(cx, fp.wrapping_add(30208), v5, v27, v40);
					v53 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b6;
				}
			}
			'b9: {
				v56 = i8c31abe23b302fd0(cx, fp.wrapping_add(30208), v5, v41, a6, splat(2u32 as u32));
				v57 = lda_u32(v38, v5);
				v58 = i04206014f8d441b1(cx, fp.wrapping_add(30208), v5, a0, v57, a6);
				if v42 {
					icd2307a64da2c4b5(cx, fp.wrapping_add(30208), v5, a0, v58);
					v61 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b9;
				} else {
					id0c556777846919c(cx, fp.wrapping_add(30208), v5, v27, v58);
					v65 = fla((fp as u64).wrapping_add(38912), 80);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
					break 'b9;
				}
			}
			'b12: {
				v68 = i8c31abe23b302fd0(cx, fp.wrapping_add(30208), v5, v41, a6, splat(3u32 as u32));
				v69 = lda_u32(v38, v5);
				v70 = i04206014f8d441b1(cx, fp.wrapping_add(22528), v5, a0, v69, a6);
				v71 = fla((fp as u64).wrapping_add(19200), 80);
				if v42 {
					icd2307a64da2c4b5(cx, fp.wrapping_add(22528), v5, a0, v70);
					v74 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b12;
				} else {
					id0c556777846919c(cx, fp.wrapping_add(22528), v5, v27, v70);
					v78 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b12;
				}
			}
			'b15: {
				v81 = i8c31abe23b302fd0(cx, fp.wrapping_add(22528), v5, v71, a6, splat(4u32 as u32));
				v82 = lda_u32(v38, v5);
				v83 = i04206014f8d441b1(cx, fp.wrapping_add(22528), v5, a0, v82, a6);
				if v42 {
					icd2307a64da2c4b5(cx, fp.wrapping_add(22528), v5, a0, v83);
					v86 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b15;
				} else {
					id0c556777846919c(cx, fp.wrapping_add(22528), v5, v27, v83);
					v90 = fla((fp as u64).wrapping_add(31232), 80);
					cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
					break 'b15;
				}
			}
			'b20: {
				v93 = i8c31abe23b302fd0(cx, fp.wrapping_add(22528), v5, v71, a6, splat(5u32 as u32));
				v95 = lda_u32(add64(a1, splat64(440u64 as u64)), v5);
				v98 = eq64(v81, cat_w(v95, R([vdupq_n_u32(0); 1])));
				v99 = and_r(v5, v98);
				v100 = any(&v99);
				if v100 {
					v102 = i3c6d42cf32740fab(cx, fp.wrapping_add(12800), v99, a0, a4, a5, v56, v68);
					v103 = fla((fp as u64).wrapping_add(10496), 4);
					v280 = (fp as u64).wrapping_add(10496);
					v104 = fla((fp as u64).wrapping_add(10752), 4);
					v281 = (fp as u64).wrapping_add(10752);
					v105 = i6fdbb8a0fd712fed(cx, fp.wrapping_add(12800), v99, a0, a1, a2, a3, a4, a5, a6, v102, v280, v281);
					v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
					v108 = and_r(v99, v107);
					v109 = bic_r(v99, v108);
					v110 = any(&v109);
					if v110 {
						v118 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r))));
						v119 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
						v120 = fla((fp as u64).wrapping_add(11008), 4);
						v282 = (fp as u64).wrapping_add(11008);
						v121 = ic76389e635fd37db(cx, fp.wrapping_add(12800), v109, a1, v93, v102, v118, v119, v282);
						v123 = bsl_r(v109, cne_r(v121, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
						v124 = orr_r(v108, v109);
						(v113, v114) = (v124, v123);
						break 'b20;
					} else {
						(v113, v114) = (v108, splat(if false { u32::MAX } else { 0 }));
						break 'b20;
					}
				} else {
					(v113, v114) = (v16, splat(if v22 { u32::MAX } else { 0 }));
					break 'b20;
				}
			}
			v115 = bic_r(v5, v113);
			v116 = any(&v115);
			if v116 {
				v127 = fla((fp as u64).wrapping_add(10752), 4);
				{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v115, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v129 = fla((fp as u64).wrapping_add(11008), 4);
				v130 = i3c6d42cf32740fab(cx, fp.wrapping_add(12800), v115, a0, a4, a5, v56, v68);
				{ let v = v130; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v115, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				(v134, v135, v136, v137, v138) = (v115, v114, v113, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l23: loop {
					'b28: {
						v139 = any(&v134);
						if v139 {
							v148 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
							v149 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r))));
							v151 = clt_r(v148, v149);
							v152 = and_r(v134, v151);
							v153 = any(&v152);
							if v153 {
								'b35: {
									v156 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
									v158 = i1b8128ec03b6e150(cx, fp.wrapping_add(12800), v152, a0, a4, a5, v56, v68, cat_w(v156, R([vdupq_n_u32(0); 1])));
									v160 = ceq_r(v158, splat(4294967295u32 as u32));
									v161 = and_r(v152, v160);
									v162 = bsl_r(v161, splat(if false { u32::MAX } else { 0 }), v135);
									v163 = orr_r(v136, v161);
									v164 = bic_r(v152, v163);
									v165 = any(&v164);
									if v165 {
										v168 = cat_w(v158, R([vdupq_n_u32(0); 1]));
										v169 = fla((fp as u64).wrapping_add(11520), 8);
										v170 = if1fc0f1a87b79ed9(cx, fp.wrapping_add(12800), v164, a0, a4, v168, v169);
										v172 = ceq_r(v170, splat(0u32 as u32));
										v173 = and_r(v164, v172);
										v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v162);
										v175 = orr_r(v163, v173);
										v176 = bic_r(v164, v175);
										v177 = any(&v176);
										if v177 {
											'b44: {
												v187 = ceq_r(v170, splat(1u32 as u32));
												v188 = v187;
												v189 = and_r(v176, v188);
												v190 = any(&v189);
												if v190 {
													v193 = ld64n((fp as u64).wrapping_add(11520) as u64);
													v194 = iab6aa1a725d3dd8d(cx, fp.wrapping_add(12800), v189, a1, a2, a3, v193);
													v196 = bsl_r(v189, ceq_r(v194, splat(4294967295u32 as u32)), v187);
													v199 = v196;
													break 'b44;
												} else {
													v199 = v187;
													break 'b44;
												}
											}
											v200 = v199;
											v201 = and_r(v176, v200);
											v202 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v137);
											v204 = ceq_r(v170, splat(6u32 as u32));
											v205 = and_r(v176, v204);
											v206 = bsl_r(v205, splat(if true { u32::MAX } else { 0 }), v138);
											(v180, v181, v182, v183) = (v175, v174, v202, v206);
											break 'b35;
										} else {
											(v180, v181, v182, v183) = (v175, v174, v137, v138);
											break 'b35;
										}
									} else {
										(v180, v181, v182, v183) = (v163, v162, v137, v138);
										break 'b35;
									}
								}
								v184 = bic_r(v152, v180);
								v185 = any(&v184);
								if v185 {
									v208 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
									{ let v = add_r(v208, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v184, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									(v134, v135, v136, v137, v138) = (v184, v181, v180, v182, v183);
									continue 'l23;
								} else {
									(v141, v142, v143, v144) = (v180, v182, v181, v183);
									break 'b28;
								}
							} else {
								(v141, v142, v143, v144) = (v136, v137, v135, v138);
								break 'b28;
							}
						} else {
							(v141, v142, v143, v144) = (v136, v137, v135, v138);
							break 'b28;
						}
					}
					v145 = bic_r(v115, v141);
					v146 = any(&v145);
					if v146 {
						v213 = v142;
						v214 = and_r(v145, v213);
						v215 = bsl_r(v214, splat(if false { u32::MAX } else { 0 }), v143);
						v216 = orr_r(v141, v214);
						v217 = bic_r(v145, v216);
						v218 = any(&v217);
						if v218 {
							v222 = lda_u32(add64(a1, splat64(436u64 as u64)), v217);
							v225 = eq64(v81, cat_w(v222, R([vdupq_n_u32(0); 1])));
							v226 = and_r(v217, v225);
							v228 = bsl_r(v226, ceq_r(v144, R([vdupq_n_u32(0); 1])), v215);
							v229 = orr_r(v216, v226);
							v230 = bic_r(v217, v229);
							v231 = any(&v230);
							if v231 {
								'b49: {
									v235 = lda_u32(add64(a1, splat64(432u64 as u64)), v230);
									v237 = eq64(v81, cat_w(v235, R([vdupq_n_u32(0); 1])));
									v238 = v237;
									v239 = bic_r(v230, v238);
									v240 = any(&v239);
									if v240 {
										'b52: {
											v243 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
											v244 = and_r(v144, v243);
											v246 = and_r(v244, ceq_r(a8, R([vdupq_n_u32(0); 1])));
											v247 = v246;
											v248 = bic_r(v239, v247);
											v249 = any(&v248);
											if v249 {
												'b55: {
													v255 = v243;
													v256 = and_r(v248, v255);
													v257 = any(&v256);
													if v257 {
														'b56: {
															v264 = eq64(v93, a9);
															v265 = v264;
															v266 = bic_r(v256, v265);
															v267 = any(&v266);
															if v267 {
																v273 = i1b79eeaa55a200f7(cx, fp.wrapping_add(12800), v266, a0, v93);
																v274 = bsl_r(v266, v273, v264);
																v277 = v274;
																break 'b56;
															} else {
																v277 = v264;
																break 'b56;
															}
														}
														v278 = bsl_r(v256, v277, v243);
														v270 = v278;
														break 'b55;
													} else {
														v270 = v243;
														break 'b55;
													}
												}
												v271 = bsl_r(v248, v270, v246);
												v260 = v271;
												break 'b52;
											} else {
												v260 = v246;
												break 'b52;
											}
										}
										v262 = bsl_r(v239, ceq_r(v260, R([vdupq_n_u32(0); 1])), v237);
										v252 = v262;
										break 'b49;
									} else {
										v252 = v237;
										break 'b49;
									}
								}
								v253 = bsl_r(v230, v252, v228);
								v46 = v253;
								break 'b5;
							} else {
								v46 = v228;
								break 'b5;
							}
						} else {
							v46 = v215;
							break 'b5;
						}
					} else {
						v46 = v143;
						break 'b5;
					}
				}
			} else {
				v46 = v114;
				break 'b5;
			}
		} else {
			v44 = i4d95e9531b808cf5(cx, fp.wrapping_add(0), v5, v27, v31, a2, a3, a4, a5, a6, a7, a8, a9);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070e756a08a12bc3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i9ea8f4583d9ae909(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07185a437035346b(cx: Cx) {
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
	i15a07f91d571c252(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0738a6a1fa8dffc5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = ife70212a860a9851(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = ib06a18e7092430ec(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i074cb042bee7056c(cx: Cx) {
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
	i5201dc33e08933e9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07cdf56e6d525aa2(cx: Cx) {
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
	i88f4316711ec710c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07dadab331e2c41a(cx: Cx) {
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
	i76af01f72d20c98a(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07e1feea40fd57a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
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
			v32 = id5f6239bb90403cb(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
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
						v55 = i989b229ce01fa065(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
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

