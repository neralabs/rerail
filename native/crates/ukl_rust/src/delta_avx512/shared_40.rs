//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia66075506683b1dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v167, v172);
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v221, v226);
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v275, v280);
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v329, v334);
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v383, v388);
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v437, v442);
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
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v491, v496);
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
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v112, v540, v545);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia67d85df26110645(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i6925c4e3e2879faa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6c880d3f287e4d4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = iff13aa96f6b76090(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i1fa64e76d1457fbf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6e6f59c162df887(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v29: u32;
	let mut v41: i32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v135: R<2>;
	let mut v136: i64;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: u64;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v229: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v231: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v269: R<2>;
	let mut v271: u64;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v288: R<2>;
	let mut v289: i64;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v299: R<2>;
	let mut v303: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v523: bool;
	let mut v308: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v354: bool;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v505: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v409: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v417: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v501: R<1>;
	let mut v485: u32;
	let mut v469: R<2>;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v470: R<2>;
	let mut v471: u32;
	let mut v472: R<2>;
	let mut v479: u32;
	let mut v483: R<1>;
	let mut v464: R<2>;
	let mut v465: i64;
	let mut v467: R<2>;
	let mut v491: u32;
	let mut v494: u32;
	v13 = k;
	v29 = 0u32;
	v41 = 0i32;
	v43 = fla((cx.fp as u64).wrapping_add(512), 80);
	v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
	idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
	v49 = a0.wrapping_add(184u64);
	{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 15] as *const u8, (v49 as u64) as *mut u8, 80); }
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
	v53 = a0.wrapping_add(312u64);
	v54 = fla((cx.fp as u64).wrapping_add(564), 80);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
	(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
	v57 = a0.wrapping_add(324u64);
	v58 = fla((cx.fp as u64).wrapping_add(556), 80);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
	v61 = a0.wrapping_add(328u64);
	v62 = fla((cx.fp as u64).wrapping_add(560), 80);
	v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
	v65 = a0.wrapping_add(316u64);
	(((v65 as u64)) as *mut u32).write_unaligned(2u32);
	v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	v69 = ceq_r(v67, v68);
	v70 = v69;
	v71 = bic_r(v13, v70);
	v72 = a0.wrapping_add(300u64);
	v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
	v76 = orr_r(v69, splat(if ((v73 == 0u32)) { u32::MAX } else { 0 }));
	v77 = and_r(v13, v76);
	v78 = bic_r(v13, v77);
	v79 = any(&v78);
	if v79 {
		'b7: {
			v81 = fla((cx.fp as u64).wrapping_add(576), 80);
			v82 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v83 = v82;
			v84 = and_r(v78, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = a0.wrapping_add(280u64);
					v89 = (((v88 as u64)) as *const u64).read_unaligned();
					if ((((((v89.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v100 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v101 = (((v88 as u64)) as *const u64).read_unaligned();
						v109 = lda_u64(add64(v100, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v101.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v84);
						v112 = v109;
						break 'b8;
					} else {
						v112 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v114 = eq64(v112, splat64(0u64 as u64));
				v115 = and_r(v84, v114);
				v116 = orr_r(v77, v115);
				v117 = bic_r(v84, v116);
				v118 = any(&v117);
				if v118 {
					v120 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v122 = lda_u32(add64(v120, splat64(632u64 as u64)), v117);
					(((v65 as u64)) as *mut u32).write_unaligned(3u32);
					v124 = a0.wrapping_add(344u64);
					v126 = v112;
					(((v124 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v126, mul64(splat64(4u64 as u64), add64(cat_w(v122, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v117)] as u64));
					v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v136 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, 0u32);
					v149 = lda_u32(add64(v135, add64(v112, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v136 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v122)), R([vdupq_n_u32(0); 1])))), v117);
					(((v57 as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v117)] as u32));
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					v152 = orr_r(v116, v117);
					v96 = v152;
					break 'b7;
				} else {
					v96 = v116;
					break 'b7;
				}
			} else {
				v96 = v77;
				break 'b7;
			}
		}
		v97 = bic_r(v78, v96);
		v98 = any(&v97);
		if v98 {
			'b15: {
				v155 = ic1de71212dbcf210(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, a1);
				v157 = ceq_r(v155, R([vdupq_n_u32(0); 1]));
				v158 = and_r(v97, v157);
				v159 = any(&v158);
				if v159 {
					v162 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v162);
					v164 = orr_r(v96, v158);
					v167 = v164;
					break 'b15;
				} else {
					v167 = v96;
					break 'b15;
				}
			}
			v168 = bic_r(v97, v167);
			v169 = any(&v168);
			if v169 {
				(v173, v174, v175) = (v168, splat(0u32 as u32), splat(v29 as u32));
				'l18: loop {
					'b23: {
						v176 = any(&v173);
						if v176 {
							'b24: {
								v178 = (((v72 as u64)) as *const u32).read_unaligned();
								v179 = clt_r(v174, splat(v178 as u32));
								v180 = v179;
								v181 = and_r(v173, v180);
								v182 = fla((cx.fp as u64).wrapping_add(568), 80);
								v183 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
								v185 = and_r(v179, clt_r(v174, v183));
								v186 = v185;
								v187 = and_r(v173, v186);
								v188 = any(&v187);
								if v188 {
									v191 = fla((cx.fp as u64).wrapping_add(536), 80);
									v192 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
									v195 = lda_u8(add64(v192, cat_w(v174, R([vdupq_n_u32(0); 1]))), v187);
									v196 = v195;
									v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v204 = bsl_r(v187, and_r((lo::<1, 2>(shrv64(splat64(v198 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v174), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v175);
									v206 = bsl_r(v187, ceq_r(v196, v204), v185);
									(v209, v210) = (v206, v204);
									break 'b24;
								} else {
									(v209, v210) = (v185, v175);
									break 'b24;
								}
							}
							v211 = v209;
							v212 = and_r(v173, v211);
							v213 = any(&v212);
							if v213 {
								v216 = bsl_r(v212, add_r(v174, splat(1u32 as u32)), v174);
								v217 = bic_r(v212, v167);
								(v173, v174, v175) = (v217, v216, v210);
								continue 'l18;
							} else {
								(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b23;
							}
						} else {
							(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v229 = any(&v220);
							if v229 {
								v235 = clt_r(v221, splat(2u32 as u32));
								v236 = v235;
								v237 = and_r(v220, v236);
								v238 = (((base_on(&v237, (v72 as u64)) as u64)) as *const u32).read_unaligned();
								v241 = and_r(v235, clt_r(v174, splat(v238 as u32)));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									'b38: {
										v246 = ceq_r(v221, splat(1u32 as u32));
										v247 = v246;
										v248 = and_r(v242, v247);
										v249 = (((base_on(&v248, (v72 as u64)) as u64)) as *const u32).read_unaligned();
										v251 = and_r(v246, splat(if ((v249 == 1u32)) { u32::MAX } else { 0 }));
										v252 = v251;
										v253 = and_r(v242, v252);
										v254 = fla((cx.fp as u64).wrapping_add(544), 80);
										v255 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
										v257 = and_r(v251, ne64(v255, splat64(0u64 as u64)));
										v258 = v257;
										v259 = and_r(v242, v258);
										v260 = fla((cx.fp as u64).wrapping_add(552), 80);
										v261 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
										v264 = and_r(v257, cne_r(v261, splat(2u32 as u32)));
										v265 = and_r(v242, v264);
										v266 = any(&v265);
										if v266 {
											v269 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v271 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v275 = bsl_r(v265, splat(((((v271.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v222);
											v276 = i4f10e008b9133b24(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v265, v269, v275);
											v278 = ne64(v276, splat64(0u64 as u64));
											v279 = and_r(v265, v278);
											v280 = any(&v279);
											if v280 {
												'b46: {
													v288 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v289 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, a0, 0u32);
													v290 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v291 = (l64(v276)[first(&v279) & 15] as u64);
													v293 = eq64(v276, splat64(v291 as u64));
													v294 = bic_r(v279, v293);
													v295 = any(&v294);
													if v295 {
														ic38cde4992d0599b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v276, splat64(v289 as u64));
														v299 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													} else {
														i2c7b8f09addb5077(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v291, v289);
														v303 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v279, 8);
												(((v65 as u64)) as *mut u32).write_unaligned(5u32);
												v308 = a0.wrapping_add(336u64);
												v310 = add64(v276, splat64(136u64 as u64));
												v311 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v313 = sub64(v310, v311);
												(((v308 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v313); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v279)] as u32));
												v317 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v317)[last(&v279)] as u32));
												v319 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v320 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												(((v61 as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v279)] as u32));
												v322 = orr_r(v223, v279);
												(v283, v284) = (v322, v275);
												break 'b38;
											} else {
												(v283, v284) = (v223, v275);
												break 'b38;
											}
										} else {
											(v283, v284) = (v223, v222);
											break 'b38;
										}
									}
									'b48: {
										v285 = bic_r(v242, v283);
										v286 = any(&v285);
										if v286 {
											v324 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v285, 80);
											v326 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v327 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v328 = v327;
											v329 = and_r(v285, v328);
											v330 = bic_r(v285, v328);
											v331 = bsl_r(v329, splat(0u32 as u32), v224);
											v332 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v334 = lda_u32(add64(v332, splat64(36u64 as u64)), v330);
											v335 = bsl_r(v330, v334, v331);
											v336 = bsl_r(v285, v335, v225);
											(v348, v349, v350, v351, v352, v353) = (v285, splat(0u32 as u32), v226, v227, v228, v283);
											'l47: loop {
												v354 = any(&v348);
												if v354 {
													v357 = clt_r(v349, v336);
													v358 = and_r(v348, v357);
													v359 = any(&v358);
													if v359 {
														v362 = (words1(v349)[first(&v358) & 15] as u32);
														v363 = iee0eee397814bbec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v358, v43, v362);
														v365 = lda_u32(add64(v363, splat64(0u64 as u64)), v358);
														v367 = lda_u32(add64(v363, splat64(4u64 as u64)), v358);
														v369 = ceq_r(v221, splat(0u32 as u32));
														v370 = and_r(v358, v369);
														v371 = bic_r(v358, v369);
														v372 = ceq_r(v367, splat(2u32 as u32));
														v373 = v372;
														v374 = and_r(v370, v373);
														v375 = (((base_on(&v374, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v379 = bsl_r(v370, and_r(and_r(v372, cge_r(v365, splat(v375 as u32))), splat(1)), v350);
														v380 = ceq_r(v367, splat(0u32 as u32));
														v381 = v380;
														v382 = and_r(v371, v381);
														v383 = (((base_on(&v382, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v387 = bsl_r(v371, and_r(and_r(v380, ceq_r(v365, splat(v383 as u32))), splat(1)), v379);
														v388 = cne_r(v387, R([vdupq_n_u32(0); 1]));
														(v391, v392, v393, v394, v395) = (v358, splat(0u32 as u32), v388, v351, v352);
														'l60: loop {
															'b65: {
																v396 = any(&v391);
																if v396 {
																	v409 = (((v72 as u64)) as *const u32).read_unaligned();
																	v412 = and_r(clt_r(v392, splat(v409 as u32)), v393);
																	v413 = and_r(v391, v412);
																	v414 = any(&v413);
																	if v414 {
																		v417 = add64(v363, splat64(8u64 as u64));
																		v421 = lda_u16(add64(v417, cat_w(mul_r(splat(2u32 as u32), v392), R([vdupq_n_u32(0); 1]))), v413);
																		v423 = bsl_r(v413, v421, v394);
																		v425 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v431 = bsl_r(v413, and_r((lo::<1, 2>(shrv64(splat64(v425 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v395);
																		v433 = bsl_r(v413, ceq_r(v423, v431), v393);
																		v434 = bic_r(v413, v353);
																		v435 = any(&v434);
																		if v435 {
																			v439 = bsl_r(v434, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393, v394, v395) = (v434, v439, v433, v423, v431);
																			continue 'l60;
																		} else {
																			(v398, v399, v400) = (v433, v423, v431);
																			break 'b65;
																		}
																	} else {
																		(v398, v399, v400) = (v393, v394, v395);
																		break 'b65;
																	}
																} else {
																	(v398, v399, v400) = (v393, v394, v395);
																	break 'b65;
																}
															}
															'b72: {
																v401 = bic_r(v358, v353);
																v403 = ceq_r(v398, R([vdupq_n_u32(0); 1]));
																v404 = and_r(v401, v403);
																v405 = bic_r(v401, v404);
																v406 = bic_r(v405, v353);
																v407 = any(&v406);
																if v407 {
																	'b73: {
																		v442 = and_r(v406, v369);
																		v443 = any(&v442);
																		if v443 {
																			(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																			i0b72cc6303b78eb4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v442, splat64(a0 as u64), v363);
																			v452 = orr_r(v353, v442);
																			v455 = v452;
																			break 'b73;
																		} else {
																			v455 = v353;
																			break 'b73;
																		}
																	}
																	v456 = bic_r(v406, v404);
																	v457 = bic_r(v456, v455);
																	v458 = any(&v457);
																	if v458 {
																		'b82: {
																			if v458 {
																				v485 = (((v72 as u64)) as *const u32).read_unaligned();
																				if ((0u32 < v485)) {
																					(v462, v463) = (splat64(2611923443488327891u64 as u64), 0u32);
																					'l83: loop {
																						v464 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																						v465 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, a0, v463);
																						v467 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v464, 0u32, v462, splat64(((v465 as u64)) as u64));
																						if v458 {
																							v491 = v463.wrapping_add(1u32);
																							if v458 {
																								v494 = (((v72 as u64)) as *const u32).read_unaligned();
																								if ((v491 < v494)) {
																									(v462, v463) = (v467, v491);
																									continue 'l83;
																								} else {
																									v469 = v467;
																									break 'b82;
																								}
																							} else {
																								v469 = v467;
																								break 'b82;
																							}
																						} else {
																							v469 = v467;
																							break 'b82;
																						}
																					}
																				} else {
																					v469 = splat64(2611923443488327891u64 as u64);
																					break 'b82;
																				}
																			} else {
																				v469 = splat64(2611923443488327891u64 as u64);
																				break 'b82;
																			}
																		}
																		v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																		v471 = (words1(v349)[first(&v457) & 15] as u32);
																		v472 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v470, 0u32, v471, v469);
																		(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																		(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v349)[last(&v457)] as u32));
																		(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v472, (32u64 as u32) % 64))))[last(&v457)] as u32));
																		v479 = (((v57 as u64)) as *const u32).read_unaligned();
																		(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v479 as u32), (lo::<1, 2>(v472))))[last(&v457)] as u32));
																		v483 = orr_r(v455, v457);
																		v446 = v483;
																		break 'b72;
																	} else {
																		v446 = v455;
																		break 'b72;
																	}
																} else {
																	v446 = v353;
																	break 'b72;
																}
															}
															v447 = bic_r(v358, v446);
															v448 = any(&v447);
															if v448 {
																v501 = bsl_r(v447, add_r(v349, splat(1u32 as u32)), v349);
																(v348, v349, v350, v351, v352, v353) = (v447, v501, v387, v399, v400, v446);
																continue 'l47;
															} else {
																(v339, v340, v341, v342, v343, v344) = (v446, v335, v336, v387, v399, v400);
																break 'b48;
															}
														}
													} else {
														(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
														break 'b48;
													}
												} else {
													(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
													break 'b48;
												}
											}
										} else {
											(v339, v340, v341, v342, v343, v344) = (v283, v224, v225, v226, v227, v228);
											break 'b48;
										}
									}
									v345 = bic_r(v242, v339);
									v346 = any(&v345);
									if v346 {
										v505 = bsl_r(v345, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v345, v505, v284, v339, v340, v341, v342, v343, v344);
										continue 'l23;
									} else {
										v231 = v339;
										break 'b31;
									}
								} else {
									v231 = v223;
									break 'b31;
								}
							} else {
								v231 = v223;
								break 'b31;
							}
						}
						v232 = bic_r(v168, v231);
						v233 = any(&v232);
						if v233 {
							v509 = ceq_r(v174, splat(0u32 as u32));
							v510 = and_r(v232, v509);
							v511 = orr_r(v231, v510);
							v512 = bic_r(v232, v511);
							v513 = any(&v512);
							if v513 {
								v516 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
								(v520, v521, v522) = (v512, v516, v517);
								'l45: loop {
									'b57: {
										v523 = any(&v520);
										if v523 {
											v531 = clt_r(v521, v522);
											v532 = and_r(v520, v531);
											v533 = any(&v532);
											if v533 {
												v537 = R(core::array::from_fn(|r| vshlq_u32(add_r(v521, v522).0[r], vdupq_n_s32(-1))));
												v538 = i32f8bcb399df5144(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v532, splat64(a0 as u64), v43, v537, v174);
												v540 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v538.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v541 = and_r(v532, v540);
												v542 = bic_r(v532, v540);
												v544 = bsl_r(v541, add_r(v537, splat(1u32 as u32)), v521);
												v545 = bsl_r(v542, v537, v522);
												v546 = bic_r(v532, v511);
												(v520, v521, v522) = (v546, v544, v545);
												continue 'l45;
											} else {
												break 'b57;
											}
										} else {
											break 'b57;
										}
									}
									(((v65 as u64)) as *mut u32).write_unaligned(0u32);
									(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v512)] as u32));
									(((v57 as u64)) as *mut u32).write_unaligned((words1(v521)[last(&v512)] as u32));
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `state_has`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ec20835baff38c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = (cx.fp as u64).wrapping_add(24832);
	ia350186e7b963009(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = (cx.fp as u64).wrapping_add(66048);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(13568), iota(0), 352), [(v7 as u64); 16], &v0, 352);
	v12 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

