//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id6c01792b4867dab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v163: u32;
	let mut v166: u64;
	let mut v167: u32;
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
	let mut v222: u32;
	let mut v223: u64;
	let mut v225: u64;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v248: u32;
	let mut v230: u32;
	let mut v256: u32;
	let mut v251: u32;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v278: u64;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: u32;
	let mut v301: u32;
	let mut v283: u32;
	let mut v309: u32;
	let mut v304: u32;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v322: u32;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u64;
	let mut v344: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v348: u32;
	let mut v350: u32;
	let mut v354: u32;
	let mut v336: u32;
	let mut v362: u32;
	let mut v357: u32;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v375: u32;
	let mut v378: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v384: u64;
	let mut v397: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v401: u32;
	let mut v403: u32;
	let mut v407: u32;
	let mut v389: u32;
	let mut v415: u32;
	let mut v410: u32;
	let mut v417: u32;
	let mut v418: u64;
	let mut v419: u32;
	let mut v422: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v428: u32;
	let mut v431: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v434: u32;
	let mut v435: u64;
	let mut v437: u64;
	let mut v450: u64;
	let mut v451: u32;
	let mut v452: u64;
	let mut v454: u32;
	let mut v456: u32;
	let mut v460: u32;
	let mut v442: u32;
	let mut v468: u32;
	let mut v463: u32;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v475: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v481: u32;
	let mut v484: u64;
	let mut v485: u32;
	let mut v486: u64;
	let mut v487: u32;
	let mut v488: u64;
	let mut v490: u64;
	let mut v503: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v507: u32;
	let mut v509: u32;
	let mut v513: u32;
	let mut v495: u32;
	let mut v516: u32;
	let mut v518: u32;
	let mut v519: u64;
	let mut v520: u32;
	let mut v523: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v529: u32;
	let mut v532: u64;
	let mut v533: u32;
	let mut v534: u64;
	let mut v535: u32;
	let mut v536: u64;
	let mut v538: u64;
	let mut v543: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v10, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v10, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v62) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v10, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v10, v111);
		v113 = bic_r(v10, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(0u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v133);
						v136 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = v136.wrapping_add(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v153 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v152);
								v154 = 4u32.wrapping_mul(v150);
								v157 = v153.wrapping_add(((344u32.wrapping_add(v154) as u64)));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v158);
								v163 = (((v159.wrapping_add(((v142.wrapping_add(v154) as u64))) as u64)) as *const u32).read_unaligned();
								(((v157 as u64)) as *mut u32).write_unaligned(v163);
								if v114 {
									v177 = v150.wrapping_add(1u32);
									if v114 {
										if ((v177 < 32u32)) {
											v150 = v177;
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
					v166 = v80.wrapping_add(8u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v167);
					v169 = (((v166 as u64)) as *const u32).read_unaligned();
					v170 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v169);
					v172 = (((v170.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v168, v172);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v185 = v80.wrapping_add(0u64);
						v186 = (((v185 as u64)) as *const u32).read_unaligned();
						v187 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v186);
						v189 = (((v187.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v191 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v195 = v189.wrapping_add(128u32.wrapping_mul(v191.wrapping_mul(8u32).wrapping_add(1u32)));
						if v114 {
							v203 = 0u32;
							'l27: loop {
								v205 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v206 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v205);
								v207 = 4u32.wrapping_mul(v203);
								v210 = v206.wrapping_add(((344u32.wrapping_add(v207) as u64)));
								v211 = (((v185 as u64)) as *const u32).read_unaligned();
								v212 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v211);
								v216 = (((v212.wrapping_add(((v195.wrapping_add(v207) as u64))) as u64)) as *const u32).read_unaligned();
								(((v210 as u64)) as *mut u32).write_unaligned(v216);
								if v114 {
									v230 = v203.wrapping_add(1u32);
									if v114 {
										if ((v230 < 32u32)) {
											v203 = v230;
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
					v219 = v80.wrapping_add(12u64);
					v220 = (((v219 as u64)) as *const u32).read_unaligned();
					v221 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v220);
					v222 = (((v219 as u64)) as *const u32).read_unaligned();
					v223 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v222);
					v225 = (((v223.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v221, v225);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v198 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v238 = v80.wrapping_add(0u64);
						v239 = (((v238 as u64)) as *const u32).read_unaligned();
						v240 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v239);
						v242 = (((v240.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v244 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v248 = v242.wrapping_add(128u32.wrapping_mul(v244.wrapping_mul(8u32).wrapping_add(2u32)));
						if v114 {
							v256 = 0u32;
							'l40: loop {
								v258 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v259 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v258);
								v260 = 4u32.wrapping_mul(v256);
								v263 = v259.wrapping_add(((344u32.wrapping_add(v260) as u64)));
								v264 = (((v238 as u64)) as *const u32).read_unaligned();
								v265 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v264);
								v269 = (((v265.wrapping_add(((v248.wrapping_add(v260) as u64))) as u64)) as *const u32).read_unaligned();
								(((v263 as u64)) as *mut u32).write_unaligned(v269);
								if v114 {
									v283 = v256.wrapping_add(1u32);
									if v114 {
										if ((v283 < 32u32)) {
											v256 = v283;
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
					v272 = v80.wrapping_add(16u64);
					v273 = (((v272 as u64)) as *const u32).read_unaligned();
					v274 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v273);
					v275 = (((v272 as u64)) as *const u32).read_unaligned();
					v276 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v275);
					v278 = (((v276.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v274, v278);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v251 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v251.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v291 = v80.wrapping_add(0u64);
						v292 = (((v291 as u64)) as *const u32).read_unaligned();
						v293 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v292);
						v295 = (((v293.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v297 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v301 = v295.wrapping_add(128u32.wrapping_mul(v297.wrapping_mul(8u32).wrapping_add(3u32)));
						if v114 {
							v309 = 0u32;
							'l53: loop {
								v311 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v312 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v311);
								v313 = 4u32.wrapping_mul(v309);
								v316 = v312.wrapping_add(((344u32.wrapping_add(v313) as u64)));
								v317 = (((v291 as u64)) as *const u32).read_unaligned();
								v318 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v317);
								v322 = (((v318.wrapping_add(((v301.wrapping_add(v313) as u64))) as u64)) as *const u32).read_unaligned();
								(((v316 as u64)) as *mut u32).write_unaligned(v322);
								if v114 {
									v336 = v309.wrapping_add(1u32);
									if v114 {
										if ((v336 < 32u32)) {
											v309 = v336;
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
					v325 = v80.wrapping_add(20u64);
					v326 = (((v325 as u64)) as *const u32).read_unaligned();
					v327 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v326);
					v328 = (((v325 as u64)) as *const u32).read_unaligned();
					v329 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v328);
					v331 = (((v329.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v327, v331);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v304 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v304.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v344 = v80.wrapping_add(0u64);
						v345 = (((v344 as u64)) as *const u32).read_unaligned();
						v346 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v345);
						v348 = (((v346.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v350 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v354 = v348.wrapping_add(128u32.wrapping_mul(v350.wrapping_mul(8u32).wrapping_add(4u32)));
						if v114 {
							v362 = 0u32;
							'l66: loop {
								v364 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v365 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v364);
								v366 = 4u32.wrapping_mul(v362);
								v369 = v365.wrapping_add(((344u32.wrapping_add(v366) as u64)));
								v370 = (((v344 as u64)) as *const u32).read_unaligned();
								v371 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v370);
								v375 = (((v371.wrapping_add(((v354.wrapping_add(v366) as u64))) as u64)) as *const u32).read_unaligned();
								(((v369 as u64)) as *mut u32).write_unaligned(v375);
								if v114 {
									v389 = v362.wrapping_add(1u32);
									if v114 {
										if ((v389 < 32u32)) {
											v362 = v389;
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
					v378 = v80.wrapping_add(24u64);
					v379 = (((v378 as u64)) as *const u32).read_unaligned();
					v380 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v379);
					v381 = (((v378 as u64)) as *const u32).read_unaligned();
					v382 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v381);
					v384 = (((v382.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v380, v384);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v357 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v357.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v397 = v80.wrapping_add(0u64);
						v398 = (((v397 as u64)) as *const u32).read_unaligned();
						v399 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v398);
						v401 = (((v399.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v403 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v407 = v401.wrapping_add(128u32.wrapping_mul(v403.wrapping_mul(8u32).wrapping_add(5u32)));
						if v114 {
							v415 = 0u32;
							'l79: loop {
								v417 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v418 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v417);
								v419 = 4u32.wrapping_mul(v415);
								v422 = v418.wrapping_add(((344u32.wrapping_add(v419) as u64)));
								v423 = (((v397 as u64)) as *const u32).read_unaligned();
								v424 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v423);
								v428 = (((v424.wrapping_add(((v407.wrapping_add(v419) as u64))) as u64)) as *const u32).read_unaligned();
								(((v422 as u64)) as *mut u32).write_unaligned(v428);
								if v114 {
									v442 = v415.wrapping_add(1u32);
									if v114 {
										if ((v442 < 32u32)) {
											v415 = v442;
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
					v431 = v80.wrapping_add(28u64);
					v432 = (((v431 as u64)) as *const u32).read_unaligned();
					v433 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v432);
					v434 = (((v431 as u64)) as *const u32).read_unaligned();
					v435 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v434);
					v437 = (((v435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v433, v437);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v410 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v410.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v450 = v80.wrapping_add(0u64);
						v451 = (((v450 as u64)) as *const u32).read_unaligned();
						v452 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v451);
						v454 = (((v452.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v456 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v460 = v454.wrapping_add(128u32.wrapping_mul(v456.wrapping_mul(8u32).wrapping_add(6u32)));
						if v114 {
							v468 = 0u32;
							'l92: loop {
								v470 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v471 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v470);
								v472 = 4u32.wrapping_mul(v468);
								v475 = v471.wrapping_add(((344u32.wrapping_add(v472) as u64)));
								v476 = (((v450 as u64)) as *const u32).read_unaligned();
								v477 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v476);
								v481 = (((v477.wrapping_add(((v460.wrapping_add(v472) as u64))) as u64)) as *const u32).read_unaligned();
								(((v475 as u64)) as *mut u32).write_unaligned(v481);
								if v114 {
									v495 = v468.wrapping_add(1u32);
									if v114 {
										if ((v495 < 32u32)) {
											v468 = v495;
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
					v484 = v80.wrapping_add(32u64);
					v485 = (((v484 as u64)) as *const u32).read_unaligned();
					v486 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v485);
					v487 = (((v484 as u64)) as *const u32).read_unaligned();
					v488 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v487);
					v490 = (((v488.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v486, v490);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v463 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v463.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v503 = v80.wrapping_add(0u64);
					v504 = (((v503 as u64)) as *const u32).read_unaligned();
					v505 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v504);
					v507 = (((v505.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v509 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v513 = v507.wrapping_add(128u32.wrapping_mul(v509.wrapping_mul(8u32).wrapping_add(7u32)));
					if v114 {
						v516 = 0u32;
						'l104: loop {
							v518 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v519 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v518);
							v520 = 4u32.wrapping_mul(v516);
							v523 = v519.wrapping_add(((344u32.wrapping_add(v520) as u64)));
							v524 = (((v503 as u64)) as *const u32).read_unaligned();
							v525 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v524);
							v529 = (((v525.wrapping_add(((v513.wrapping_add(v520) as u64))) as u64)) as *const u32).read_unaligned();
							(((v523 as u64)) as *mut u32).write_unaligned(v529);
							if v114 {
								v543 = v516.wrapping_add(1u32);
								if v114 {
									if ((v543 < 32u32)) {
										v516 = v543;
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
				v532 = v80.wrapping_add(36u64);
				v533 = (((v532 as u64)) as *const u32).read_unaligned();
				v534 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v64, v533);
				v535 = (((v532 as u64)) as *const u32).read_unaligned();
				v536 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v71, v535);
				v538 = (((v536.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v534, v538);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id6ef84928ce932ee(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (cx.fp as u64).wrapping_add(14592);
				i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v23);
				v29 = (cx.fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `house_adds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id70c0ada219422d7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v103: u64;
	let mut v109: i32;
	let mut v110: bool;
	let mut v111: bool;
	let mut v83: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v178: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v141: i64;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v167: u32;
	let mut v213: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v159: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v235: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v251: R<4>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v275: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v267: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b23;
									} else {
										v78 = v42;
										break 'b23;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b15: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				'b22: {
					if v31 {
						if ((0u32 < a3)) {
							(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
							'l24: loop {
								'b36: {
									v103 = (((base_on(&v98, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v109 = (((base_on(&v98, (a2.wrapping_add(((v103.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v110 = (v109 > (0i64 as i32));
									v111 = any(&v98);
									if v111 {
										(v123, v124, v125) = (v98, splat(if v110 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v126 = v124;
												v127 = and_r(v123, v126);
												v128 = any(&v127);
												if v128 {
													v141 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v127, a2, v99, v125);
													v143 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v144 = 8u32.wrapping_mul(v125);
													v145 = add_r(v143, splat(v144 as u32));
													v148 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v145), 1);
													v151 = bsl_r(v127, eq64(splat64(v141 as u64), v148), v124);
													v154 = v151;
													break 'b46;
												} else {
													v154 = v124;
													break 'b46;
												}
											}
											v155 = bsl_r(v123, v154, v124);
											v156 = bic_r(v123, v100);
											v157 = any(&v156);
											if v157 {
												v159 = v125.wrapping_add(1u32);
												if v157 {
													if ((v159 < 4u32)) {
														(v123, v124, v125) = (v156, v155, v159);
														continue 'l35;
													} else {
														v130 = v155;
														break 'b36;
													}
												} else {
													v130 = v155;
													break 'b36;
												}
											} else {
												v130 = v155;
												break 'b36;
											}
										}
									} else {
										v130 = splat(if v110 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v131 = bic_r(v98, v100);
								v132 = v130;
								v133 = and_r(v131, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v101);
								v135 = orr_r(v100, v133);
								v136 = bic_r(v98, v135);
								v137 = any(&v136);
								if v137 {
									v167 = v99.wrapping_add(1u32);
									if v137 {
										if ((v167 < a3)) {
											(v98, v99, v100, v101) = (v136, v167, v135, v134);
											continue 'l24;
										} else {
											(v113, v114) = (v135, v134);
											break 'b22;
										}
									} else {
										(v113, v114) = (v135, v134);
										break 'b22;
									}
								} else {
									(v113, v114) = (v135, v134);
									break 'b22;
								}
							}
						} else {
							(v113, v114) = (v28, v29);
							break 'b22;
						}
					} else {
						(v113, v114) = (v28, v29);
						break 'b22;
					}
				}
				v115 = bic_r(v30, v113);
				v116 = any(&v115);
				if v116 {
					if ((a4 == 4294967295u32)) {
						v178 = bsl_r(v115, splat(if true { u32::MAX } else { 0 }), v114);
						v96 = v178;
						break 'b15;
					} else {
						if v116 {
							v181 = fla((cx.fp as u64).wrapping_add(6912), 368);
							v183 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v184 = add_r(v183, splat(0u32 as u32));
							v187 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v184), 1);
							v188 = v187;
							v189 = fla((cx.fp as u64).wrapping_add(38144), 368);
							v190 = fla((cx.fp as u64).wrapping_add(49920), 368);
							i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(73728), ..cx }, v115, a0, splat(a4 as u32));
							v192 = fla((cx.fp as u64).wrapping_add(91648), 368);
							cpyb((cx.fp as u64).wrapping_add(49920), (cx.fp as u64).wrapping_add(91648), &v115, 368);
							cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(49920), &v115, 368);
							v195 = fla((cx.fp as u64).wrapping_add(38448), 368);
							{ let i = words2(iota(0)); stj_u32(v115, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(38448)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v197 = fla((cx.fp as u64).wrapping_add(38424), 368);
							{ let i = words2(iota(0)); stj_u64(v115, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(38424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v199 = fla((cx.fp as u64).wrapping_add(38408), 368);
							{ let i = words2(iota(0)); stj_u64(v115, v188, |j| (((cx.fp as u64).wrapping_add(38408)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v201 = fla((cx.fp as u64).wrapping_add(61952), 368);
							cpyb((cx.fp as u64).wrapping_add(61952), (cx.fp as u64).wrapping_add(38144), &v115, 368);
							v203 = fla((cx.fp as u64).wrapping_add(18688), 368);
							cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(61952), &v115, 368);
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v115, 368);
							v206 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v115, v181);
							(v209, v210, v211, v212) = (v115, v206, v113, v114);
							'l45: loop {
								'b57: {
									v213 = any(&v209);
									if v213 {
										v221 = cne_r(v210, splat(4294967295u32 as u32));
										v222 = and_r(v209, v221);
										v223 = any(&v222);
										if v223 {
											'b65: {
												if v223 {
													(v228, v229, v230) = (v222, splat(if true { u32::MAX } else { 0 }), 1u32);
													'l64: loop {
														'b70: {
															v231 = v229;
															v232 = and_r(v228, v231);
															v233 = any(&v232);
															if v233 {
																v246 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v232, a0, a4, v210);
																v247 = fla((cx.fp as u64).wrapping_add(38144), 80);
																i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v232, a0, v246);
																v249 = fla((cx.fp as u64).wrapping_add(50176), 80);
																cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(50176), &v232, 80);
																v251 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v232, v247, v210, splat(v230 as u32));
																v252 = 8u32.wrapping_mul(v230);
																v253 = add_r(v183, splat(v252 as u32));
																v256 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v232, v253), 1);
																v259 = bsl_r(v232, eq64(v251, v256), v229);
																v262 = v259;
																break 'b70;
															} else {
																v262 = v229;
																break 'b70;
															}
														}
														v263 = bsl_r(v228, v262, v229);
														v264 = bic_r(v228, v211);
														v265 = any(&v264);
														if v265 {
															v267 = v230.wrapping_add(1u32);
															if v265 {
																if ((v267 < 4u32)) {
																	(v228, v229, v230) = (v264, v263, v267);
																	continue 'l64;
																} else {
																	v235 = v263;
																	break 'b65;
																}
															} else {
																v235 = v263;
																break 'b65;
															}
														} else {
															v235 = v263;
															break 'b65;
														}
													}
												} else {
													v235 = splat(if true { u32::MAX } else { 0 });
													break 'b65;
												}
											}
											v236 = bic_r(v222, v211);
											v237 = v235;
											v238 = and_r(v236, v237);
											v239 = bsl_r(v238, splat(if false { u32::MAX } else { 0 }), v212);
											v240 = orr_r(v211, v238);
											v241 = bic_r(v222, v240);
											v242 = any(&v241);
											if v242 {
												v275 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v241, v181);
												(v209, v210, v211, v212) = (v241, v275, v240, v239);
												continue 'l45;
											} else {
												(v215, v216) = (v240, v239);
												break 'b57;
											}
										} else {
											(v215, v216) = (v211, v212);
											break 'b57;
										}
									} else {
										(v215, v216) = (v211, v212);
										break 'b57;
									}
								}
								v217 = bic_r(v115, v215);
								v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v216);
								v96 = v218;
								break 'b15;
							}
						} else {
							v96 = v114;
							break 'b15;
						}
					}
				} else {
					v96 = v114;
					break 'b15;
				}
			} else {
				v96 = v29;
				break 'b15;
			}
		}
		return v96;
	}
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id70d20ace0ce8972(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(244u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i31b05b456dad48e1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i5c54c8c1e928bde0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `wv_pcol`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id760f34f97fcff89(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(268u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 2]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(284u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id76d4e68c49b1dbd(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<2, 4>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 2]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 2]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 2]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i39e415bfa715c526(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

