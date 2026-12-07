//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i553b2dd1185cfec4(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v123: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v147: u32;
	let mut v142: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v160: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v174: u32;
	let mut v200: u32;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v213: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u64;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v227: u32;
	let mut v253: u32;
	let mut v248: u32;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: u32;
	let mut v298: u32;
	let mut v280: u32;
	let mut v306: u32;
	let mut v301: u32;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v319: u32;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v328: u64;
	let mut v341: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v345: u32;
	let mut v347: u32;
	let mut v351: u32;
	let mut v333: u32;
	let mut v359: u32;
	let mut v354: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v372: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v381: u64;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: u32;
	let mut v404: u32;
	let mut v386: u32;
	let mut v412: u32;
	let mut v407: u32;
	let mut v414: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v425: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v447: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v451: u32;
	let mut v453: u32;
	let mut v457: u32;
	let mut v439: u32;
	let mut v465: u32;
	let mut v460: u32;
	let mut v467: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v472: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v487: u64;
	let mut v500: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v504: u32;
	let mut v506: u32;
	let mut v510: u32;
	let mut v492: u32;
	let mut v513: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v520: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v535: u64;
	let mut v540: u32;
	v13 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (fp as u64).wrapping_add(7936);
	v69 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20992), v13);
	v71 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	v75 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v76 = if762121b01fc084b(cx, fp.wrapping_add(20992), v13, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = id2ad57e00e046617(cx, fp.wrapping_add(20992), v13, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v66) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v97 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(16u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v13, v117);
			v119 = bic_r(v13, v118);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v122 = v87.wrapping_add(16u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v123.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v129 = v84.wrapping_add(52u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v130);
							v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v135 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v139 = v133.wrapping_add(128u32.wrapping_mul(v135.wrapping_mul(8u32).wrapping_add(0u32)));
							if v120 {
								v147 = 0u32;
								'l15: loop {
									v149 = (((v84.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v150 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v149);
									v151 = 4u32.wrapping_mul(v147);
									v154 = v150.wrapping_add(((344u32.wrapping_add(v151) as u64)));
									v155 = (((v129 as u64)) as *const u32).read_unaligned();
									v156 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v155);
									v160 = (((v156.wrapping_add(((v139.wrapping_add(v151) as u64))) as u64)) as *const u32).read_unaligned();
									(((v154 as u64)) as *mut u32).write_unaligned(v160);
									if v120 {
										v174 = v147.wrapping_add(1u32);
										if v120 {
											if ((v174 < 32u32)) {
												v147 = v174;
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
						v163 = v84.wrapping_add(20u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v164);
						v166 = (((v163 as u64)) as *const u32).read_unaligned();
						v167 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v166);
						v169 = (((v167.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v165, v169);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v142 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v142.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v182 = v84.wrapping_add(52u64);
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							v184 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v183);
							v186 = (((v184.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v188 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v192 = v186.wrapping_add(128u32.wrapping_mul(v188.wrapping_mul(8u32).wrapping_add(1u32)));
							if v120 {
								v200 = 0u32;
								'l26: loop {
									v202 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v203 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v202);
									v204 = 4u32.wrapping_mul(v200);
									v207 = v203.wrapping_add(((344u32.wrapping_add(v204) as u64)));
									v208 = (((v182 as u64)) as *const u32).read_unaligned();
									v209 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v208);
									v213 = (((v209.wrapping_add(((v192.wrapping_add(v204) as u64))) as u64)) as *const u32).read_unaligned();
									(((v207 as u64)) as *mut u32).write_unaligned(v213);
									if v120 {
										v227 = v200.wrapping_add(1u32);
										if v120 {
											if ((v227 < 32u32)) {
												v200 = v227;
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
						v216 = v84.wrapping_add(24u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v219);
						v222 = (((v220.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v218, v222);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v195 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v195.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v235 = v84.wrapping_add(52u64);
							v236 = (((v235 as u64)) as *const u32).read_unaligned();
							v237 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v236);
							v239 = (((v237.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v241 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v245 = v239.wrapping_add(128u32.wrapping_mul(v241.wrapping_mul(8u32).wrapping_add(2u32)));
							if v120 {
								v253 = 0u32;
								'l39: loop {
									v255 = (((v84.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v256 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v255);
									v257 = 4u32.wrapping_mul(v253);
									v260 = v256.wrapping_add(((344u32.wrapping_add(v257) as u64)));
									v261 = (((v235 as u64)) as *const u32).read_unaligned();
									v262 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v261);
									v266 = (((v262.wrapping_add(((v245.wrapping_add(v257) as u64))) as u64)) as *const u32).read_unaligned();
									(((v260 as u64)) as *mut u32).write_unaligned(v266);
									if v120 {
										v280 = v253.wrapping_add(1u32);
										if v120 {
											if ((v280 < 32u32)) {
												v253 = v280;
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
						v269 = v84.wrapping_add(28u64);
						v270 = (((v269 as u64)) as *const u32).read_unaligned();
						v271 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v270);
						v272 = (((v269 as u64)) as *const u32).read_unaligned();
						v273 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v272);
						v275 = (((v273.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v271, v275);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v248 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v248.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v288 = v84.wrapping_add(52u64);
							v289 = (((v288 as u64)) as *const u32).read_unaligned();
							v290 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v289);
							v292 = (((v290.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v294 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v298 = v292.wrapping_add(128u32.wrapping_mul(v294.wrapping_mul(8u32).wrapping_add(3u32)));
							if v120 {
								v306 = 0u32;
								'l52: loop {
									v308 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v308);
									v310 = 4u32.wrapping_mul(v306);
									v313 = v309.wrapping_add(((344u32.wrapping_add(v310) as u64)));
									v314 = (((v288 as u64)) as *const u32).read_unaligned();
									v315 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v314);
									v319 = (((v315.wrapping_add(((v298.wrapping_add(v310) as u64))) as u64)) as *const u32).read_unaligned();
									(((v313 as u64)) as *mut u32).write_unaligned(v319);
									if v120 {
										v333 = v306.wrapping_add(1u32);
										if v120 {
											if ((v333 < 32u32)) {
												v306 = v333;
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
						v322 = v84.wrapping_add(32u64);
						v323 = (((v322 as u64)) as *const u32).read_unaligned();
						v324 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v323);
						v325 = (((v322 as u64)) as *const u32).read_unaligned();
						v326 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v325);
						v328 = (((v326.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v324, v328);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v301 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v341 = v84.wrapping_add(52u64);
							v342 = (((v341 as u64)) as *const u32).read_unaligned();
							v343 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v342);
							v345 = (((v343.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v347 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v351 = v345.wrapping_add(128u32.wrapping_mul(v347.wrapping_mul(8u32).wrapping_add(4u32)));
							if v120 {
								v359 = 0u32;
								'l65: loop {
									v361 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v362 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v361);
									v363 = 4u32.wrapping_mul(v359);
									v366 = v362.wrapping_add(((344u32.wrapping_add(v363) as u64)));
									v367 = (((v341 as u64)) as *const u32).read_unaligned();
									v368 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v367);
									v372 = (((v368.wrapping_add(((v351.wrapping_add(v363) as u64))) as u64)) as *const u32).read_unaligned();
									(((v366 as u64)) as *mut u32).write_unaligned(v372);
									if v120 {
										v386 = v359.wrapping_add(1u32);
										if v120 {
											if ((v386 < 32u32)) {
												v359 = v386;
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
						v375 = v84.wrapping_add(36u64);
						v376 = (((v375 as u64)) as *const u32).read_unaligned();
						v377 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v376);
						v378 = (((v375 as u64)) as *const u32).read_unaligned();
						v379 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v378);
						v381 = (((v379.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v377, v381);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v354 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v354.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v394 = v84.wrapping_add(52u64);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v395);
							v398 = (((v396.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v400 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v404 = v398.wrapping_add(128u32.wrapping_mul(v400.wrapping_mul(8u32).wrapping_add(5u32)));
							if v120 {
								v412 = 0u32;
								'l78: loop {
									v414 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v415 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v414);
									v416 = 4u32.wrapping_mul(v412);
									v419 = v415.wrapping_add(((344u32.wrapping_add(v416) as u64)));
									v420 = (((v394 as u64)) as *const u32).read_unaligned();
									v421 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v420);
									v425 = (((v421.wrapping_add(((v404.wrapping_add(v416) as u64))) as u64)) as *const u32).read_unaligned();
									(((v419 as u64)) as *mut u32).write_unaligned(v425);
									if v120 {
										v439 = v412.wrapping_add(1u32);
										if v120 {
											if ((v439 < 32u32)) {
												v412 = v439;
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
						v428 = v84.wrapping_add(40u64);
						v429 = (((v428 as u64)) as *const u32).read_unaligned();
						v430 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v429);
						v431 = (((v428 as u64)) as *const u32).read_unaligned();
						v432 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v430, v434);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v407 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v407.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v447 = v84.wrapping_add(52u64);
							v448 = (((v447 as u64)) as *const u32).read_unaligned();
							v449 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v448);
							v451 = (((v449.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v453 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v457 = v451.wrapping_add(128u32.wrapping_mul(v453.wrapping_mul(8u32).wrapping_add(6u32)));
							if v120 {
								v465 = 0u32;
								'l91: loop {
									v467 = (((v84.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v468 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v467);
									v469 = 4u32.wrapping_mul(v465);
									v472 = v468.wrapping_add(((344u32.wrapping_add(v469) as u64)));
									v473 = (((v447 as u64)) as *const u32).read_unaligned();
									v474 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v473);
									v478 = (((v474.wrapping_add(((v457.wrapping_add(v469) as u64))) as u64)) as *const u32).read_unaligned();
									(((v472 as u64)) as *mut u32).write_unaligned(v478);
									if v120 {
										v492 = v465.wrapping_add(1u32);
										if v120 {
											if ((v492 < 32u32)) {
												v465 = v492;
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
						v481 = v84.wrapping_add(44u64);
						v482 = (((v481 as u64)) as *const u32).read_unaligned();
						v483 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v482);
						v484 = (((v481 as u64)) as *const u32).read_unaligned();
						v485 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v484);
						v487 = (((v485.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v483, v487);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v460 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v460.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v500 = v84.wrapping_add(52u64);
						v501 = (((v500 as u64)) as *const u32).read_unaligned();
						v502 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v501);
						v504 = (((v502.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v506 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v510 = v504.wrapping_add(128u32.wrapping_mul(v506.wrapping_mul(8u32).wrapping_add(7u32)));
						if v120 {
							v513 = 0u32;
							'l103: loop {
								v515 = (((v84.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v516 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v515);
								v517 = 4u32.wrapping_mul(v513);
								v520 = v516.wrapping_add(((344u32.wrapping_add(v517) as u64)));
								v521 = (((v500 as u64)) as *const u32).read_unaligned();
								v522 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v521);
								v526 = (((v522.wrapping_add(((v510.wrapping_add(v517) as u64))) as u64)) as *const u32).read_unaligned();
								(((v520 as u64)) as *mut u32).write_unaligned(v526);
								if v120 {
									v540 = v513.wrapping_add(1u32);
									if v120 {
										if ((v540 < 32u32)) {
											v513 = v540;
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
					v529 = v84.wrapping_add(48u64);
					v530 = (((v529 as u64)) as *const u32).read_unaligned();
					v531 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v119, v68, v530);
					v532 = (((v529 as u64)) as *const u32).read_unaligned();
					v533 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v119, v75, v532);
					v535 = (((v533.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v119, v531, v535);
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

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55c9ea3d8444adf9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	'b3: {
		v0 = k;
		v172 = fla((fp as u64).wrapping_add(0), 4);
		v173 = (fp as u64).wrapping_add(0);
		v174 = a1.wrapping_sub(v173);
		v175 = add64(v172, splat64(v174 as u64));
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r))));
			v30 = add_r(v29, a2);
			v32 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r))));
			v33 = i1b1ab8797cf335db(cx, fp.wrapping_add(13312), v25, a0, v30, v32);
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
				v41 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(v175, splat64(384u64 as u64));
					v51 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 1]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words1(v67); let w1 = words1(v68); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v73 = i569017fa3d5ea84c(cx, fp.wrapping_add(13312), v44, v71, v72);
					v74 = i1b1ab8797cf335db(cx, fp.wrapping_add(13312), v44, a0, v69, v73);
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
					v84 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r))));
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 1]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words1(v108); let w1 = words1(v109); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1])), v80);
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
						v121 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r))));
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 1]))), v124);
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
						v157 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r))));
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 1]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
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

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55ef900d5a00aaf0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v178: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v180: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v181: R<1>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v199: R<1>;
	let mut v206: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v208: R<1>;
	let mut v315: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v285: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = ifc51fee8fee337db(cx, fp.wrapping_add(37888), v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = ie78096fc6f8b9c2e(cx, fp.wrapping_add(37888), v91, a0, v104, a2, a3, a4, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 376);
						v144 = fla((fp as u64).wrapping_add(23808), 376);
						v145 = (l64(a0)[first(&v28) & 15] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							i0a6f6ce25140bde8(cx, fp.wrapping_add(37888), v28, a0, a5);
							v153 = fla((fp as u64).wrapping_add(55808), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v28, 376);
							break 'b22;
						} else {
							icb4a6b1717348632(cx, fp.wrapping_add(37888), v28, v145, a5);
							v157 = fla((fp as u64).wrapping_add(55808), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v28, 376);
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23808), &v28, 376);
					v161 = fla((fp as u64).wrapping_add(12080), 376);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 376)) as *mut u8);
					v163 = fla((fp as u64).wrapping_add(12056), 376);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 376)) as *mut u8);
					v169 = fla((fp as u64).wrapping_add(12040), 376);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 376)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12048), 376);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 376)) as *mut u8);
					v173 = i60afb53d0346c994(cx, fp.wrapping_add(37888), v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 1]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = ie78096fc6f8b9c2e(cx, fp.wrapping_add(37888), v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
																	v252 = ie78096fc6f8b9c2e(cx, fp.wrapping_add(37888), v236, a0, v244, a2, a5, v176, and_r(R(core::array::from_fn(|r| vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = ie78096fc6f8b9c2e(cx, fp.wrapping_add(37888), v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 1]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = ie78096fc6f8b9c2e(cx, fp.wrapping_add(37888), v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = ie78096fc6f8b9c2e(cx, fp.wrapping_add(37888), v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = i60afb53d0346c994(cx, fp.wrapping_add(37888), v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i565b87f224a470a2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i569017fa3d5ea84c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v28: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v69: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(splat(v24 as u32), v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = 64u32.wrapping_add(v24.wrapping_mul(16u32));
							v48 = lda_u32(add64(a0, splat64(((v45 as u64)) as u64)), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, splat64(((v45.wrapping_add(8u32) as u64)) as u64)), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v24.wrapping_add(1u32);
								(v23, v24, v25, v26, v27) = (v65, v69, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = ic8f4fdc3436307ea(cx, fp.wrapping_add(0), v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i569a7bd6448ccb4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i7ac01739066d12aa(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i690f5e3bb68405e0(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = iff8aaf5e1644254b(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = ie708bbf586f20446(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i70938f3604bd8b54(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wv_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56bcc75caa935c3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v19: u32;
	let mut v30: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v111: u32;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v30 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v33 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v34 = ceq_r(v33, splat(6u32 as u32));
		v37 = orr_r(v34, ceq_r(v33, splat(8u32 as u32)));
		v38 = and_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			v41 = id60b9c54916814d8(cx, fp.wrapping_add(29696), v38, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v44, v45) = (v38, v41);
			break 'b3;
		} else {
			(v44, v45) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v3, v44);
		v47 = any(&v46);
		if v47 {
			'b11: {
				v49 = a7.wrapping_add(324u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v50 as u32), a8), splat(0u32 as u32))));
				v57 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v46, v54), 1);
				v59 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(v59 as u32), mul_r(splat(4u32 as u32), v57));
				v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v61), 1);
				v65 = add_r(v64, splat(20u32 as u32));
				v68 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v65), 1);
				v70 = ceq_r(v68, splat(0u32 as u32));
				v71 = and_r(v46, v70);
				v72 = any(&v71);
				if v72 {
					v77 = ceq_r(v33, splat(3u32 as u32));
					v80 = orr_r(v77, ceq_r(v33, splat(4u32 as u32)));
					v81 = and_r(v71, v80);
					v82 = bsl_r(v81, splat(1u32 as u32), v45);
					v83 = orr_r(v44, v81);
					v84 = bic_r(v71, v83);
					v85 = any(&v84);
					if v85 {
						'b16: {
							v93 = cne_r(v33, splat(1u32 as u32));
							v96 = and_r(v93, cne_r(v33, splat(2u32 as u32)));
							v97 = and_r(v84, v96);
							v98 = any(&v97);
							if v98 {
								v101 = id60b9c54916814d8(cx, fp.wrapping_add(29696), v97, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v102 = bsl_r(v97, v101, v82);
								v103 = orr_r(v83, v97);
								(v106, v107) = (v103, v102);
								break 'b16;
							} else {
								(v106, v107) = (v83, v82);
								break 'b16;
							}
						}
						v108 = bic_r(v84, v106);
						v109 = any(&v108);
						if v109 {
							v111 = (((v49 as u64)) as *const u32).read_unaligned();
							v115 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v111 as u32), a8), splat(1u32 as u32))));
							v118 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v108, v115), 1);
							v119 = fla((fp as u64).wrapping_add(10240), 176);
							v120 = fla((fp as u64).wrapping_add(15872), 176);
							id19e9e08b26e5e8e(cx, fp.wrapping_add(29696), v108, a0, a2, v118, a3, v30);
							v122 = fla((fp as u64).wrapping_add(47616), 176);
							cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(47616), &v108, 176);
							cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(15872), &v108, 176);
							v128 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v118), splat(0u32 as u32))));
							v131 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v108, v128), 1);
							v133 = iae36e638de9dc4b7(cx, fp.wrapping_add(29696), v108, splat64(a1 as u64), v119, v131, splat64(a7 as u64), a8, a9);
							v134 = bsl_r(v108, v133, v107);
							v135 = orr_r(v106, v108);
							(v88, v89) = (v135, v134);
							break 'b11;
						} else {
							(v88, v89) = (v106, v107);
							break 'b11;
						}
					} else {
						(v88, v89) = (v83, v82);
						break 'b11;
					}
				} else {
					(v88, v89) = (v44, v45);
					break 'b11;
				}
			}
			v90 = bic_r(v46, v88);
			v91 = any(&v90);
			if v91 {
				'b21: {
					v139 = ceq_r(v33, splat(1u32 as u32));
					v140 = and_r(v90, v139);
					v141 = any(&v140);
					if v141 {
						v144 = fla((fp as u64).wrapping_add(38144), 288);
						ib14136b67e61019e(cx, fp.wrapping_add(56832), v140, a0, a1, a4, a7, a8, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
						v146 = fla((fp as u64).wrapping_add(76288), 288);
						cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(76288), &v140, 288);
						v148 = fla((fp as u64).wrapping_add(47616), 288);
						cpyb((fp as u64).wrapping_add(47616), (fp as u64).wrapping_add(38144), &v140, 288);
						v150 = fla((fp as u64).wrapping_add(9984), 288);
						cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(47616), &v140, 288);
						v152 = i4861d095ff79345d(cx, fp.wrapping_add(29696), v140, v150, a9);
						v153 = bsl_r(v140, v152, v89);
						v154 = orr_r(v88, v140);
						(v157, v158) = (v154, v153);
						break 'b21;
					} else {
						(v157, v158) = (v88, v89);
						break 'b21;
					}
				}
				v159 = bic_r(v90, v157);
				v160 = any(&v159);
				if v160 {
					'b26: {
						v163 = ceq_r(v33, splat(2u32 as u32));
						v164 = and_r(v159, v163);
						v165 = any(&v164);
						if v165 {
							v168 = fla((fp as u64).wrapping_add(19200), 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(19200)) as *mut u32).add(16 * r), v.0[r], v164.0[r]); } }
							v170 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(19456)) as *mut u32).add(16 * r), v.0[r], v164.0[r]); } }
							v172 = fla((fp as u64).wrapping_add(38144), 288);
							ib14136b67e61019e(cx, fp.wrapping_add(56832), v164, a0, a1, a4, a7, a8, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
							v174 = fla((fp as u64).wrapping_add(76288), 288);
							cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(76288), &v164, 288);
							v176 = fla((fp as u64).wrapping_add(47616), 288);
							cpyb((fp as u64).wrapping_add(47616), (fp as u64).wrapping_add(38144), &v164, 288);
							v178 = fla((fp as u64).wrapping_add(19712), 288);
							cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(47616), &v164, 288);
							v180 = i5e83e5803266f19e(cx, fp.wrapping_add(29696), v164, v178, a9, v168, v170);
							v181 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
							v182 = bsl_r(v164, v181, v158);
							v183 = orr_r(v157, v164);
							(v186, v187) = (v183, v182);
							break 'b26;
						} else {
							(v186, v187) = (v157, v158);
							break 'b26;
						}
					}
					v188 = bic_r(v159, v186);
					v189 = any(&v188);
					if v189 {
						v191 = ceq_r(v33, splat(3u32 as u32));
						v194 = orr_r(v191, ceq_r(v33, splat(4u32 as u32)));
						v195 = and_r(v188, v194);
						v196 = bsl_r(v195, splat(1u32 as u32), v187);
						v197 = orr_r(v186, v195);
						v198 = bic_r(v188, v197);
						v199 = any(&v198);
						if v199 {
							v202 = id60b9c54916814d8(cx, fp.wrapping_add(29696), v198, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v203 = bsl_r(v198, v202, v196);
							v75 = v203;
							break 'b8;
						} else {
							v75 = v196;
							break 'b8;
						}
					} else {
						v75 = v187;
						break 'b8;
					}
				} else {
					v75 = v158;
					break 'b8;
				}
			} else {
				v75 = v89;
				break 'b8;
			}
		} else {
			v75 = v45;
			break 'b8;
		}
	}
	return v75;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56efdee853dbda2a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v159: u32;
	let mut v162: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32_o(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i7dee85b540141b25(cx, fp.wrapping_add(35328), v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = i0b3fda4fab620ab7(cx, fp.wrapping_add(33792), v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i404232bec2621f48(cx, fp.wrapping_add(33792), v60, v64, a2);
						v67 = bsl_r(v60, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((fp as u64).wrapping_add(8448), 376);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((fp as u64).wrapping_add(20480), 376);
						v85 = (l64(a0)[first(&v75) & 15] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 15] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i954a8ed779c5e6ea(cx, fp.wrapping_add(33792), v75, a0, v80, v81, a2, v83);
							v98 = fla((fp as u64).wrapping_add(52736), 376);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(52736), &v75, 376);
							break 'b16;
						} else {
							i8bce8ba5ab599067(cx, fp.wrapping_add(33792), v75, v85, v80, v89, a2, v83);
							v102 = fla((fp as u64).wrapping_add(52736), 376);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(52736), &v75, 376);
							break 'b16;
						}
					}
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20480), &v75, 376);
					v106 = i60afb53d0346c994(cx, fp.wrapping_add(33792), v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(splat(v128 as u32), v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i48914bcf376cec16(cx, fp.wrapping_add(33792), v145, add64(v78, splat64(184u64 as u64)), v109, splat(v128 as u32));
													v151 = lda_u64(a1, v145);
													v152 = ibf86343aaae0c354(cx, fp.wrapping_add(33792), v145, v151, a2, splat(v128 as u32));
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v159 = v128.wrapping_add(1u32);
														(v127, v128, v129) = (v155, v159, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v162 = i60afb53d0346c994(cx, fp.wrapping_add(33792), v138, v78);
											(v108, v109, v110, v111) = (v138, v162, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i4023d776fda9559e(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5706b61195bdacda(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v120: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i8dad6d45410995d9(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ie18e8bd154b0b15b(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = idba4051999cc504b(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i207757caffb87281(cx, fp.wrapping_add(5632), v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i70938f3604bd8b54(cx, fp.wrapping_add(3584), v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i572424a6c4b87f35(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57494fb4a0cd6f3b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v55: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: i64;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v92: u32;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v153: u32;
	let mut v151: u32;
	let mut v99: bool;
	let mut v118: u32;
	let mut v172: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v155: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v156: R<2>;
	let mut v164: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i0b475c5b0aff2584(cx, fp.wrapping_add(12800), v7, a1);
	if ((0u32 < v24)) {
		v27 = 0u32;
		'l3: loop {
			'b6: {
				v28 = add_r(splat(v27 as u32), a3);
				v30 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v31 = (v30 as u32);
				v33 = clt_r(v28, splat(v24 as u32));
				v34 = and_r(v7, v33);
				v35 = bic_r(v7, v33);
				v36 = any(&v34);
				if v36 {
					v40 = i23be3e557810e03a(cx, fp.wrapping_add(12800), v34, a1, v28, a2);
					v43 = v40;
					break 'b6;
				} else {
					v43 = splat64(v16 as u64);
					break 'b6;
				}
			}
			'b9: {
				v44 = bsl_w(v35, splat64((0i64 as i64) as u64), v43);
				v45 = (v31 == 3u32);
				if v45 {
					v50 = splat(if v45 { u32::MAX } else { 0 });
					break 'b9;
				} else {
					v48 = (v31 == 1u32);
					if v48 {
						v61 = cge_r(v28, splat(v24 as u32));
						v62 = v61;
						v63 = bic_r(v7, v62);
						v64 = any(&v63);
						if v64 {
							v67 = a0.wrapping_add(24u64);
							v68 = (((v67 as u64)) as *const i64).read_unaligned();
							v69 = sub64(v44, splat64(v68 as u64));
							v70 = (((v67 as u64)) as *const i64).read_unaligned();
							v71 = ge64s(v44, splat64(v70 as u64));
							v73 = and_r(v71, ge64s(v69, splat64((0i64 as i64) as u64)));
							v76 = and_r(v73, lt64s(v69, splat64((4096i64 as i64) as u64)));
							v77 = bic_r(v63, v76);
							v81 = bsl_r(v63, cne_r(bsl_r(v77, splat(4294967295u32 as u32), (lo::<1, 2>(v69))), splat(4294967295u32 as u32)), v61);
							v50 = v81;
							break 'b9;
						} else {
							v50 = v61;
							break 'b9;
						}
					} else {
						v50 = splat(if v48 { u32::MAX } else { 0 });
						break 'b9;
					}
				}
			}
			'b16: {
				v51 = v50;
				v52 = bic_r(v7, v51);
				v54 = ie2972b4bb0990f84(cx, fp.wrapping_add(12800), v7, bsl_r(v52, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
				v55 = (a5 as i64);
				v57 = ceq_r(a3, splat(0u32 as u32));
				v58 = and_r(v7, v57);
				v59 = any(&v58);
				if v59 {
					((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v54);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v92 = ((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v92 != 0u32)) {
					'b23: {
						if v36 {
							v101 = i4bc404f3a9f20514(cx, fp.wrapping_add(12800), v34, a0, v44);
							v104 = v101;
							break 'b23;
						} else {
							v104 = splat64(v21 as u64);
							break 'b23;
						}
					}
					v105 = bsl_w(v35, splat64(0u64 as u64), v104);
					v108 = ie3ed8bdeee11b1c9(cx, fp.wrapping_add(12800), v7, (lo::<1, 2>(and_r(v105, splat64(65535u64 as u64)))), a3, a4, a5);
					v111 = ie3ed8bdeee11b1c9(cx, fp.wrapping_add(12800), v7, (lo::<1, 2>(shr64(v105, (16u64 as u32) % 64))), a3, a4, a5);
					v113 = eq64(v105, splat64(1u64 as u64));
					v114 = bic_r(v7, v113);
					v116 = ie3ed8bdeee11b1c9(cx, fp.wrapping_add(12800), v7, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					if v59 {
						'b38: {
							v118 = v24.wrapping_sub(v27);
							if ((v118 < a4)) {
								v124 = v118;
								break 'b38;
							} else {
								v124 = a4;
								break 'b38;
							}
						}
						v125 = (v124 as u64);
						v126 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned(v126.wrapping_add(v125));
						if ((v31 == 1u32)) {
							v131 = a0.wrapping_add(40u64);
							v132 = (v108 as u64);
							v135 = v132.wrapping_add((((v111 as u64)).wrapping_shl(16u64 as u32)));
							v136 = (((v131 as u64)) as *const u64).read_unaligned();
							(((v131 as u64)) as *mut u64).write_unaligned(v136.wrapping_add(v135));
							v139 = a0.wrapping_add(32u64);
							v140 = (v116 as u64);
							v141 = (((v139 as u64)) as *const u64).read_unaligned();
							(((v139 as u64)) as *mut u64).write_unaligned(v141.wrapping_add(v140));
							break 'b26;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					if v59 {
						'b29: {
							if ((v24.wrapping_sub(v27) < a4)) {
								v153 = v24;
								break 'b29;
							} else {
								v151 = v27.wrapping_add(a4);
								v153 = v151;
								break 'b29;
							}
						}
						if v59 {
							if ((v27 < v153)) {
								v155 = v27;
								'l45: loop {
									v156 = ia5793309154ac16e(cx, fp.wrapping_add(22528), v58, a1, v155, a2);
									i6ce19d4e19864311(cx, fp.wrapping_add(22528), v58, a0, v156, 1u64);
									if v59 {
										v164 = v155.wrapping_add(1u32);
										if v59 {
											if ((v164 < v153)) {
												v155 = v164;
												continue 'l45;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
			}
			v99 = any(&v7);
			if v99 {
				v172 = v27.wrapping_add(a4);
				if v99 {
					if ((v172 < v24)) {
						v27 = v172;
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

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i578eb54e85ced74d(cx: Cx) {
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
	i7fe7d5bf3656abe0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57900d3fed467e65(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i581f2b75606abee3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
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
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v228: R<2>;
	let mut v230: u64;
	let mut v267: u32;
	let mut v269: R<2>;
	let mut v274: R<2>;
	let mut v275: i32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v303: u64;
	let mut v305: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u32;
	v8 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(32256), v8);
	v68 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = if762121b01fc084b(cx, fp.wrapping_add(32256), v8, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = id2ad57e00e046617(cx, fp.wrapping_add(32256), v8, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v8, v112);
			v114 = bic_r(v8, v113);
			v115 = any(&v114);
			if v115 {
				v118 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v114, v65, v118);
				v121 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v114, v65, v121);
				v124 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v126 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = ic061887df9c053d4(cx, fp.wrapping_add(32256), v114, v119, v122, v105, v124, v126);
				v128 = mul_r(splat(8u32 as u32), v105);
				v131 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(3u32 as u32))));
				v134 = ldg_u32_o((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v114, v131), 1);
				v135 = ceq_r(v127, splat(4294967295u32 as u32));
				v138 = orr_r(v135, ceq_r(v134, splat(268435455u32 as u32)));
				v139 = and_r(v114, v138);
				v140 = orr_r(v113, v139);
				v141 = bic_r(v114, v140);
				v142 = any(&v141);
				if v142 {
					v147 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(5u32 as u32))));
					v149 = add64(splat64(v122 as u64), cat_w(v147, R([vdupq_n_u32(0); 1])));
					v150 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v141, v147), 1);
					v153 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(0u32 as u32))));
					v156 = ldg_u32_o((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v141, v153), 1);
					v157 = mul_r(splat(8u32 as u32), v156);
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v157, splat(2u32 as u32))));
					v163 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v141, v160), 1);
					v166 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(1u32 as u32))));
					v169 = ldg_u32_o((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v141, v166), 1);
					v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v157, splat(1u32 as u32))));
					v175 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v141, v172), 1);
					v176 = cne_r(v150, splat(6u32 as u32));
					v177 = ceq_r(v150, splat(6u32 as u32));
					v178 = ceq_r(v150, splat(7u32 as u32));
					v179 = orr_r(v177, v178);
					v180 = v178;
					v181 = and_r(v141, v180);
					v182 = bic_r(v141, v180);
					v185 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(6u32 as u32))));
					v188 = ldg_u32_o(base_on(&v181, 0u64.wrapping_add((v122 as u64))), ix_on(v181, v185), 1);
					v189 = bsl_r(v182, v134, v188);
					v191 = ceq_r(v189, splat(268435455u32 as u32));
					v192 = and_r(v141, v191);
					v193 = orr_r(v140, v192);
					v194 = bic_r(v141, v193);
					v195 = any(&v194);
					if v195 {
						v198 = add_r(splat(2u32 as u32), v127);
						v202 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v79 as u64))) as *const u32, v198.0[r], v194.0[r])));
						v203 = ic40392be0397b996(cx, fp.wrapping_add(32256), v194, v65, v202);
						(v206, v207) = (v194, 0u32);
						'l14: loop {
							'b19: {
								v208 = any(&v206);
								if v208 {
									v215 = clt_r(splat(v207 as u32), v175);
									v216 = and_r(v206, v215);
									v217 = any(&v216);
									if v217 {
										'b24: {
											v220 = i456ac0cf3a94eecc(cx, fp.wrapping_add(32256), v216, v65, v163, v169, v207);
											v221 = v207.wrapping_add(1u32);
											v223 = clt_r(splat(v221 as u32), v175);
											v224 = and_r(v216, v223);
											v225 = any(&v224);
											if v225 {
												v228 = fla((fp as u64).wrapping_add(23808), 128);
												v230 = ((v207 as u64)).wrapping_mul(8u64);
												stj_u64(v224, v220, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v230 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b24;
											} else {
												break 'b24;
											}
										}
										'b30: {
											v235 = v176;
											v236 = and_r(v216, v235);
											v237 = any(&v236);
											if v237 {
												ic4f3c2be2243b9ca(cx, fp.wrapping_add(32256), v236, v203, v134, splat(v207 as u32), v220);
												break 'b30;
											} else {
												break 'b30;
											}
										}
										'b36: {
											v242 = v179;
											v243 = and_r(v216, v242);
											v244 = any(&v243);
											if v244 {
												v247 = ceq_r(splat(v221 as u32), v175);
												v248 = and_r(v243, v247);
												v249 = bic_r(v243, v247);
												v252 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v128, splat(2u32 as u32))));
												v255 = ld_u32(base_on(&v248, 0u64.wrapping_add((v122 as u64))), ix_on(v248, v252), 1);
												ic4f3c2be2243b9ca(cx, fp.wrapping_add(32256), v243, v203, v189, splat(v207 as u32), bsl_w(v249, v220, cat_w(sub_r(splat(4294967295u32 as u32), v255), R([vdupq_n_u32(0); 1]))));
												break 'b36;
											} else {
												break 'b36;
											}
										}
										v262 = bic_r(v216, v193);
										v263 = any(&v262);
										if v263 {
											(v206, v207) = (v262, v221);
											continue 'l14;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
							'b25: {
								v210 = v176;
								v211 = and_r(v194, v210);
								v212 = any(&v211);
								if v212 {
									v267 = ((-1i64 as i32) as u32);
									v269 = lda_u64(add64(v203, splat64(600u64 as u64)), v211);
									v274 = add64(v203, add64(v269, cat_w(mul_r(splat(4u32 as u32), v134), R([vdupq_n_u32(0); 1]))));
									v275 = (v267 as i32);
									sta_u32_o(v274, v211, splat(v275 as u32));
									id87dac3ae7fb1ff1(cx, fp.wrapping_add(33792), v211, v203, v134, splat(v275 as u32));
									break 'b25;
								} else {
									break 'b25;
								}
							}
							'b31: {
								v280 = v179;
								v281 = and_r(v194, v280);
								v282 = any(&v281);
								if v282 {
									v285 = lda_u64(add64(v203, splat64(600u64 as u64)), v281);
									sta_u32_o(add64(v203, add64(v285, cat_w(mul_r(splat(4u32 as u32), v189), R([vdupq_n_u32(0); 1])))), v281, splat((1i64 as i32) as u32));
									id87dac3ae7fb1ff1(cx, fp.wrapping_add(33792), v281, v203, v189, splat((1i64 as i32) as u32));
									break 'b31;
								} else {
									break 'b31;
								}
							}
							if ((v126 != 4u32)) {
								return ;
							} else {
								if v195 {
									v299 = (fp as u64).wrapping_add(27904);
									v300 = v79.wrapping_add(40u64);
									v301 = (((v300 as u64)) as *const u32).read_unaligned();
									v302 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v194, v65, v301);
									v303 = (fp as u64).wrapping_add(29696);
									i22c34b18c1947f56(cx, fp.wrapping_add(32256), v194, v79, v122, v302, 2u32, v124, v126, 0u64);
									v305 = (fp as u64).wrapping_add(35840);
									core::ptr::copy((v305 as u64) as *const u8, (v303 as u64) as *mut u8, 56);
									core::ptr::copy((v303 as u64) as *const u8, (v299 as u64) as *mut u8, 56);
									v308 = (((v300 as u64)) as *const u32).read_unaligned();
									v309 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v194, v65, v308);
									v310 = fla((fp as u64).wrapping_add(23808), 128);
									v311 = sub_r(v175, splat(1u32 as u32));
									v312 = R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
									i8714bb4abd3981c1(cx, fp.wrapping_add(32256), v194, splat64(v65 as u64), splat64(v119 as u64), splat64(v299 as u64), splat64(v309 as u64), v127, v310, v311, splat(if true { u32::MAX } else { 0 }), orr_r(v312, add_r(v189, splat(1u32 as u32))));
									v316 = bic_r(v194, v280);
									{ let i = words1(v147); stj_u32(v194, bsl_r(v316, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v282 {
										v321 = (((v300 as u64)) as *const u32).read_unaligned();
										v322 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v281, v65, v321);
										v324 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ibd413489ffb8dc9c(cx, fp.wrapping_add(32256), v281, splat64(v322 as u64), splat(v324 as u32), v127, v203, v189);
										return ;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58600770b5f80886(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ib8a6db4a1a9c5125(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = ib8a6db4a1a9c5125(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32_o(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `ch_has_var`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i586dfb01422169b6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v71: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v16 = (l64(a0)[first(&v2) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2) & 15] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add64(a0, splat64(180u64 as u64));
			v28 = lda_u32(v27, v2);
			v29 = i9713e780f8a96329(cx, fp.wrapping_add(17408), v2, a0, v28, a4, splat(2u32 as u32));
			v30 = lda_u32(v27, v2);
			v31 = i9713e780f8a96329(cx, fp.wrapping_add(17408), v2, a0, v30, a4, splat(3u32 as u32));
			v32 = if800e9ff894f0387(cx, fp.wrapping_add(9728), v2, a0, a2, a3, v29, v31);
			(v38, v39, v40, v41) = (v2, 0u32, splat(if v15 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v55 = fla((fp as u64).wrapping_add(8704), 8);
							v56 = i53b5ec6f7b97888b(cx, fp.wrapping_add(9728), v51, a0, a1, a2, a3, a4, splat(v39 as u32), v55);
							v57 = ceq_r(v56, splat(1u32 as u32));
							v58 = v57;
							v59 = and_r(v51, v58);
							v60 = ld64n((fp as u64).wrapping_add(8704) as u64);
							v63 = and_r(v57, eq64(v60, a5));
							v64 = and_r(v51, v63);
							v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v40);
							v66 = orr_r(v41, v64);
							v67 = bic_r(v51, v66);
							v68 = any(&v67);
							if v68 {
								v71 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v67, v71, v65, v66);
								continue 'l3;
							} else {
								(v44, v45) = (v66, v65);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v2, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i3fdced9c6d2c9dbb(cx, fp.wrapping_add(0), v2, v16, v20, a2, a3, a4, a5);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i587e03ac168e45c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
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
	i26449ffee4a15f8c(cx, fp.wrapping_add(26624), v3, a0, a1, a2, true);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ib6f89b729b1e0310(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i7f77bdf4831f0f9b(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = i9fbe55644bd6e177(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

