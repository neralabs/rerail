//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea207b4034006bda(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v136: u32;
	let mut v144: u32;
	let mut v139: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v171: u32;
	let mut v197: u32;
	let mut v192: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v242: u32;
	let mut v224: u32;
	let mut v250: u32;
	let mut v245: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u64;
	let mut v285: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: u32;
	let mut v295: u32;
	let mut v277: u32;
	let mut v303: u32;
	let mut v298: u32;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v325: u64;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v348: u32;
	let mut v330: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v358: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v378: u64;
	let mut v391: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v395: u32;
	let mut v397: u32;
	let mut v401: u32;
	let mut v383: u32;
	let mut v409: u32;
	let mut v404: u32;
	let mut v411: u32;
	let mut v412: u64;
	let mut v413: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v431: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v448: u32;
	let mut v450: u32;
	let mut v454: u32;
	let mut v436: u32;
	let mut v462: u32;
	let mut v457: u32;
	let mut v464: u32;
	let mut v465: u64;
	let mut v466: u32;
	let mut v469: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v484: u64;
	let mut v497: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v501: u32;
	let mut v503: u32;
	let mut v507: u32;
	let mut v489: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v514: u32;
	let mut v517: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v532: u64;
	let mut v537: u32;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(20992), v10);
	v68 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = (((v66.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v73 = if762121b01fc084b(cx, fp.wrapping_add(20992), v10, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = id2ad57e00e046617(cx, fp.wrapping_add(20992), v10, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v63) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				'b14: {
					v119 = v84.wrapping_add(16u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v120.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v126 = v81.wrapping_add(0u64);
							v127 = (((v126 as u64)) as *const u32).read_unaligned();
							v128 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v127);
							v130 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v132 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = v130.wrapping_add(128u32.wrapping_mul(v132.wrapping_mul(8u32).wrapping_add(0u32)));
							if v117 {
								v144 = 0u32;
								'l15: loop {
									v146 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v147 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v146);
									v148 = 4u32.wrapping_mul(v144);
									v151 = v147.wrapping_add(((344u32.wrapping_add(v148) as u64)));
									v152 = (((v126 as u64)) as *const u32).read_unaligned();
									v153 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v152);
									v157 = (((v153.wrapping_add(((v136.wrapping_add(v148) as u64))) as u64)) as *const u32).read_unaligned();
									(((v151 as u64)) as *mut u32).write_unaligned(v157);
									if v117 {
										v171 = v144.wrapping_add(1u32);
										if v117 {
											if ((v171 < 32u32)) {
												v144 = v171;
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
						v160 = v81.wrapping_add(8u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v161);
						v163 = (((v160 as u64)) as *const u32).read_unaligned();
						v164 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v163);
						v166 = (((v164.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v162, v166);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v139 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v139.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v179 = v81.wrapping_add(0u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v180);
							v183 = (((v181.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v185 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = v183.wrapping_add(128u32.wrapping_mul(v185.wrapping_mul(8u32).wrapping_add(1u32)));
							if v117 {
								v197 = 0u32;
								'l26: loop {
									v199 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v200 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v199);
									v201 = 4u32.wrapping_mul(v197);
									v204 = v200.wrapping_add(((344u32.wrapping_add(v201) as u64)));
									v205 = (((v179 as u64)) as *const u32).read_unaligned();
									v206 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v205);
									v210 = (((v206.wrapping_add(((v189.wrapping_add(v201) as u64))) as u64)) as *const u32).read_unaligned();
									(((v204 as u64)) as *mut u32).write_unaligned(v210);
									if v117 {
										v224 = v197.wrapping_add(1u32);
										if v117 {
											if ((v224 < 32u32)) {
												v197 = v224;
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
						v213 = v81.wrapping_add(12u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v216);
						v219 = (((v217.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v215, v219);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v192 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v232 = v81.wrapping_add(0u64);
							v233 = (((v232 as u64)) as *const u32).read_unaligned();
							v234 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v233);
							v236 = (((v234.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v238 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = v236.wrapping_add(128u32.wrapping_mul(v238.wrapping_mul(8u32).wrapping_add(2u32)));
							if v117 {
								v250 = 0u32;
								'l39: loop {
									v252 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v253 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v252);
									v254 = 4u32.wrapping_mul(v250);
									v257 = v253.wrapping_add(((344u32.wrapping_add(v254) as u64)));
									v258 = (((v232 as u64)) as *const u32).read_unaligned();
									v259 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v258);
									v263 = (((v259.wrapping_add(((v242.wrapping_add(v254) as u64))) as u64)) as *const u32).read_unaligned();
									(((v257 as u64)) as *mut u32).write_unaligned(v263);
									if v117 {
										v277 = v250.wrapping_add(1u32);
										if v117 {
											if ((v277 < 32u32)) {
												v250 = v277;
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
						v266 = v81.wrapping_add(16u64);
						v267 = (((v266 as u64)) as *const u32).read_unaligned();
						v268 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v267);
						v269 = (((v266 as u64)) as *const u32).read_unaligned();
						v270 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v269);
						v272 = (((v270.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v268, v272);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v245 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v245.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v285 = v81.wrapping_add(0u64);
							v286 = (((v285 as u64)) as *const u32).read_unaligned();
							v287 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v286);
							v289 = (((v287.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v291 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v295 = v289.wrapping_add(128u32.wrapping_mul(v291.wrapping_mul(8u32).wrapping_add(3u32)));
							if v117 {
								v303 = 0u32;
								'l52: loop {
									v305 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v306 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v305);
									v307 = 4u32.wrapping_mul(v303);
									v310 = v306.wrapping_add(((344u32.wrapping_add(v307) as u64)));
									v311 = (((v285 as u64)) as *const u32).read_unaligned();
									v312 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v311);
									v316 = (((v312.wrapping_add(((v295.wrapping_add(v307) as u64))) as u64)) as *const u32).read_unaligned();
									(((v310 as u64)) as *mut u32).write_unaligned(v316);
									if v117 {
										v330 = v303.wrapping_add(1u32);
										if v117 {
											if ((v330 < 32u32)) {
												v303 = v330;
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
						v319 = v81.wrapping_add(20u64);
						v320 = (((v319 as u64)) as *const u32).read_unaligned();
						v321 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v320);
						v322 = (((v319 as u64)) as *const u32).read_unaligned();
						v323 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v322);
						v325 = (((v323.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v321, v325);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v298 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v298.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v338 = v81.wrapping_add(0u64);
							v339 = (((v338 as u64)) as *const u32).read_unaligned();
							v340 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v339);
							v342 = (((v340.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v344 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v348 = v342.wrapping_add(128u32.wrapping_mul(v344.wrapping_mul(8u32).wrapping_add(4u32)));
							if v117 {
								v356 = 0u32;
								'l65: loop {
									v358 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v359 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v358);
									v360 = 4u32.wrapping_mul(v356);
									v363 = v359.wrapping_add(((344u32.wrapping_add(v360) as u64)));
									v364 = (((v338 as u64)) as *const u32).read_unaligned();
									v365 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v364);
									v369 = (((v365.wrapping_add(((v348.wrapping_add(v360) as u64))) as u64)) as *const u32).read_unaligned();
									(((v363 as u64)) as *mut u32).write_unaligned(v369);
									if v117 {
										v383 = v356.wrapping_add(1u32);
										if v117 {
											if ((v383 < 32u32)) {
												v356 = v383;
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
						v372 = v81.wrapping_add(24u64);
						v373 = (((v372 as u64)) as *const u32).read_unaligned();
						v374 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v373);
						v375 = (((v372 as u64)) as *const u32).read_unaligned();
						v376 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v375);
						v378 = (((v376.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v374, v378);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v351 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v351.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v391 = v81.wrapping_add(0u64);
							v392 = (((v391 as u64)) as *const u32).read_unaligned();
							v393 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v392);
							v395 = (((v393.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v397 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v401 = v395.wrapping_add(128u32.wrapping_mul(v397.wrapping_mul(8u32).wrapping_add(5u32)));
							if v117 {
								v409 = 0u32;
								'l78: loop {
									v411 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v412 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v411);
									v413 = 4u32.wrapping_mul(v409);
									v416 = v412.wrapping_add(((344u32.wrapping_add(v413) as u64)));
									v417 = (((v391 as u64)) as *const u32).read_unaligned();
									v418 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v417);
									v422 = (((v418.wrapping_add(((v401.wrapping_add(v413) as u64))) as u64)) as *const u32).read_unaligned();
									(((v416 as u64)) as *mut u32).write_unaligned(v422);
									if v117 {
										v436 = v409.wrapping_add(1u32);
										if v117 {
											if ((v436 < 32u32)) {
												v409 = v436;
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
						v425 = v81.wrapping_add(28u64);
						v426 = (((v425 as u64)) as *const u32).read_unaligned();
						v427 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v426);
						v428 = (((v425 as u64)) as *const u32).read_unaligned();
						v429 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v428);
						v431 = (((v429.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v427, v431);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v404 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v404.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v444 = v81.wrapping_add(0u64);
							v445 = (((v444 as u64)) as *const u32).read_unaligned();
							v446 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v445);
							v448 = (((v446.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v450 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v454 = v448.wrapping_add(128u32.wrapping_mul(v450.wrapping_mul(8u32).wrapping_add(6u32)));
							if v117 {
								v462 = 0u32;
								'l91: loop {
									v464 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v465 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v464);
									v466 = 4u32.wrapping_mul(v462);
									v469 = v465.wrapping_add(((344u32.wrapping_add(v466) as u64)));
									v470 = (((v444 as u64)) as *const u32).read_unaligned();
									v471 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v470);
									v475 = (((v471.wrapping_add(((v454.wrapping_add(v466) as u64))) as u64)) as *const u32).read_unaligned();
									(((v469 as u64)) as *mut u32).write_unaligned(v475);
									if v117 {
										v489 = v462.wrapping_add(1u32);
										if v117 {
											if ((v489 < 32u32)) {
												v462 = v489;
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
						v478 = v81.wrapping_add(32u64);
						v479 = (((v478 as u64)) as *const u32).read_unaligned();
						v480 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v479);
						v481 = (((v478 as u64)) as *const u32).read_unaligned();
						v482 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v481);
						v484 = (((v482.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v480, v484);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v457 = (((v119 as u64)) as *const u32).read_unaligned();
				if ((((v457.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v497 = v81.wrapping_add(0u64);
						v498 = (((v497 as u64)) as *const u32).read_unaligned();
						v499 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v498);
						v501 = (((v499.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v503 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v507 = v501.wrapping_add(128u32.wrapping_mul(v503.wrapping_mul(8u32).wrapping_add(7u32)));
						if v117 {
							v510 = 0u32;
							'l103: loop {
								v512 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v513 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v512);
								v514 = 4u32.wrapping_mul(v510);
								v517 = v513.wrapping_add(((344u32.wrapping_add(v514) as u64)));
								v518 = (((v497 as u64)) as *const u32).read_unaligned();
								v519 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v518);
								v523 = (((v519.wrapping_add(((v507.wrapping_add(v514) as u64))) as u64)) as *const u32).read_unaligned();
								(((v517 as u64)) as *mut u32).write_unaligned(v523);
								if v117 {
									v537 = v510.wrapping_add(1u32);
									if v117 {
										if ((v537 < 32u32)) {
											v510 = v537;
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
					v526 = v81.wrapping_add(36u64);
					v527 = (((v526 as u64)) as *const u32).read_unaligned();
					v528 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v116, v65, v527);
					v529 = (((v526 as u64)) as *const u32).read_unaligned();
					v530 = i40caffad00e5e5f7(cx, fp.wrapping_add(20992), v116, v72, v529);
					v532 = (((v530.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20992), v116, v528, v532);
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

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea5dc3731a295bb1(cx: Cx) {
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
	i65546b355e2e43ff(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea99ca82b9c1858e(cx: Cx) {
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
	i925375c2d49496ae(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa55d70d0b8a6d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iacc08dd99d75e714(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ieca67b13ef015103(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaf8061e8f58b386(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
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

/// `chains_measure_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb31d05fe999cc96(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<1>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 1])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = idc2b57642b31b8a0(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words1(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb633ec696fc6367(cx: Cx) {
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
	i5ecf1470754a9f87(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb6d156634dc6044(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i9e5fb8471b081e7d(cx, fp.wrapping_add(3072), v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = ibdf787f1c8a321eb(cx, fp.wrapping_add(0), v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb74ee9806bb2b81(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v44: u32;
	let mut v47: u32;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 15] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, 0u32);
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(splat(v26 as u32), v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					'b10: {
						v38 = add64(a0, cat_w(add_r(v21, splat(4u32.wrapping_mul(v26) as u32)), R([vdupq_n_u32(0); 1])));
						if ((v26 == 0u32)) {
							v44 = 4294967295u32;
							break 'b10;
						} else {
							v44 = 0u32;
							break 'b10;
						}
					}
					sta_u32(v38, v31, splat(v44 as u32));
					if v32 {
						v47 = v26.wrapping_add(1u32);
						(v25, v26) = (v31, v47);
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
		ifeaa71760f43fa7f(cx, fp.wrapping_add(0), v1, v9, a1);
		return ;
	}
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb7b9a293100fd50(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb924c9962142c87(cx: Cx) {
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
	i94097474f1c4d1ec(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb9645b11b103ed3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v22; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v33; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v39; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v41; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v42; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf145cb4b7e0191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i02fd7ca20066cd41(cx, fp.wrapping_add(1536), v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `ch_pv_head_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec1b71460c4e9c9c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v14: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: i64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		sta_u64(a4, v2, splat64((0i64 as i64) as u64));
		v23 = add64(a2, splat64(28u64 as u64));
		v24 = lda_u32(v23, v2);
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a2, v27);
			v32 = lda_u64(add64(a2, splat64(8u64 as u64)), v27);
			v33 = ((-1i64 as i32) as i64);
			v35 = i21f4b12fb5a48388(cx, fp.wrapping_add(10240), v27, a0, v30, v32, splat64(v33 as u64), splat64(v33 as u64), splat64(((a3 as i64)) as u64));
			v37 = ceq_r(v35, splat(4294967295u32 as u32));
			v38 = bic_r(v27, v37);
			v39 = any(&v38);
			if v39 {
				v47 = lda_u64(a2, v38);
				v49 = i11a99f94c9be7376(cx, fp.wrapping_add(10240), v38, a0, v47, cat_w(v35, R([vdupq_n_u32(0); 1])), a4);
				v50 = bsl_r(v38, v49, splat(0u32 as u32));
				(v42, v43) = (v27, v50);
				break 'b5;
			} else {
				(v42, v43) = (v27, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v42, v43) = (v10, splat(v14 as u32));
			break 'b5;
		}
	}
	'b10: {
		v44 = bic_r(v2, v42);
		v45 = any(&v44);
		if v45 {
			'b11: {
				v53 = lda_u32(v23, v44);
				v55 = ceq_r(v53, splat(1u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					v63 = lda_u32(add64(a2, splat64(32u64 as u64)), v56);
					v64 = i5920e8b66221d0d3(cx, fp.wrapping_add(10240), v56, a1, v63, splat(a3 as u32));
					sta_u64(a4, v56, v64);
					v66 = bsl_r(v56, splat(1u32 as u32), v43);
					v67 = orr_r(v42, v56);
					(v70, v71) = (v67, v66);
					break 'b11;
				} else {
					(v70, v71) = (v42, v43);
					break 'b11;
				}
			}
			v72 = bic_r(v44, v70);
			v73 = any(&v72);
			if v73 {
				'b16: {
					v75 = add64(a2, splat64(32u64 as u64));
					v76 = lda_u32(v75, v72);
					v80 = lda_u32_o(add64(a1, cat_w(add_r(v76, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
					v82 = clt_r(splat(a3 as u32), v80);
					v83 = and_r(v72, v82);
					v84 = any(&v83);
					if v84 {
						v87 = lda_u32(v75, v83);
						v88 = add_r(v87, splat(40u32 as u32));
						v93 = lda_u64_o(add64(a1, cat_w(add_r(v88, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 1]))), v83);
						sta_u64(a4, v83, v93);
						v95 = bsl_r(v83, splat(1u32 as u32), v71);
						v96 = orr_r(v70, v83);
						(v99, v100) = (v96, v95);
						break 'b16;
					} else {
						(v99, v100) = (v70, v71);
						break 'b16;
					}
				}
				v101 = bic_r(v72, v99);
				v102 = any(&v101);
				if v102 {
					'b21: {
						v104 = lda_u32(v75, v101);
						v108 = lda_u32_o(add64(a1, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v101);
						v110 = ceq_r(v108, splat(1u32 as u32));
						v111 = and_r(v101, v110);
						v112 = any(&v111);
						if v112 {
							sta_u64(a4, v111, splat64((1i64 as i64) as u64));
							v116 = bsl_r(v111, splat(5u32 as u32), v100);
							v117 = orr_r(v99, v111);
							(v120, v121) = (v117, v116);
							break 'b21;
						} else {
							(v120, v121) = (v99, v100);
							break 'b21;
						}
					}
					v122 = bic_r(v101, v120);
					v123 = any(&v122);
					if v123 {
						'b26: {
							v125 = lda_u64(a2, v122);
							v127 = lda_u64(add64(a2, splat64(8u64 as u64)), v122);
							v128 = lda_u32(v75, v122);
							v132 = lda_u32_o(add64(a1, cat_w(add_r(v128, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v122);
							v134 = sx64(v132);
							v136 = i21f4b12fb5a48388(cx, fp.wrapping_add(10240), v122, a0, v125, v127, v134, splat64((((-1i64 as i32) as i64)) as u64), splat64((0i64 as i64) as u64));
							v138 = ceq_r(v136, splat(4294967295u32 as u32));
							v139 = bic_r(v122, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lda_u64(a2, v139);
								v145 = i11a99f94c9be7376(cx, fp.wrapping_add(10240), v139, a0, v143, cat_w(v136, R([vdupq_n_u32(0); 1])), a4);
								v146 = bsl_r(v139, v145, splat(0u32 as u32));
								v149 = v146;
								break 'b26;
							} else {
								v149 = splat(0u32 as u32);
								break 'b26;
							}
						}
						v150 = bsl_r(v122, v149, v121);
						v60 = v150;
						break 'b10;
					} else {
						v60 = v121;
						break 'b10;
					}
				} else {
					v60 = v100;
					break 'b10;
				}
			} else {
				v60 = v71;
				break 'b10;
			}
		} else {
			v60 = v43;
			break 'b10;
		}
	}
	return v60;
}

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec448a3eff235e95(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i235bd4e8db1c3139(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `po_kind`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec525270b45a9852(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v8: R<2>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i10cda06a2de67b1a(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = i339f32a574c1c1ce(cx, fp.wrapping_add(11776), v0, a0, splat64(v5 as u64), v6, v7);
	return v8;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec638bb1dfd0aa44(cx: Cx) {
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
	i9dd8b26f007c76bc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec6b34223d1aeca4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: i64;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: i64;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: u64;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v282: u64;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v269: u64;
	let mut v271: R<1>;
	let mut v276: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v265: R<1>;
	let mut v267: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ldg_u32_o(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i584c08ec20ee5874(cx, fp.wrapping_add(3584), v61, a1, a4);
						v68 = add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(40u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = i1390767223bddd4a(cx, fp.wrapping_add(2560), v86, v91, splat64(v92 as u64), v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(40u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = if44cf19e6fef39a0(cx, fp.wrapping_add(2560), v108, v113, splat64(v114 as u64), v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = a1.wrapping_add(8u64);
									v137 = (((v136 as u64)) as *const u64).read_unaligned();
									v138 = a1.wrapping_add(40u64);
									v139 = (((v136 as u64)) as *const u64).read_unaligned();
									v140 = i543c525a4c01a2cb(cx, fp.wrapping_add(4096), v132, v137, splat64(v138 as u64), v139, a4);
									v142 = ceq_r(v140, splat(4294967295u32 as u32));
									v143 = bic_r(v132, v142);
									v144 = bsl_r(v143, v140, splat(4294967295u32 as u32));
									v146 = ceq_r(v144, splat(4294967295u32 as u32));
									v147 = bic_r(v132, v146);
									v148 = ((-1i64 as i32) as i64);
									v151 = bsl_w(v132, bsl_w(v147, cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(v148 as u64)), v123);
									v152 = orr_r(v122, v132);
									(v155, v156) = (v152, v151);
									break 'b23;
								} else {
									(v155, v156) = (v122, v123);
									break 'b23;
								}
							}
							v157 = bic_r(v124, v155);
							v158 = any(&v157);
							if v158 {
								'b28: {
									v161 = and_r(v127, v58);
									v162 = and_r(v157, v161);
									v163 = any(&v162);
									if v163 {
										v166 = i584c08ec20ee5874(cx, fp.wrapping_add(3584), v162, a1, a4);
										v172 = add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R([{ let r = 0usize; vshlq_u32(and_r(v166, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]))));
										v175 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v162, v172), 1);
										v177 = bsl_w(v162, cat_w(v175, R([vdupq_n_u32(0); 1])), v156);
										v178 = orr_r(v155, v162);
										(v181, v182) = (v178, v177);
										break 'b28;
									} else {
										(v181, v182) = (v155, v156);
										break 'b28;
									}
								}
								v183 = bic_r(v157, v181);
								v184 = any(&v183);
								if v184 {
									'b35: {
										v187 = and_r(v128, v83);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											'b36: {
												v192 = a1.wrapping_add(8u64);
												v193 = (((v192 as u64)) as *const u64).read_unaligned();
												v194 = a1.wrapping_add(40u64);
												v195 = (((v192 as u64)) as *const u64).read_unaligned();
												v196 = i543c525a4c01a2cb(cx, fp.wrapping_add(4096), v188, v193, splat64(v194 as u64), v195, a4);
												v198 = ceq_r(v196, splat(4294967295u32 as u32));
												v199 = bic_r(v188, v198);
												v200 = bsl_r(v199, v196, splat(4294967295u32 as u32));
												v202 = ceq_r(v200, splat(4294967295u32 as u32));
												v203 = bic_r(v188, v202);
												v204 = ((-1i64 as i32) as i64);
												v205 = any(&v203);
												if v205 {
													v213 = i2a965bd8ec092210(cx, fp.wrapping_add(2560), v203, a1, v200, a4);
													v214 = bsl_w(v203, v213, splat64(v204 as u64));
													v217 = v214;
													break 'b36;
												} else {
													v217 = splat64(v204 as u64);
													break 'b36;
												}
											}
											v218 = bsl_w(v188, v217, v182);
											v219 = orr_r(v181, v188);
											(v208, v209) = (v219, v218);
											break 'b35;
										} else {
											(v208, v209) = (v181, v182);
											break 'b35;
										}
									}
									v210 = bic_r(v183, v208);
									v211 = any(&v210);
									if v211 {
										'b41: {
											v223 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v228 = (((v39 as u64)) as *const u64).read_unaligned();
												v230 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v233 = ldg_u32_o((0u64.wrapping_add((v228 as u64))) as *const u8, ix_on(v224, v230), 1);
												v235 = bsl_w(v224, cat_w(v233, R([vdupq_n_u32(0); 1])), v209);
												v236 = orr_r(v208, v224);
												(v239, v240) = (v236, v235);
												break 'b41;
											} else {
												(v239, v240) = (v208, v209);
												break 'b41;
											}
										}
										v241 = bic_r(v210, v239);
										v242 = any(&v241);
										if v242 {
											'b48: {
												v246 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v247 = and_r(v241, v246);
												v248 = any(&v247);
												if v248 {
													v251 = fla((fp as u64).wrapping_add(1536), 4);
													v282 = (fp as u64).wrapping_add(1536);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v247, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v247, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
													v253 = ieedf42091bef9a94(cx, fp.wrapping_add(2560), v247, splat64(a1 as u64), a4, v282);
													v254 = v253;
													v255 = and_r(v247, v254);
													v256 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v257 = bsl_w(v255, v256, v240);
													v258 = orr_r(v239, v255);
													v259 = bic_r(v247, v258);
													v260 = any(&v259);
													if v260 {
														v269 = (((v39 as u64)) as *const u64).read_unaligned();
														v271 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v276 = ldg_u32_o((0u64.wrapping_add(4u64).wrapping_add((v269 as u64))) as *const u8, ix_on(v259, v271), 1);
														v278 = bsl_w(v259, cat_w(v276, R([vdupq_n_u32(0); 1])), v257);
														v279 = orr_r(v258, v259);
														(v263, v264) = (v279, v278);
														break 'b48;
													} else {
														(v263, v264) = (v258, v257);
														break 'b48;
													}
												} else {
													(v263, v264) = (v239, v240);
													break 'b48;
												}
											}
											v265 = bic_r(v241, v263);
											v267 = bsl_w(v265, cat_w(a4, R([vdupq_n_u32(0); 1])), v264);
											v55 = v267;
											break 'b5;
										} else {
											v55 = v240;
											break 'b5;
										}
									} else {
										v55 = v209;
										break 'b5;
									}
								} else {
									v55 = v182;
									break 'b5;
								}
							} else {
								v55 = v156;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `st_grouped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec854fe1d9fa94de(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v20 = R([{ let r = 0usize; vshlq_u32(and_r(v18, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]);
			v23 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v0);
			v24 = ceq_r(v23, splat(6u32 as u32));
			v25 = ceq_r(v20, splat(1u32 as u32));
			v28 = and_r(v24, orr_r(v25, ceq_r(v20, splat(2u32 as u32))));
			v32 = v28;
			break 'b3;
		} else {
			v30 = idb665a28b3657148(cx, fp.wrapping_add(0), v0, v9, a1);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec92abaca2332f2b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v17 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a2))));
		v19 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
		v22 = lda_u32_o(add64(v19, cat_w(v17, R([vdupq_n_u32(0); 1]))), v0);
		v24 = ceq_r(v22, splat(1u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(184u64 as u64)), v25);
			v31 = lda_u32(add64(a0, splat64(272u64 as u64)), v25);
			v33 = lda_u32(add64(a0, splat64(276u64 as u64)), v25);
			v35 = lda_u32(add64(a0, splat64(280u64 as u64)), v25);
			v36 = i0448f03728df6a3f(cx, fp.wrapping_add(10752), v25, a0, a2);
			v37 = i2113f9b90b5f558d(cx, fp.wrapping_add(10752), v25, a0, v29, v31, v33, v35, v36);
			(v40, v41) = (v25, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = i2f7d60eaf4eb7625(cx, fp.wrapping_add(10752), v42, a0, v17);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca228bcf710578b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = if748fb97547ba4e9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i37c35e2594783700(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca67b13ef015103(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = i486a90b61bace766(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v9 < v14)) {
			v19 = v9;
			break 'b3;
		} else {
			v19 = v14;
			break 'b3;
		}
	}
	'b6: {
		v20 = i486a90b61bace766(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v21 = i53cf981e1c0d4ab3(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
		v23 = v20.wrapping_add(((v21 as u32)));
		if ((v23 < v19)) {
			v28 = v19;
			break 'b6;
		} else {
			v28 = v23;
			break 'b6;
		}
	}
	'b9: {
		v29 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v28 < v29)) {
			v34 = v28;
			break 'b9;
		} else {
			v34 = v29;
			break 'b9;
		}
	}
	return v34;
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecac52557480814d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v272: R<2>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: R<2>;
	let mut v35: R<2>;
	let mut v36: i64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<2>;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v279: u64;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v280: u64;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v133: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v179: R<2>;
	let mut v183: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v186: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	v4 = k;
	v272 = fla((fp as u64).wrapping_add(0), 4);
	v273 = (fp as u64).wrapping_add(0);
	v274 = a1.wrapping_sub(v273);
	v275 = add64(v272, splat64(v274 as u64));
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v40 as u64); 16], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v40 as u64); 16], &v4, 16);
	v54 = add64(v275, splat64(640u64 as u64));
	v55 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v90 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 1]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 4);
					v279 = (fp as u64).wrapping_add(18432);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v110; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v112 = fla((fp as u64).wrapping_add(18688), 4);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v116; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v118 = fla((fp as u64).wrapping_add(18944), 4);
					v280 = (fp as u64).wrapping_add(18944);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v122; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v124 = fla((fp as u64).wrapping_add(19200), 4);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					{ let v: R<2> = v128; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v83, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 4);
					ibd83a817c91927e6(cx, fp.wrapping_add(21504), v83, v38, v279);
					v159 = fla((fp as u64).wrapping_add(23040), 16);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v162 = fla((fp as u64).wrapping_add(20224), 4);
					i0c3e6781063a6d64(cx, fp.wrapping_add(21504), v83, v48, v280);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v168 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v169 = cat_w(v98, R([vdupq_n_u32(0); 1]));
					v170 = v105;
					v172 = sub64(v170, v101);
					v173 = { let w0 = l64(v172); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
					v179 = bsl_w(v83, add64(v59, mul64(v169, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v173))), R([vdupq_n_u32(0); 1])))), v59);
					v183 = bsl_r(v83, orr_r(v64, cne_r(R([{ let r = 0usize; vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(0u32 as u32))), v64);
					if v84 {
						v186 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v186, v179, v168, v146, v151, v156, v183);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v179, v168, v156, v183);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v189 = i29b91f7663ebe26f(cx, fp.wrapping_add(21504), v76, a0, a1, splat(0u32 as u32));
				v190 = bsl_w(v76, v189, splat64((0i64 as i64) as u64));
				v193 = v190;
				break 'b11;
			} else {
				v193 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v194 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v196 = ceq_r(v194, splat(0u32 as u32));
			v197 = bic_r(v4, v196);
			v198 = any(&v197);
			if v198 {
				v200 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v202 = i29b91f7663ebe26f(cx, fp.wrapping_add(21504), v197, a0, a1, sub_r(v200, splat(1u32 as u32)));
				v203 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v204 = i5870d73a42a0ea17(cx, fp.wrapping_add(21504), v197, v193, v202, v203);
				v205 = bsl_w(v197, v204, splat64((0i64 as i64) as u64));
				v208 = v205;
				break 'b14;
			} else {
				v208 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 1]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v68);
		v218 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v219 = fla((fp as u64).wrapping_add(13096), 88);
		v220 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v218, v4, v220);
		v224 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v225 = fla((fp as u64).wrapping_add(13104), 88);
		v226 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v224, v4, v226);
		v230 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v231 = fla((fp as u64).wrapping_add(13112), 88);
		v232 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v230, v4, v232);
		v236 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v237 = fla((fp as u64).wrapping_add(13120), 88);
		v238 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v236, v4, v238);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v193);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v208);
		v266 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v267 = v72;
		v268 = bic_r(v4, v267);
		sta_u32_o(v266, v4, bsl_r(v268, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied2c285c873a7729(cx: Cx) {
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
	i6ddf405f41d02ab9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied5b564c62defbae(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v47) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = (fp as u64).wrapping_add(28672);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v139 = (((v134 as u64)) as *const u64).read_unaligned();
								v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(35328), v108, v137, ((v139 as u32)));
								v143 = (((v141.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v144 = (v143 as u32);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v149);
						if v58 {
							v152 = v78.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v78 = v152;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

