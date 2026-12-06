//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58b403c4e032f0a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v166: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v188: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v180: u32;
	let mut v206: u32;
	let mut v201: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v233: u32;
	let mut v259: u32;
	let mut v254: u32;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v272: u32;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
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
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v453: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u32;
	let mut v459: u32;
	let mut v463: u32;
	let mut v445: u32;
	let mut v471: u32;
	let mut v466: u32;
	let mut v473: u32;
	let mut v474: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v484: u32;
	let mut v487: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v493: u64;
	let mut v506: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v510: u32;
	let mut v512: u32;
	let mut v516: u32;
	let mut v498: u32;
	let mut v519: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v532: u32;
	let mut v535: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v541: u64;
	let mut v546: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v97 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v102 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v97, splat(v102 as u32));
			v104 = v103;
			v105 = bic_r(v13, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v109 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v110 = (v109 != 0u32);
					if v110 {
						v125 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v123 = bsl_r(v105, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
						v125 = v123;
						break 'b8;
					}
				}
				v126 = bsl_r(v105, v125, v103);
				v113 = v126;
				break 'b7;
			} else {
				v113 = v103;
				break 'b7;
			}
		}
		v114 = v113;
		v115 = and_r(v13, v114);
		v116 = bic_r(v13, v115);
		v117 = any(&v116);
		if v117 {
			'b15: {
				v128 = v86.wrapping_add(16u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v129.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v135 = v83.wrapping_add(52u64);
						v136 = (((v135 as u64)) as *const u32).read_unaligned();
						v137 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v136);
						v139 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v141 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v145 = v139.wrapping_add(128u32.wrapping_mul(v141.wrapping_mul(8u32).wrapping_add(0u32)));
						if v117 {
							v153 = 0u32;
							'l16: loop {
								v155 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v156 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v155);
								v157 = 4u32.wrapping_mul(v153);
								v160 = v156.wrapping_add(((344u32.wrapping_add(v157) as u64)));
								v161 = (((v135 as u64)) as *const u32).read_unaligned();
								v162 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v161);
								v166 = (((v162.wrapping_add(((v145.wrapping_add(v157) as u64))) as u64)) as *const u32).read_unaligned();
								(((v160 as u64)) as *mut u32).write_unaligned(v166);
								if v117 {
									v180 = v153.wrapping_add(1u32);
									if v117 {
										if ((v180 < 32u32)) {
											v153 = v180;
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
					v169 = v83.wrapping_add(20u64);
					v170 = (((v169 as u64)) as *const u32).read_unaligned();
					v171 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v170);
					v172 = (((v169 as u64)) as *const u32).read_unaligned();
					v173 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v172);
					v175 = (((v173.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v171, v175);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v148 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v188 = v83.wrapping_add(52u64);
						v189 = (((v188 as u64)) as *const u32).read_unaligned();
						v190 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v189);
						v192 = (((v190.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v194 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v198 = v192.wrapping_add(128u32.wrapping_mul(v194.wrapping_mul(8u32).wrapping_add(1u32)));
						if v117 {
							v206 = 0u32;
							'l27: loop {
								v208 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v209 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v208);
								v210 = 4u32.wrapping_mul(v206);
								v213 = v209.wrapping_add(((344u32.wrapping_add(v210) as u64)));
								v214 = (((v188 as u64)) as *const u32).read_unaligned();
								v215 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v214);
								v219 = (((v215.wrapping_add(((v198.wrapping_add(v210) as u64))) as u64)) as *const u32).read_unaligned();
								(((v213 as u64)) as *mut u32).write_unaligned(v219);
								if v117 {
									v233 = v206.wrapping_add(1u32);
									if v117 {
										if ((v233 < 32u32)) {
											v206 = v233;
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
					v222 = v83.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v225);
					v228 = (((v226.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v224, v228);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v201 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v201.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v241 = v83.wrapping_add(52u64);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v242);
						v245 = (((v243.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v247 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v251 = v245.wrapping_add(128u32.wrapping_mul(v247.wrapping_mul(8u32).wrapping_add(2u32)));
						if v117 {
							v259 = 0u32;
							'l40: loop {
								v261 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v262 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v261);
								v263 = 4u32.wrapping_mul(v259);
								v266 = v262.wrapping_add(((344u32.wrapping_add(v263) as u64)));
								v267 = (((v241 as u64)) as *const u32).read_unaligned();
								v268 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v267);
								v272 = (((v268.wrapping_add(((v251.wrapping_add(v263) as u64))) as u64)) as *const u32).read_unaligned();
								(((v266 as u64)) as *mut u32).write_unaligned(v272);
								if v117 {
									v286 = v259.wrapping_add(1u32);
									if v117 {
										if ((v286 < 32u32)) {
											v259 = v286;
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
					v275 = v83.wrapping_add(28u64);
					v276 = (((v275 as u64)) as *const u32).read_unaligned();
					v277 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v276);
					v278 = (((v275 as u64)) as *const u32).read_unaligned();
					v279 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v277, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v254 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v254.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v83.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v117 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v117 {
									v339 = v312.wrapping_add(1u32);
									if v117 {
										if ((v339 < 32u32)) {
											v312 = v339;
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
					v328 = v83.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v329);
					v331 = (((v328 as u64)) as *const u32).read_unaligned();
					v332 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v330, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v83.wrapping_add(52u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v117 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v368 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v117 {
									v392 = v365.wrapping_add(1u32);
									if v117 {
										if ((v392 < 32u32)) {
											v365 = v392;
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
					v381 = v83.wrapping_add(36u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v382);
					v384 = (((v381 as u64)) as *const u32).read_unaligned();
					v385 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v383, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v83.wrapping_add(52u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v117 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v421 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v117 {
									v445 = v418.wrapping_add(1u32);
									if v117 {
										if ((v445 < 32u32)) {
											v418 = v445;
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
					v434 = v83.wrapping_add(40u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v435);
					v437 = (((v434 as u64)) as *const u32).read_unaligned();
					v438 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v436, v440);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v453 = v83.wrapping_add(52u64);
						v454 = (((v453 as u64)) as *const u32).read_unaligned();
						v455 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v454);
						v457 = (((v455.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v459 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v463 = v457.wrapping_add(128u32.wrapping_mul(v459.wrapping_mul(8u32).wrapping_add(6u32)));
						if v117 {
							v471 = 0u32;
							'l92: loop {
								v473 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v474 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v473);
								v475 = 4u32.wrapping_mul(v471);
								v478 = v474.wrapping_add(((344u32.wrapping_add(v475) as u64)));
								v479 = (((v453 as u64)) as *const u32).read_unaligned();
								v480 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v479);
								v484 = (((v480.wrapping_add(((v463.wrapping_add(v475) as u64))) as u64)) as *const u32).read_unaligned();
								(((v478 as u64)) as *mut u32).write_unaligned(v484);
								if v117 {
									v498 = v471.wrapping_add(1u32);
									if v117 {
										if ((v498 < 32u32)) {
											v471 = v498;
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
					v487 = v83.wrapping_add(44u64);
					v488 = (((v487 as u64)) as *const u32).read_unaligned();
					v489 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v488);
					v490 = (((v487 as u64)) as *const u32).read_unaligned();
					v491 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v490);
					v493 = (((v491.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v489, v493);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v466 = (((v128 as u64)) as *const u32).read_unaligned();
			if ((((v466.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v506 = v83.wrapping_add(52u64);
					v507 = (((v506 as u64)) as *const u32).read_unaligned();
					v508 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v507);
					v510 = (((v508.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v512 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v516 = v510.wrapping_add(128u32.wrapping_mul(v512.wrapping_mul(8u32).wrapping_add(7u32)));
					if v117 {
						v519 = 0u32;
						'l104: loop {
							v521 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v522 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v521);
							v523 = 4u32.wrapping_mul(v519);
							v526 = v522.wrapping_add(((344u32.wrapping_add(v523) as u64)));
							v527 = (((v506 as u64)) as *const u32).read_unaligned();
							v528 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v527);
							v532 = (((v528.wrapping_add(((v516.wrapping_add(v523) as u64))) as u64)) as *const u32).read_unaligned();
							(((v526 as u64)) as *mut u32).write_unaligned(v532);
							if v117 {
								v546 = v519.wrapping_add(1u32);
								if v117 {
									if ((v546 < 32u32)) {
										v519 = v546;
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
				v535 = v83.wrapping_add(48u64);
				v536 = (((v535 as u64)) as *const u32).read_unaligned();
				v537 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v536);
				v538 = (((v535 as u64)) as *const u32).read_unaligned();
				v539 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v538);
				v541 = (((v539.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v537, v541);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58fa28d5c150ab61(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: i32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v170: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v163: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v227: u64;
	let mut v207: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v224: R<1>;
	let mut v243: u64;
	let mut v255: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v388: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v390: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v405: u32;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v413: bool;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v392: u32;
	let mut v393: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v433: u32;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v321: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: u64;
	let mut v334: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v349: u32;
	let mut v380: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: u64;
	let mut v506: R<1>;
	let mut v352: u32;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: R<2>;
	let mut v543: u64;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v551: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (cx.fp as u64).wrapping_add(7936);
		v36 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (cx.fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (cx.fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (cx.fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (cx.fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v87 = fla((cx.fp as u64).wrapping_add(10240), 24);
		idc851d5467d4dbc0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v35);
		v89 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v95 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(10240).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
		v96 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v97 = fla((cx.fp as u64).wrapping_add(11776), 24);
		idc851d5467d4dbc0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v51);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(11776).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = splat(if v85 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v72 {
					v117 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
					v110 = v117;
					break 'b16;
				} else {
					v110 = splat(if v72 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v110 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v111 = v110;
		v112 = bic_r(v3, v111);
		v113 = bsl_r(v112, splat(0u32 as u32), v102);
		if v72 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v72;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
			v127 = v124;
			break 'b24;
		} else {
			v127 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v129 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v130 = (v129 as u32);
	(v132, v133, v134) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v135 = any(&v132);
			if v135 {
				v138 = clt_r(v133, v106);
				v139 = and_r(v132, v138);
				v140 = any(&v139);
				if v140 {
					'b35: {
						v143 = i1c482b38e76d919a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v139, splat64(a0 as u64), v86, v133);
						v144 = cne_r(v143, splat(4294967295u32 as u32));
						v145 = v144;
						v146 = and_r(v139, v145);
						v147 = any(&v146);
						if v147 {
							v150 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v151 = ic5d27441df188845(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v146, splat64(a0 as u64), a1, a2, v143, v150);
							v153 = bsl_r(v146, cne_r(v151, splat((0i64 as i32) as u32)), v144);
							v156 = v153;
							break 'b35;
						} else {
							v156 = v144;
							break 'b35;
						}
					}
					v157 = v156;
					v158 = bic_r(v139, v157);
					v161 = bsl_r(v139, add_r(v134, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32))), v134);
					if v140 {
						v163 = add_r(v133, splat(a7 as u32));
						(v132, v133, v134) = (v139, v163, v161);
						continue 'l25;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v161);
						break 'b30;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
					break 'b30;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v113);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b47: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v190 = i761763c061bbf14d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v96, splat64(v51 as u64), v188, v167, v189);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								'b51: {
									if v85 {
										v207 = 1u32;
										break 'b51;
									} else {
										v207 = 0u32;
										break 'b51;
									}
								}
								v209 = bsl_r(v196, add_r(v168, splat(v207 as u32)), v168);
								v210 = v127;
								v211 = and_r(v196, v210);
								v212 = any(&v211);
								if v212 {
									v215 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v217 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v218 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v219 = i17c9de7d604f09a6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v211, a0, v35, v215, v217, v218, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v130);
									v221 = bsl_r(v211, add_r(v169, v219), v169);
									(v202, v203) = (v209, v221);
									break 'b47;
								} else {
									(v202, v203) = (v209, v169);
									break 'b47;
								}
							} else {
								(v202, v203) = (v168, v169);
								break 'b47;
							}
						}
						if v184 {
							v224 = add_r(v167, splat(a7 as u32));
							(v166, v167, v168, v169) = (v183, v224, v202, v203);
							continue 'l30;
						} else {
							(v172, v173) = (v203, v202);
							break 'b38;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b38;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b38;
				}
			}
			'b50: {
				v174 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b54: {
						v227 = a9.wrapping_add(0u64);
						if v72 {
							v238 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a3, v174);
							v241 = v238;
							break 'b54;
						} else {
							v241 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v227 as u64)) as *mut u32).write_unaligned(v241);
						v243 = a9.wrapping_add(4u64);
						if v85 {
							v245 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a5, v175);
							v248 = v245;
							break 'b62;
						} else {
							v248 = 4294967295u32;
							break 'b62;
						}
					}
					(((v243 as u64)) as *mut u32).write_unaligned(v248);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v232 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v233 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v235 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v235 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v251, v252, v253, v254) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v255 = any(&v251);
					if v255 {
						v258 = clt_r(splat(v252 as u32), v106);
						v259 = and_r(v251, v258);
						v260 = any(&v259);
						if v260 {
							'b70: {
								v263 = add_r(splat(v252 as u32), a6);
								v264 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v259, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v267 = clt_r(v263, v106);
								v268 = and_r(v259, v267);
								v269 = bic_r(v259, v267);
								v270 = any(&v268);
								if v270 {
									v273 = i1c482b38e76d919a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, splat64(a0 as u64), v86, v263);
									v276 = v273;
									break 'b70;
								} else {
									v276 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v277 = bsl_r(v269, splat(4294967295u32 as u32), v276);
								v279 = cne_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v259, v279);
								v281 = bic_r(v259, v279);
								v282 = any(&v280);
								if v282 {
									v284 = ic5d27441df188845(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v280, splat64(a0 as u64), a1, a2, v277, v264);
									v287 = v284;
									break 'b78;
								} else {
									v287 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v288 = bsl_r(v281, splat((0i64 as i32) as u32), v287);
								v289 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v290 = cne_r(v288, splat((0i64 as i32) as u32));
								v291 = v290;
								v292 = bic_r(v259, v291);
								v293 = bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32));
								v294 = fla((cx.fp as u64).wrapping_add(16896), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v293, a6, a7, a8);
								v296 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v259, 8);
								v299 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v303 = and_r(v290, ceq_r(v288, splat(v130 as u32)));
								v304 = bic_r(v259, v303);
								v305 = bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32));
								v306 = fla((cx.fp as u64).wrapping_add(17408), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v305, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v259, 8);
								v312 = and_r(v290, splat(if ((v232 != 4294967295u32)) { u32::MAX } else { 0 }));
								v313 = and_r(v259, v312);
								v314 = any(&v313);
								if v314 {
									'b90: {
										if v314 {
											v342 = a1.wrapping_add(32u64);
											v343 = (((v342 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v343)) {
												v321 = 0u32;
												'l95: loop {
													v322 = add_r(splat(v232 as u32), v253);
													v323 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v324 = add_r(v322, v323);
													v325 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
													v326 = i0b984359b2555884(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v313, a0, v325, v277, v321);
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v313, a3, v324, v321, v326);
													if v314 {
														v349 = v321.wrapping_add(1u32);
														if v314 {
															v352 = (((v342 as u64)) as *const u32).read_unaligned();
															if ((v349 < v352)) {
																v321 = v349;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v329 = add_r(splat(v232 as u32), v253);
									v330 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v331 = add_r(v329, v330);
									v333 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v334 = mul_r(splat(4u32 as u32), v331);
									{ let i = words1(v334); stj_u32(v313, v288, |j| ((0u64.wrapping_add((v333 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v313, a3, v331, v288);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v318 = and_r(v259, v303);
								v319 = any(&v318);
								if v319 {
									v358 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v359 = add_r(v254, v358);
									v360 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v362 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v363 = i0b984359b2555884(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v318, a0, v360, v277, v362);
									v365 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v359));
									{ let i = words1(v365); stj_u64(v318, v363, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v371 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v372 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v374 = bsl_r(v259, add_r(v253, v372), v253);
							v375 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v376 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v378 = bsl_r(v259, add_r(v254, v376), v254);
							if v260 {
								v380 = v252.wrapping_add(a7);
								(v251, v252, v253, v254) = (v259, v380, v374, v378);
								continue 'l55;
							} else {
								(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v374, v378);
								break 'b65;
							}
						} else {
							(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v253, v254);
							break 'b65;
						}
					} else {
						(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v253, v254);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v388 = any(&v383);
						if v388 {
							v396 = clt_r(splat(v384 as u32), v113);
							v397 = and_r(v383, v396);
							v398 = any(&v397);
							if v398 {
								'b79: {
									v401 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v397, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v403 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v405 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v407 = i761763c061bbf14d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, splat64(a0 as u64), v96, splat64(v51 as u64), v405, add_r(splat(v384 as u32), a6), v401);
									{ let i = words1(iota(0)); stj_u32(v397, v407, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v410 = ceq_r(v409, splat((1i64 as i32) as u32));
									v412 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v413 = (v412 != 0u32);
									v414 = and_r(v410, splat(1));
									v417 = cne_r(v414, splat(((v413 as i32)) as u32));
									v418 = bic_r(v397, v417);
									v420 = bsl_r(v418, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v421 = v127;
									v422 = and_r(v397, v421);
									v423 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v426 = and_r(v127, cne_r(v423, splat((0i64 as i32) as u32)));
									v427 = and_r(v397, v426);
									v428 = bic_r(v397, v426);
									v429 = any(&v427);
									if v429 {
										v433 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v435 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v436 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v438 = i548538237038e61f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v427, a0, v35, v433, v435, v436, v420, 0u64, 0u32, 0u64, 0u32, v130);
										v441 = v438;
										break 'b79;
									} else {
										v441 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v443 = bsl_r(v428, splat(0u32 as u32), v441);
									v444 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v85 {
										v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v448 = bsl_r(v397, cne_r(v446, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v451 = v448;
										break 'b87;
									} else {
										v451 = splat(if v85 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v452 = v451;
									v453 = bic_r(v397, v452);
									v454 = bsl_r(v453, splat(0u32 as u32), splat(1u32 as u32));
									v455 = fla((cx.fp as u64).wrapping_add(16896), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, v454, a6, a7, a8);
									v457 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v397, 8);
									v460 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v461 = v443;
									v462 = fla((cx.fp as u64).wrapping_add(17408), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, v461, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v397, 8);
									v466 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v467 = v420;
									v470 = ceq_r(v467, splat(v130 as u32));
									v471 = bic_r(v397, v470);
									v472 = bsl_r(v471, splat(0u32 as u32), v461);
									v473 = fla((cx.fp as u64).wrapping_add(17920), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, v472, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v397, 8);
									if v85 {
										v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v480 = bsl_r(v397, cne_r(v478, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v483 = v480;
										break 'b97;
									} else {
										v483 = splat(if v85 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v484 = v483;
									v485 = and_r(v397, v484);
									v486 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
									v489 = and_r(v483, cne_r(v486, splat(4294967295u32 as u32)));
									v490 = and_r(v397, v489);
									v491 = any(&v490);
									if v491 {
										v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v494 = add_r(v493, v385);
										v495 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v496 = add_r(v494, v495);
										v497 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v490, a5, v496, 0u32, v497);
										v499 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v500 = add_r(v499, v385);
										v501 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v502 = add_r(v500, v501);
										v503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v505 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v506 = mul_r(splat(4u32 as u32), v502);
										{ let i = words1(v506); stj_u32(v490, v503, |j| ((0u64.wrapping_add((v505 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v490, a5, v502, v503);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v516 = cne_r(v461, splat(0u32 as u32));
									v517 = and_r(v397, v516);
									v518 = any(&v517);
									if v518 {
										'b114: {
											v521 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v523 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v524 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v232 != 4294967295u32)) {
												v543 = a3;
												break 'b114;
											} else {
												v543 = 0u64;
												break 'b114;
											}
										}
										v544 = add_r(splat(v232 as u32), v386);
										v545 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v546 = add_r(v544, v545);
										v547 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v549 = i68bd34f968b254fa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v517, a0, v35, v521, v523, v524, v467, v543, v546, a4, add_r(v387, v547), v130);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v528 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v529 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v531 = bsl_r(v397, add_r(v385, v529), v385);
								v532 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v533 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v535 = bsl_r(v397, add_r(v386, v533), v386);
								v536 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v537 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v539 = bsl_r(v397, add_r(v387, v537), v387);
								if v398 {
									v551 = v384.wrapping_add(a7);
									(v383, v384, v385, v386, v387) = (v397, v551, v531, v535, v539);
									continue 'l65;
								} else {
									v390 = v539;
									break 'b73;
								}
							} else {
								v390 = v387;
								break 'b73;
							}
						} else {
							v390 = v387;
							break 'b73;
						}
					}
					v392 = (words1(v390)[first(&v3) & 7] as u32);
					v393 = i557d7a1fc2154f22(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v392, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

