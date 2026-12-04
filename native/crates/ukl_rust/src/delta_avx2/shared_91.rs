//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic84dba232c1ae604(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v200: u32;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v196: R<1>;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u32;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v320: R<1>;
	let mut v322: R<2>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v333: bool;
	let mut v352: R<1>;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v348: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 41984);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v127);
			v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v133 = 4u32.wrapping_add(v132);
			v134 = (((v81 as u64)) as *const u32).read_unaligned();
			(v137, v138, v139, v140, v141, v142, v143) = (v111, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v144 = any(&v137);
					if v144 {
						v151 = clt_r(v138, splat(v130 as u32));
						v152 = and_r(v137, v151);
						v153 = any(&v152);
						if v153 {
							'b21: {
								v157 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v152, splat(v157 as u32), v139);
								v163 = bsl_r(v152, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v138), splat(3u32 as u32)))), v140);
								v166 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v152, v163), 1);
								v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
								v170 = and_r(v152, v169);
								v171 = bic_r(v152, v170);
								v172 = bic_r(v171, v110);
								v173 = any(&v172);
								if v173 {
									v176 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, splat64(v125 as u64), splat64(v128 as u64), v138, v134);
									v177 = v176;
									v178 = and_r(v172, v177);
									v179 = bic_r(v172, v177);
									v180 = and_r(v166, splat(268435455u32 as u32));
									v182 = bsl_r(v178, add_r(v141, v180), v141);
									v184 = bsl_r(v179, add_r(v142, v180), v142);
									v186 = bsl_r(v179, add_r(v143, splat(1u32 as u32)), v143);
									(v189, v190, v191) = (v182, v184, v186);
									break 'b21;
								} else {
									(v189, v190, v191) = (v141, v142, v143);
									break 'b21;
								}
							}
							v192 = bic_r(v152, v110);
							v193 = any(&v192);
							if v193 {
								v196 = bsl_r(v192, add_r(v138, splat(1u32 as u32)), v138);
								(v137, v138, v139, v140, v141, v142, v143) = (v192, v196, v158, v163, v189, v190, v191);
								continue 'l11;
							} else {
								(v146, v147, v148) = (v190, v189, v191);
								break 'b16;
							}
						} else {
							(v146, v147, v148) = (v142, v141, v143);
							break 'b16;
						}
					} else {
						(v146, v147, v148) = (v142, v141, v143);
						break 'b16;
					}
				}
				if v112 {
					'b26: {
						v200 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v200 != 0u32)) {
							v211 = 0u32;
							break 'b26;
						} else {
							v206 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v206);
							v209 = (((v207.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = v209;
							break 'b26;
						}
					}
					v212 = v78.wrapping_add(28u64);
					v213 = (((v212 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v213);
					v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v217 = 4u32.wrapping_mul(v133);
					v222 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v89, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v211 as u32), v146))), R([vdupq_n_u32(0); 1])));
					v224 = ceq_r(v222, R([vdupq_n_u32(0); 1]));
					v225 = and_r(v111, v224);
					v226 = orr_r(v110, v225);
					v227 = bic_r(v111, v226);
					v228 = any(&v227);
					if v228 {
						v234 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v227, v89, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v216 as u32), v147))), R([vdupq_n_u32(0); 1])));
						v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
						v237 = and_r(v227, v236);
						v238 = orr_r(v226, v237);
						v239 = bic_r(v227, v238);
						v240 = any(&v239);
						if v240 {
							v244 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v245 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v244);
							i4269fbcdd19f0c9e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v125, v128, v245, v130, v134, 2u32);
							v248 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v248);
							v250 = (((v212 as u64)) as *const u32).read_unaligned();
							v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v250);
							v253 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v253);
							(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v239, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v216 as u32), splat(v43 as u32), splat(v43 as u32), splat(v211 as u32));
							'l31: loop {
								'b36: {
									v267 = any(&v257);
									if v267 {
										v273 = clt_r(v258, splat(v130 as u32));
										v274 = and_r(v257, v273);
										v275 = any(&v274);
										if v275 {
											'b43: {
												v278 = v128.wrapping_add(324u64);
												v279 = (((v278 as u64)) as *const u32).read_unaligned();
												v280 = bsl_r(v274, splat(v279 as u32), v259);
												v285 = bsl_r(v274, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v280, v258), splat(3u32 as u32)))), v260);
												v288 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v274, v285), 1);
												v291 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v288.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
												v292 = and_r(v274, v291);
												v293 = bic_r(v274, v292);
												v294 = bic_r(v293, v238);
												v295 = any(&v294);
												if v295 {
													'b44: {
														v298 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v294, splat64(v125 as u64), splat64(v128 as u64), v258, v134);
														v299 = v298;
														v300 = and_r(v294, v299);
														v301 = bic_r(v294, v299);
														v302 = any(&v300);
														if v302 {
															v314 = (((v278 as u64)) as *const u32).read_unaligned();
															v315 = bsl_r(v300, splat(v314 as u32), v261);
															v320 = bsl_r(v300, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v315, v258), splat(3u32 as u32)))), v262);
															v322 = add64(splat64(v128 as u64), cat_w(v320, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v320); stj_u32(v300, orr_r(splat(536870912u32 as u32), v263), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v327 = bsl_r(v300, add_r(v263, and_r(v288, splat(268435455u32 as u32))), v263);
															(v330, v331, v332) = (v315, v320, v327);
															break 'b44;
														} else {
															(v330, v331, v332) = (v261, v262, v263);
															break 'b44;
														}
													}
													v333 = any(&v301);
													if v333 {
														v335 = (((v278 as u64)) as *const u32).read_unaligned();
														v336 = bsl_r(v301, splat(v335 as u32), v264);
														v341 = bsl_r(v301, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v336, v258), splat(3u32 as u32)))), v265);
														v343 = add64(splat64(v128 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v341); stj_u32(v301, orr_r(splat(536870912u32 as u32), v266), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v348 = bsl_r(v301, add_r(v266, and_r(v288, splat(268435455u32 as u32))), v266);
														(v305, v306, v307, v308, v309, v310) = (v330, v331, v332, v336, v341, v348);
														break 'b43;
													} else {
														(v305, v306, v307, v308, v309, v310) = (v330, v331, v332, v264, v265, v266);
														break 'b43;
													}
												} else {
													(v305, v306, v307, v308, v309, v310) = (v261, v262, v263, v264, v265, v266);
													break 'b43;
												}
											}
											v311 = bic_r(v274, v238);
											v312 = any(&v311);
											if v312 {
												v352 = bsl_r(v311, add_r(v258, splat(1u32 as u32)), v258);
												(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v311, v352, v280, v285, v305, v306, v307, v308, v309, v310);
												continue 'l31;
											} else {
												(v269, v270) = (v310, v307);
												break 'b36;
											}
										} else {
											(v269, v270) = (v266, v263);
											break 'b36;
										}
									} else {
										(v269, v270) = (v266, v263);
										break 'b36;
									}
								}
								if v240 {
									(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v269)[last(&v239)] as u32));
									(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
									(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v270)[last(&v239)] as u32));
									(((v251.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
									v363 = v254.wrapping_add(336u64);
									v364 = cat_w(v148, R([vdupq_n_u32(0); 1]));
									v365 = (((v363 as u64)) as *const u64).read_unaligned();
									(((v363 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v365 as u64), v364))[last(&v239)] as u64));
									return ;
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
	}
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic85b21d9ac649f62(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v38: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	v7 = k;
	v38 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v159 = mul_r(v90, v158);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v163 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v142, 176);
									v166 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v142, v159), 4);
									v167 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v142, v163, v166);
									v169 = lda_u32(add64(v167, splat64(320u64 as u64)), v142);
									v170 = bsl_r(v142, v169, v92);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v92;
									break 'b23;
								}
							}
							v174 = bsl_r(v155, splat(0u32 as u32), v173);
							v175 = (l64(v111)[first(&v101)] as u64);
							v176 = (words1(v174)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v175, a3, v176);
							v178 = bic_r(v101, v59);
							v179 = any(&v178);
							if v179 {
								v182 = bsl_r(v178, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v178, v182, v140, v174);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i369f1a186c31a5d5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic87347ecace45037(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = ieba8c609e78b1600(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, splat(v172 as u32), v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		icba5754249649d7b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic88392ecf9b64fd4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v139: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = fla(cx.fp as u64 + 10496, 4);
		{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v39 = ceq_r(v36, splat(2u32 as u32));
		v40 = v39;
		v41 = and_r(v5, v40);
		v42 = bic_r(v5, v40);
		v43 = any(&v41);
		if v43 {
			v45 = fla(cx.fp as u64 + 10240, 4);
			v46 = idb4fd790d2126a31(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v41, splat64(a0 as u64), a2, v45, v37);
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(v13 as u32);
			break 'b3;
		}
	}
	'b6: {
		v50 = bsl_r(v42, splat(4294967295u32 as u32), v49);
		v52 = cne_r(v50, splat(4294967295u32 as u32));
		v53 = and_r(v5, v52);
		v54 = any(&v53);
		if v54 {
			v56 = i412043ac6d967b48(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v53, a0, a2, v50, a3, a4);
			(v59, v60) = (v53, v56);
			break 'b6;
		} else {
			(v59, v60) = (v12, splat(v13 as u32));
			break 'b6;
		}
	}
	'b11: {
		v61 = bic_r(v5, v59);
		v62 = any(&v61);
		if v62 {
			'b12: {
				v66 = orr_r(ceq_r(v36, splat(1u32 as u32)), v39);
				v67 = and_r(v61, v66);
				v68 = any(&v67);
				if v68 {
					v73 = ifce5528d383ca9aa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a2, false, a3, a4);
					v74 = bsl_r(v67, v73, v60);
					v75 = orr_r(v59, v67);
					(v78, v79) = (v75, v74);
					break 'b12;
				} else {
					(v78, v79) = (v59, v60);
					break 'b12;
				}
			}
			v80 = bic_r(v61, v78);
			v81 = any(&v80);
			if v81 {
				'b17: {
					v84 = ceq_r(v36, splat(7u32 as u32));
					v85 = and_r(v80, v84);
					v86 = bic_r(v80, v84);
					v87 = any(&v85);
					if v87 {
						v90 = fla(cx.fp as u64 + 10240, 4);
						v91 = i6e0abcb5c87c5cbd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v85, a0, a1, a2);
						v92 = v91;
						v93 = bic_r(v85, v92);
						{ let i = words1(iota(0)); stj_u32(v85, bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v98 = any(&v86);
					if v98 {
						'b23: {
							v100 = ceq_r(v36, splat(4u32 as u32));
							v101 = v100;
							v102 = and_r(v86, v101);
							v103 = any(&v102);
							if v103 {
								v115 = add_r(a2, splat(12u32 as u32));
								v118 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v102, v115), 1);
								v122 = bsl_r(v102, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v100);
								v125 = v122;
								break 'b23;
							} else {
								v125 = v100;
								break 'b23;
							}
						}
						'b31: {
							v126 = v125;
							v127 = and_r(v86, v126);
							v128 = bic_r(v86, v126);
							v129 = any(&v127);
							if v129 {
								'b32: {
									v131 = fla(cx.fp as u64 + 10240, 4);
									v132 = ia9df60d3b038a206(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a0, a2, 0u32);
									v133 = ceq_r(v132, R([vdupq_n_u32(0); 1]));
									v134 = v133;
									v135 = and_r(v127, v134);
									v136 = any(&v135);
									if v136 {
										v141 = ia9df60d3b038a206(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v135, a0, a2, 1u32);
										v143 = bsl_r(v135, ceq_r(v141, R([vdupq_n_u32(0); 1])), v133);
										v146 = v143;
										break 'b32;
									} else {
										v146 = v133;
										break 'b32;
									}
								}
								v147 = v146;
								v148 = bic_r(v127, v147);
								{ let i = words1(iota(0)); stj_u32(v127, bsl_r(v148, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v139 = any(&v128);
						if v139 {
							'b37: {
								v154 = orr_r(ceq_r(v36, splat(3u32 as u32)), v100);
								v155 = and_r(v128, v154);
								v156 = bic_r(v128, v154);
								v157 = any(&v155);
								if v157 {
									v160 = fla(cx.fp as u64 + 10240, 4);
									v161 = if38850799fdec554(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, a2, true, 0u64, 0u32);
									v162 = cgt_r(v161, splat(0u32 as u32));
									v163 = add_r(a2, splat(12u32 as u32));
									v166 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v155, v163), 1);
									v170 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v173 = cne_r(and_r(v162, splat(1)), v170);
									v174 = bic_r(v155, v173);
									{ let i = words1(iota(0)); stj_u32(v155, bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v179 = any(&v156);
							if v179 {
								v181 = fla(cx.fp as u64 + 10240, 4);
								v182 = add_r(a2, splat(12u32 as u32));
								v185 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v156, v182), 1);
								v186 = and_r(v185, splat(255u32 as u32));
								v188 = id8348396dbf8bcd0(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(32u32 as u32)));
								v190 = id8348396dbf8bcd0(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(48u32 as u32)));
								v191 = ib3f1a1786111700a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, v186, v188, v190);
								v192 = v191;
								v193 = bic_r(v156, v192);
								{ let i = words1(iota(0)); stj_u32(v156, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b22;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b28: {
					v106 = fla(cx.fp as u64 + 10240, 4);
					v107 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(8 * r))));
					v108 = ceq_r(v107, splat(1u32 as u32));
					v111 = and_r(v108, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
					v112 = and_r(v80, v111);
					v113 = any(&v112);
					if v113 {
						i4e9d7176605d0c6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v112, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(8 * r))));
				v202 = bsl_r(v80, v201, v79);
				v71 = v202;
				break 'b11;
			} else {
				v71 = v79;
				break 'b11;
			}
		} else {
			v71 = v60;
			break 'b11;
		}
	}
	return v71;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8b831dd8c9a6709(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v53: bool;
	let mut v62: i32;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v199: R<1>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v298: bool;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v250: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v252: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v314: u32;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v268: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v543: u32;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v442: u32;
	let mut v443: u32;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v535: u32;
	let mut v479: R<1>;
	let mut v485: R<1>;
	let mut v483: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v532: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v513: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v529: R<2>;
	v10 = k;
	v40 = 0u32;
	v53 = false;
	v62 = 0i32;
	v63 = (l64(a3)[first(&v10)] as u64);
	v65 = eq64(a3, splat64(v63 as u64));
	v66 = bic_r(v10, v65);
	v67 = any(&v66);
	if v67 {
		v69 = (cx.fp as u64 + 7936);
		v70 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v72 = (cx.fp as u64 + 41472);
		{ let f = [(v72 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v70 as u64) as *mut u8, 176); }
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v69 as u64) as *mut u8, 176); }
		v75 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v77 = ceq_r(v75, splat(4294967295u32 as u32));
		v78 = and_r(v10, v77);
		v79 = bic_r(v10, v78);
		v80 = any(&v79);
		if v80 {
			'b7: {
				v84 = (words1(v75)[first(&v79)] as u32);
				v85 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v79, a5, a3, v84);
				v87 = lda_u32(add64(a3, splat64(12u64 as u64)), v79);
				v92 = bsl_w(v79, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v75, v87), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v79);
				v98 = bsl_w(v79, add64(splat64(a2 as u64), cat_w(mul_r(v75, v94), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v104 = mul64(cat_w(mul_r(v75, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v106 = bsl_w(v79, add64(splat64(a4 as u64), v104), splat64(a4 as u64));
				v108 = bsl_w(v79, add64(splat64(a5 as u64), v104), splat64(a5 as u64));
				v111 = add_r(mul_r(sub_r(splat(a27 as u32), v85), splat(8u32 as u32)), a28);
				v112 = lda_u32(a3, v79);
				v117 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(0u32 as u32), v112), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v79);
				v118 = cge_r(v111, v117);
				v119 = v118;
				v120 = bic_r(v79, v119);
				v121 = any(&v120);
				if v121 {
					v125 = lda_u32(add64(v108, splat64(360u64 as u64)), v120);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = bic_r(v120, v127);
					v130 = lda_u32(add64(v108, splat64(364u64 as u64)), v128);
					v133 = bsl_r(v120, orr_r(v126, cne_r(v130, splat(0u32 as u32))), v118);
					v136 = v133;
					break 'b7;
				} else {
					v136 = v118;
					break 'b7;
				}
			}
			v137 = v136;
			v138 = and_r(v79, v137);
			v139 = orr_r(v78, v138);
			v140 = bic_r(v79, v139);
			v141 = any(&v140);
			if v141 {
				'b14: {
					v144 = lda_u32(add64(v92, splat64(0u64 as u64)), v140);
					v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v69, v144);
					v147 = lda_u32(add64(v92, splat64(4u64 as u64)), v140);
					v148 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v140, v69, v147);
					v150 = lda_u32(add64(v98, splat64(12u64 as u64)), v140);
					v152 = lda_u32(add64(v98, splat64(8u64 as u64)), v140);
					v154 = lda_u32(add64(v148, splat64(320u64 as u64)), v140);
					v156 = ceq_r(v152, splat(4u32 as u32));
					v157 = and_r(v140, v156);
					v158 = any(&v157);
					if v158 {
						v162 = lda_u32(add64(v148, splat64(352u64 as u64)), v157);
						v163 = ceq_r(v162, splat(0u32 as u32));
						v164 = v163;
						v165 = bic_r(v157, v164);
						v167 = lda_u32(add64(v148, splat64(356u64 as u64)), v165);
						v170 = orr_r(v163, cne_r(v167, splat(0u32 as u32)));
						v171 = and_r(v157, v170);
						v172 = orr_r(v139, v171);
						v173 = bic_r(v157, v172);
						v174 = any(&v173);
						if v174 {
							v182 = lda_u32(add64(v148, splat64(364u64 as u64)), v173);
							v184 = lda_u32(add64(v148, splat64(368u64 as u64)), v173);
							(v187, v188, v189, v190) = (v173, splat(0u32 as u32), splat(v40 as u32), splat(v40 as u32));
							'l15: loop {
								v191 = any(&v187);
								if v191 {
									v194 = clt_r(v188, v154);
									v195 = and_r(v187, v194);
									v196 = any(&v195);
									if v196 {
										'b31: {
											v199 = mul_r(splat(8u32 as u32), v188);
											v204 = add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v199, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v205 = lda_u32(v204, v195);
											v211 = lda_u32(add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v199, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v195);
											v212 = cne_r(v211, splat(0u32 as u32));
											v213 = ceq_r(v182, splat(1u32 as u32));
											v215 = and_r(v213, ceq_r(v205, splat(1u32 as u32)));
											v216 = v215;
											v217 = and_r(v195, v216);
											v223 = lda_u32(add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v199, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v217);
											v226 = and_r(v215, ceq_r(v223, v184));
											v227 = and_r(v195, v226);
											v228 = bic_r(v195, v226);
											v229 = any(&v227);
											if v229 {
												v233 = ceq_r(v212, R([vdupq_n_u32(0); 1]));
												v234 = and_r(v227, v233);
												v235 = bic_r(v227, v233);
												v236 = bsl_r(v234, splat(5u32 as u32), v189);
												v239 = cle_r(sub_r(splat(4294967295u32 as u32), v211), v184);
												v240 = and_r(v235, v239);
												v241 = bic_r(v235, v239);
												v243 = bsl_r(v241, splat(7u32 as u32), bsl_r(v240, splat(2u32 as u32), v190));
												v244 = bsl_r(v235, v243, v236);
												sta_u32(v204, v227, v244);
												(v248, v249) = (v244, v243);
												break 'b31;
											} else {
												(v248, v249) = (v189, v190);
												break 'b31;
											}
										}
										'b41: {
											v250 = any(&v228);
											if v250 {
												v252 = ceq_r(v182, splat(2u32 as u32));
												v256 = and_r(and_r(v252, ceq_r(v205, splat(3u32 as u32))), v212);
												v257 = and_r(v228, v256);
												v258 = any(&v257);
												if v258 {
													sta_u32(v204, v257, splat(6u32 as u32));
													break 'b41;
												} else {
													break 'b41;
												}
											} else {
												break 'b41;
											}
										}
										v261 = bic_r(v195, v172);
										v262 = any(&v261);
										if v262 {
											v268 = bsl_r(v261, add_r(v188, splat(1u32 as u32)), v188);
											(v187, v188, v189, v190) = (v261, v268, v248, v249);
											continue 'l15;
										} else {
											v177 = v172;
											break 'b14;
										}
									} else {
										v177 = v172;
										break 'b14;
									}
								} else {
									v177 = v172;
									break 'b14;
								}
							}
						} else {
							v177 = v172;
							break 'b14;
						}
					} else {
						v177 = v139;
						break 'b14;
					}
				}
				v178 = bic_r(v140, v177);
				v179 = any(&v178);
				if v179 {
					'b25: {
						if v179 {
							(v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (0u32, splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(v40 as u32), splat(if v53 { u32::MAX } else { 0 }), splat(if v53 { u32::MAX } else { 0 }), splat(v62 as u32), splat64(0u64 as u64));
							'l24: loop {
								(v289, v290, v291, v292, v293, v294, v295, v296, v297) = (v178, splat(0u32 as u32), v274, v275, v276, v277, splat(0u32 as u32), v278, splat(0u32 as u32));
								'l28: loop {
									'b38: {
										v298 = any(&v289);
										if v298 {
											v309 = clt_r(v290, v154);
											v310 = and_r(v289, v309);
											v311 = any(&v310);
											if v311 {
												'b48: {
													v314 = (words1(v150)[first(&v310)] as u32);
													v315 = (words1(v152)[first(&v310)] as u32);
													v316 = i49fff5778159cde1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v310, v145, v148, v290, v314, v315);
													v318 = cne_r(v316, splat(v273 as u32));
													v319 = and_r(v310, v318);
													v320 = bic_r(v310, v319);
													v321 = bic_r(v320, v177);
													v322 = any(&v321);
													if v322 {
														v331 = lda_u32(add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v290), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v321);
														v333 = bsl_r(v321, cne_r(v331, splat(6u32 as u32)), v291);
														v334 = v333;
														v335 = and_r(v321, v334);
														v336 = bic_r(v321, v334);
														v338 = bsl_r(v336, splat(0u32 as u32), bsl_r(v335, splat(1u32 as u32), v292));
														v339 = ceq_r(v331, splat(6u32 as u32));
														v341 = orr_r(v339, ceq_r(v331, splat(7u32 as u32)));
														v342 = bsl_r(v321, v341, v293);
														v343 = v342;
														v344 = and_r(v321, v343);
														v345 = bic_r(v321, v343);
														v347 = bsl_r(v345, splat(0u32 as u32), bsl_r(v344, splat(1u32 as u32), v294));
														v350 = bsl_r(v321, add_r(v295, add_r(v338, v347)), v295);
														v351 = bsl_r(v321, v341, v296);
														v352 = v351;
														v353 = and_r(v321, v352);
														v355 = bsl_r(v353, add_r(v297, splat(1u32 as u32)), v297);
														(v358, v359, v360, v361, v362, v363, v364) = (v333, v338, v342, v347, v350, v351, v355);
														break 'b48;
													} else {
														(v358, v359, v360, v361, v362, v363, v364) = (v291, v292, v293, v294, v295, v296, v297);
														break 'b48;
													}
												}
												v365 = bic_r(v310, v177);
												v366 = any(&v365);
												if v366 {
													v369 = bsl_r(v365, add_r(v290, splat(1u32 as u32)), v290);
													(v289, v290, v291, v292, v293, v294, v295, v296, v297) = (v365, v369, v358, v359, v360, v361, v362, v363, v364);
													continue 'l28;
												} else {
													(v300, v301, v302, v303, v304, v305, v306) = (v364, v362, v358, v359, v360, v361, v363);
													break 'b38;
												}
											} else {
												(v300, v301, v302, v303, v304, v305, v306) = (v297, v295, v291, v292, v293, v294, v296);
												break 'b38;
											}
										} else {
											(v300, v301, v302, v303, v304, v305, v306) = (v297, v295, v291, v292, v293, v294, v296);
											break 'b38;
										}
									}
									'b51: {
										if v179 {
											'b54: {
												v372 = and_r(v178, v156);
												v373 = any(&v372);
												if v373 {
													sta_u32(add64(v148, splat64(((448u32.wrapping_add(4u32.wrapping_mul(v273)) as u64)) as u64)), v372, v300);
													break 'b54;
												} else {
													break 'b54;
												}
											}
											v390 = ceq_r(v301, splat(0u32 as u32));
											v391 = and_r(v178, v390);
											v392 = bic_r(v178, v391);
											v393 = bic_r(v392, v177);
											v394 = any(&v393);
											if v394 {
												v400 = lda_u32(add64(v92, splat64((((2u32.wrapping_add(v273) as u64)).wrapping_mul(4u64)) as u64)), v393);
												v401 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v393, v69, v400);
												v402 = (words1(v301)[first(&v393)] as u32);
												v403 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v393, v401, v402);
												v405 = ceq_r(v403, splat(4294967295u32 as u32));
												v406 = and_r(v393, v405);
												v407 = bic_r(v393, v405);
												v409 = bsl_r(v407, v403, bsl_r(v406, splat(268435455u32 as u32), v279));
												if v394 {
													(v412, v413, v414, v415, v416, v417) = (v280, v281, 0u32, v282, v409, v283);
													'l65: loop {
														(v421, v422, v423, v424, v425, v426, v427) = (v393, splat(0u32 as u32), v412, v413, v415, v416, v417);
														'l66: loop {
															'b71: {
																v428 = any(&v421);
																if v428 {
																	v437 = clt_r(v422, v154);
																	v438 = and_r(v421, v437);
																	v439 = any(&v438);
																	if v439 {
																		'b78: {
																			v442 = (words1(v150)[first(&v438)] as u32);
																			v443 = (words1(v152)[first(&v438)] as u32);
																			v444 = i49fff5778159cde1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v438, v145, v148, v422, v442, v443);
																			v446 = cne_r(v444, splat(v273 as u32));
																			v447 = and_r(v438, v446);
																			v448 = bic_r(v438, v447);
																			v449 = bic_r(v448, v177);
																			v450 = any(&v449);
																			if v450 {
																				'b81: {
																					v453 = mul_r(splat(8u32 as u32), v422);
																					v459 = lda_u32(add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v453, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v449);
																					v461 = bsl_r(v449, cne_r(v459, splat(6u32 as u32)), v423);
																					v462 = ceq_r(v459, splat(6u32 as u32));
																					v465 = bsl_r(v449, orr_r(v462, ceq_r(v459, splat(7u32 as u32))), v424);
																					v466 = (v414 != 0u32);
																					if v466 {
																						v479 = bsl_r(v449, and_r(ceq_r(v465, R([vdupq_n_u32(0); 1])), splat(1)), v425);
																						v485 = v479;
																						break 'b81;
																					} else {
																						v483 = bsl_r(v449, and_r(ceq_r(v461, R([vdupq_n_u32(0); 1])), splat(1)), v425);
																						v485 = v483;
																						break 'b81;
																					}
																				}
																				v487 = cne_r(v485, R([vdupq_n_u32(0); 1]));
																				v488 = and_r(v449, v487);
																				v489 = orr_r(v447, v488);
																				v490 = bic_r(v449, v489);
																				v491 = bic_r(v490, v177);
																				v492 = any(&v491);
																				if v492 {
																					'b90: {
																						if v466 {
																							v496 = bsl_r(v491, v461, splat(if v466 { u32::MAX } else { 0 }));
																							v499 = v496;
																							break 'b90;
																						} else {
																							v499 = splat(if v466 { u32::MAX } else { 0 });
																							break 'b90;
																						}
																					}
																					'b93: {
																						v500 = v499;
																						v501 = and_r(v491, v500);
																						v502 = bic_r(v491, v500);
																						v503 = any(&v501);
																						if v503 {
																							sta_u32(add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v453, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v501, v426);
																							break 'b93;
																						} else {
																							break 'b93;
																						}
																					}
																					'b96: {
																						v513 = any(&v502);
																						if v513 {
																							sta_u32(add64(v148, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v453, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v502, v426);
																							break 'b96;
																						} else {
																							break 'b96;
																						}
																					}
																					v524 = cne_r(v426, splat(268435455u32 as u32));
																					v525 = and_r(v491, v524);
																					v527 = bsl_r(v525, add_r(v426, splat(1u32 as u32)), v426);
																					v529 = bsl_w(v525, add64(v427, splat64(1u64 as u64)), v427);
																					(v469, v470, v471, v472, v473) = (v461, v465, v485, v527, v529);
																					break 'b78;
																				} else {
																					(v469, v470, v471, v472, v473) = (v461, v465, v485, v426, v427);
																					break 'b78;
																				}
																			} else {
																				(v469, v470, v471, v472, v473) = (v423, v424, v425, v426, v427);
																				break 'b78;
																			}
																		}
																		v474 = bic_r(v438, v177);
																		v475 = any(&v474);
																		if v475 {
																			v532 = bsl_r(v474, add_r(v422, splat(1u32 as u32)), v422);
																			(v421, v422, v423, v424, v425, v426, v427) = (v474, v532, v469, v470, v471, v472, v473);
																			continue 'l66;
																		} else {
																			(v430, v431, v432, v433, v434) = (v469, v470, v471, v472, v473);
																			break 'b71;
																		}
																	} else {
																		(v430, v431, v432, v433, v434) = (v423, v424, v425, v426, v427);
																		break 'b71;
																	}
																} else {
																	(v430, v431, v432, v433, v434) = (v423, v424, v425, v426, v427);
																	break 'b71;
																}
															}
															if v394 {
																v535 = v414.wrapping_add(1u32);
																if v394 {
																	if ((v535 < 2u32)) {
																		(v412, v413, v414, v415, v416, v417) = (v430, v431, v535, v432, v433, v434);
																		continue 'l65;
																	} else {
																		(v376, v377, v378, v379, v380) = (v409, v430, v431, v432, v434);
																		break 'b51;
																	}
																} else {
																	(v376, v377, v378, v379, v380) = (v409, v430, v431, v432, v434);
																	break 'b51;
																}
															} else {
																(v376, v377, v378, v379, v380) = (v409, v430, v431, v432, v434);
																break 'b51;
															}
														}
													}
												} else {
													(v376, v377, v378, v379, v380) = (v409, v280, v281, v282, v283);
													break 'b51;
												}
											} else {
												(v376, v377, v378, v379, v380) = (v279, v280, v281, v282, v283);
												break 'b51;
											}
										} else {
											(v376, v377, v378, v379, v380) = (v279, v280, v281, v282, v283);
											break 'b51;
										}
									}
									if v179 {
										v543 = v273.wrapping_add(1u32);
										if v179 {
											if ((v543 < 8u32)) {
												(v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v543, v302, v303, v304, v305, v306, v376, v377, v378, v379, v380);
												continue 'l24;
											} else {
												v285 = v380;
												break 'b25;
											}
										} else {
											v285 = v380;
											break 'b25;
										}
									} else {
										v285 = v380;
										break 'b25;
									}
								}
							}
						} else {
							v285 = splat64(0u64 as u64);
							break 'b25;
						}
					}
					if v179 {
						v551 = add64(v148, splat64(344u64 as u64));
						v552 = lda_u64(v551, v178);
						sta_u64(v551, v178, add64(v552, v285));
						return ;
					} else {
						return ;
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
	} else {
		i73c1a840ab24f22b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v63, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic92c19f6a6d51983(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: u64;
	let mut v188: i64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v295: i64;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v306: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v334: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v394: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v368: i64;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v407: i64;
	let mut v408: R<2>;
	let mut v409: i64;
	let mut v411: i64;
	let mut v412: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: u32;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v453: i64;
	let mut v454: R<2>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v471: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = i07a523b2d9a32606(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
		v47 = v46;
		v48 = and_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			v51 = i8894ad7e07319f5f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v48, a0, a1, a2, a3);
			(v54, v55) = (v48, v51);
			break 'b3;
		} else {
			(v54, v55) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b9: {
				v59 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v56, a0, a2);
				v62 = cne_r(and_r(v59, splat(65535u32 as u32)), splat(21u32 as u32));
				v63 = and_r(v56, v62);
				v64 = any(&v63);
				if v64 {
					(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v63)] as u32));
					v70 = bsl_r(v63, splat(4u32 as u32), v55);
					v71 = orr_r(v54, v63);
					(v74, v75) = (v71, v70);
					break 'b9;
				} else {
					(v74, v75) = (v54, v55);
					break 'b9;
				}
			}
			v76 = bic_r(v56, v74);
			v77 = any(&v76);
			if v77 {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				v81 = a0.wrapping_add(32u64);
				v82 = (((v79 as u64)) as *const u64).read_unaligned();
				v83 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, v80, v81, v82, a2);
				(v86, v87, v88, v89, v90, v91) = (v76, v83, splat(v7 as u32), splat(0u32 as u32), splat(v7 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v92 = any(&v86);
						if v92 {
							v102 = cne_r(v87, splat(4294967295u32 as u32));
							v103 = and_r(v86, v102);
							v104 = any(&v103);
							if v104 {
								v107 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v103, splat64(a0 as u64), v87);
								v111 = bsl_r(v103, R(core::array::from_fn(|r| vshlq_u32(and_r(v107, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v88);
								v113 = ceq_r(v111, splat(26u32 as u32));
								v114 = and_r(v103, v113);
								v116 = ceq_r(v89, splat(0u32 as u32));
								v117 = and_r(v114, v116);
								v118 = bic_r(v114, v116);
								v120 = bsl_r(v118, v91, bsl_r(v117, v87, v90));
								v121 = bsl_r(v114, v120, v91);
								v123 = bsl_r(v114, add_r(v89, splat(1u32 as u32)), v89);
								v124 = bic_r(v103, v74);
								v125 = any(&v124);
								if v125 {
									v128 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v124, splat64(a0 as u64), a2, v87);
									v129 = bsl_r(v124, v128, v87);
									(v86, v87, v88, v89, v90, v91) = (v124, v129, v111, v123, v120, v121);
									continue 'l12;
								} else {
									(v94, v95) = (v123, v121);
									break 'b17;
								}
							} else {
								(v94, v95) = (v89, v91);
								break 'b17;
							}
						} else {
							(v94, v95) = (v89, v91);
							break 'b17;
						}
					}
					'b22: {
						v97 = cne_r(v94, splat(1u32 as u32));
						v98 = and_r(v76, v97);
						v99 = any(&v98);
						if v99 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v98)] as u32));
							v133 = bsl_r(v98, splat(5u32 as u32), v75);
							v134 = orr_r(v74, v98);
							(v137, v138) = (v134, v133);
							break 'b22;
						} else {
							(v137, v138) = (v74, v75);
							break 'b22;
						}
					}
					v139 = bic_r(v76, v137);
					v140 = any(&v139);
					if v140 {
						'b27: {
							v142 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v139, a0, v95, 29u32);
							v144 = cne_r(v142, splat(4294967295u32 as u32));
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v95)[last(&v145)] as u32));
								v150 = bsl_r(v145, splat(6u32 as u32), v138);
								v151 = orr_r(v137, v145);
								(v154, v155) = (v151, v150);
								break 'b27;
							} else {
								(v154, v155) = (v137, v138);
								break 'b27;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = any(&v156);
						if v157 {
							'b32: {
								v159 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v156, a0, a2, 28u32);
								v161 = cne_r(v159, splat(4294967295u32 as u32));
								v162 = and_r(v156, v161);
								v163 = any(&v162);
								if v163 {
									(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v162)] as u32));
									v167 = bsl_r(v162, splat(7u32 as u32), v155);
									v168 = orr_r(v154, v162);
									(v171, v172) = (v168, v167);
									break 'b32;
								} else {
									(v171, v172) = (v154, v155);
									break 'b32;
								}
							}
							v173 = bic_r(v156, v171);
							v174 = any(&v173);
							if v174 {
								v176 = fla(cx.fp as u64 + 1792, 8);
								v177 = ie537adcb54630034(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v173, splat64(a0 as u64), v95, v176, splat64(a3 as u64));
								v179 = cne_r(v177, splat(4294967295u32 as u32));
								v180 = and_r(v173, v179);
								v181 = bsl_r(v180, v177, v172);
								v182 = orr_r(v171, v180);
								v183 = bic_r(v173, v182);
								v184 = any(&v183);
								if v184 {
									'b39: {
										v187 = a0.wrapping_add(168u64);
										v188 = (((v187 as u64)) as *const i64).read_unaligned();
										v189 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v190 = ld64n((cx.fp as u64 + 1792) as u64);
										i00a002dff4df3b86(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v183, a1, 0u32, v188, v189, v190, (0i64 as i64), (0i64 as i64), (0i64 as i64));
										v192 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v183, a0, v95, 30u32);
										v194 = cne_r(v192, splat(4294967295u32 as u32));
										v195 = and_r(v183, v194);
										v196 = any(&v195);
										if v196 {
											v199 = i953773f9f1c7a0f4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v195, splat64(a0 as u64), splat64(a1 as u64), a2, splat((-1i64 as i32) as u32), v192, splat64(a3 as u64));
											v201 = cne_r(v199, splat(4294967295u32 as u32));
											v202 = and_r(v195, v201);
											v203 = bsl_r(v202, v199, v181);
											v204 = orr_r(v182, v202);
											(v207, v208) = (v204, v203);
											break 'b39;
										} else {
											(v207, v208) = (v182, v181);
											break 'b39;
										}
									}
									v209 = bic_r(v183, v207);
									v210 = any(&v209);
									if v210 {
										v212 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v209, a0, a2, 27u32);
										v214 = ceq_r(v212, splat(4294967295u32 as u32));
										v215 = and_r(v209, v214);
										v216 = bsl_r(v215, splat(4294967295u32 as u32), v208);
										v217 = orr_r(v207, v215);
										v218 = bic_r(v209, v217);
										v219 = any(&v218);
										if v219 {
											'b46: {
												v222 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v218, a0, v212);
												v225 = cne_r(and_r(v222, splat(65535u32 as u32)), splat(23u32 as u32));
												v226 = and_r(v218, v225);
												v227 = any(&v226);
												if v227 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v212)[last(&v226)] as u32));
													v231 = bsl_r(v226, splat(8u32 as u32), v216);
													v232 = orr_r(v217, v226);
													(v235, v236) = (v232, v231);
													break 'b46;
												} else {
													(v235, v236) = (v217, v216);
													break 'b46;
												}
											}
											v237 = bic_r(v218, v235);
											v238 = any(&v237);
											if v238 {
												v240 = (((v79 as u64)) as *const u64).read_unaligned();
												v241 = (((v79 as u64)) as *const u64).read_unaligned();
												v242 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v237, v240, v81, v241, v212);
												(v245, v246, v247, v248, v249, v250, v251, v252) = (v237, v242, v235, splat(v7 as u32), splat((0i64 as i32) as u32), v236, splat(v7 as u32), splat(v7 as u32));
												'l49: loop {
													'b54: {
														v253 = any(&v245);
														if v253 {
															v261 = cne_r(v246, splat(4294967295u32 as u32));
															v262 = and_r(v245, v261);
															v263 = any(&v262);
															if v263 {
																'b59: {
																	v266 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v262, splat64(a0 as u64), v246);
																	v268 = ceq_r(v266, R([vdupq_n_u32(0); 1]));
																	v269 = and_r(v262, v268);
																	v270 = bic_r(v262, v269);
																	v271 = bic_r(v270, v247);
																	v272 = any(&v271);
																	if v272 {
																		'b60: {
																			v275 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v271, splat64(a0 as u64), v246);
																			v277 = bsl_r(v271, and_r(v275, splat(65535u32 as u32)), v248);
																			v279 = ceq_r(v277, splat(25u32 as u32));
																			v280 = and_r(v271, v279);
																			v281 = bic_r(v271, v279);
																			v282 = any(&v280);
																			if v282 {
																				v295 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																				v296 = if9d9cf35161434ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v280, splat64(a0 as u64), splat64(a1 as u64), a2, v249, splat64(v295 as u64), v246, splat64(a3 as u64));
																				v298 = cne_r(v296, splat(4294967295u32 as u32));
																				v299 = and_r(v280, v298);
																				v300 = bsl_r(v299, v296, v250);
																				v301 = orr_r(v247, v299);
																				(v304, v305) = (v300, v301);
																				break 'b60;
																			} else {
																				(v304, v305) = (v250, v247);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v306 = any(&v281);
																			if v306 {
																				'b70: {
																					v309 = ceq_r(v277, splat(26u32 as u32));
																					v310 = and_r(v281, v309);
																					v311 = bic_r(v281, v309);
																					v312 = any(&v310);
																					if v312 {
																						'b71: {
																							v324 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v310, splat64(a0 as u64), v246, 33u32);
																							v326 = ceq_r(v324, splat(4294967295u32 as u32));
																							v327 = and_r(v310, v326);
																							v328 = any(&v327);
																							if v328 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v246)[last(&v327)] as u32));
																								v337 = bsl_r(v327, splat(9u32 as u32), v304);
																								v338 = orr_r(v305, v327);
																								(v341, v342) = (v338, v337);
																								break 'b71;
																							} else {
																								(v341, v342) = (v305, v304);
																								break 'b71;
																							}
																						}
																						v343 = bic_r(v310, v269);
																						v344 = bic_r(v343, v341);
																						v345 = any(&v344);
																						if v345 {
																							'b83: {
																								v347 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v344, splat64(a0 as u64), v324);
																								v349 = bsl_r(v344, and_r(v347, splat(65535u32 as u32)), v251);
																								v351 = cne_r(v349, splat(25u32 as u32));
																								v352 = and_r(v344, v351);
																								v353 = any(&v352);
																								if v353 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v324)[last(&v352)] as u32));
																									v357 = bsl_r(v352, splat(10u32 as u32), v342);
																									v358 = orr_r(v341, v352);
																									(v361, v362) = (v358, v357);
																									break 'b83;
																								} else {
																									(v361, v362) = (v341, v342);
																									break 'b83;
																								}
																							}
																							v363 = bic_r(v344, v269);
																							v364 = bic_r(v363, v361);
																							v365 = any(&v364);
																							if v365 {
																								v368 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																								v369 = if9d9cf35161434ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v364, splat64(a0 as u64), splat64(a1 as u64), a2, v249, splat64(v368 as u64), v324, splat64(a3 as u64));
																								v371 = cne_r(v369, splat(4294967295u32 as u32));
																								v372 = and_r(v364, v371);
																								v373 = bsl_r(v372, v369, v362);
																								v374 = orr_r(v361, v372);
																								(v331, v332, v333) = (v373, v374, v349);
																								break 'b70;
																							} else {
																								(v331, v332, v333) = (v362, v361, v349);
																								break 'b70;
																							}
																						} else {
																							(v331, v332, v333) = (v342, v341, v251);
																							break 'b70;
																						}
																					} else {
																						(v331, v332, v333) = (v304, v305, v251);
																						break 'b70;
																					}
																				}
																				v334 = any(&v311);
																				if v334 {
																					'b82: {
																						v378 = ceq_r(v277, splat(27u32 as u32));
																						v379 = and_r(v311, v378);
																						v380 = bic_r(v311, v378);
																						v381 = any(&v379);
																						if v381 {
																							'b84: {
																								v384 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v379, splat64(a0 as u64), v246, 35u32);
																								v386 = ceq_r(v384, splat(4294967295u32 as u32));
																								v387 = and_r(v379, v386);
																								v388 = any(&v387);
																								if v388 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v246)[last(&v387)] as u32));
																									v397 = bsl_r(v387, splat(11u32 as u32), v331);
																									v398 = orr_r(v332, v387);
																									(v401, v402) = (v398, v397);
																									break 'b84;
																								} else {
																									(v401, v402) = (v332, v331);
																									break 'b84;
																								}
																							}
																							v403 = bic_r(v379, v269);
																							v404 = bic_r(v403, v401);
																							v405 = any(&v404);
																							if v405 {
																								v407 = (((v187 as u64)) as *const i64).read_unaligned();
																								v408 = sx64(v249);
																								v409 = ((-1i64 as i32) as i64);
																								v411 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v412 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v404, splat64(a0 as u64), v384);
																								i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v404, splat64(a1 as u64), 1u32, splat64(v407 as u64), v189, v408, splat64(v409 as u64), splat64(v411 as u64), v412);
																								(v416, v417, v418, v419, v420) = (v404, splat(0u32 as u32), v252, v402, v401);
																								'l91: loop {
																									v421 = any(&v416);
																									if v421 {
																										v424 = clt_r(v417, splat(2u32 as u32));
																										v425 = and_r(v416, v424);
																										v426 = any(&v425);
																										if v426 {
																											'b98: {
																												v430 = ceq_r(v417, splat(0u32 as u32));
																												v431 = and_r(v425, v430);
																												v432 = bic_r(v425, v430);
																												v434 = bsl_r(v432, splat(36u32 as u32), bsl_r(v431, splat(34u32 as u32), v418));
																												v435 = (words1(v434)[first(&v425)] as u32);
																												v436 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, splat64(a0 as u64), v246, v435);
																												v438 = ceq_r(v436, splat(4294967295u32 as u32));
																												v439 = and_r(v425, v438);
																												v440 = any(&v439);
																												if v440 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v246)[last(&v439)] as u32));
																													v444 = bsl_r(v439, splat(12u32 as u32), v419);
																													v445 = orr_r(v420, v439);
																													(v448, v449) = (v445, v444);
																													break 'b98;
																												} else {
																													(v448, v449) = (v420, v419);
																													break 'b98;
																												}
																											}
																											'b101: {
																												v450 = bic_r(v425, v448);
																												v451 = any(&v450);
																												if v451 {
																													v453 = (((v187 as u64)) as *const i64).read_unaligned();
																													v454 = cat_w(v417, R([vdupq_n_u32(0); 1]));
																													i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v450, splat64(a1 as u64), 2u32, splat64(v453 as u64), v189, v408, splat64(v409 as u64), v454, cat_w(v436, R([vdupq_n_u32(0); 1])));
																													v457 = i1356f5654020b509(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v450, splat64(a0 as u64), splat64(a1 as u64), v436, splat64(a3 as u64));
																													v459 = cne_r(v457, splat(4294967295u32 as u32));
																													v460 = and_r(v450, v459);
																													v461 = bsl_r(v460, v457, v449);
																													v462 = orr_r(v448, v460);
																													(v465, v466) = (v462, v461);
																													break 'b101;
																												} else {
																													(v465, v466) = (v448, v449);
																													break 'b101;
																												}
																											}
																											v467 = bic_r(v425, v465);
																											v468 = any(&v467);
																											if v468 {
																												v471 = bsl_r(v467, add_r(v417, splat(1u32 as u32)), v417);
																												(v416, v417, v418, v419, v420) = (v467, v471, v434, v466, v465);
																												continue 'l91;
																											} else {
																												(v391, v392, v393) = (v466, v465, v434);
																												break 'b82;
																											}
																										} else {
																											(v391, v392, v393) = (v419, v420, v418);
																											break 'b82;
																										}
																									} else {
																										(v391, v392, v393) = (v419, v420, v418);
																										break 'b82;
																									}
																								}
																							} else {
																								(v391, v392, v393) = (v402, v401, v252);
																								break 'b82;
																							}
																						} else {
																							(v391, v392, v393) = (v331, v332, v252);
																							break 'b82;
																						}
																					}
																					v394 = any(&v380);
																					if v394 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v246)[last(&v380)] as u32));
																						v475 = bsl_r(v380, splat(13u32 as u32), v391);
																						v476 = orr_r(v392, v380);
																						(v315, v316, v317, v318) = (v476, v475, v333, v393);
																						break 'b67;
																					} else {
																						(v315, v316, v317, v318) = (v392, v391, v333, v393);
																						break 'b67;
																					}
																				} else {
																					(v315, v316, v317, v318) = (v332, v331, v333, v252);
																					break 'b67;
																				}
																			} else {
																				(v315, v316, v317, v318) = (v305, v304, v251, v252);
																				break 'b67;
																			}
																		}
																		v319 = bic_r(v271, v269);
																		v320 = bic_r(v319, v315);
																		v322 = bsl_r(v320, add_r(v249, splat((1i64 as i32) as u32)), v249);
																		(v285, v286, v287, v288, v289, v290) = (v315, v277, v322, v316, v317, v318);
																		break 'b59;
																	} else {
																		(v285, v286, v287, v288, v289, v290) = (v247, v248, v249, v250, v251, v252);
																		break 'b59;
																	}
																}
																v291 = bic_r(v262, v285);
																v292 = any(&v291);
																if v292 {
																	v479 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v291, splat64(a0 as u64), v212, v246);
																	v480 = bsl_r(v291, v479, v246);
																	(v245, v246, v247, v248, v249, v250, v251, v252) = (v291, v480, v285, v286, v287, v288, v289, v290);
																	continue 'l49;
																} else {
																	(v255, v256) = (v285, v288);
																	break 'b54;
																}
															} else {
																(v255, v256) = (v247, v250);
																break 'b54;
															}
														} else {
															(v255, v256) = (v247, v250);
															break 'b54;
														}
													}
													v257 = bic_r(v237, v255);
													v258 = bsl_r(v257, splat(4294967295u32 as u32), v256);
													v67 = v258;
													break 'b8;
												}
											} else {
												v67 = v236;
												break 'b8;
											}
										} else {
											v67 = v216;
											break 'b8;
										}
									} else {
										v67 = v208;
										break 'b8;
									}
								} else {
									v67 = v181;
									break 'b8;
								}
							} else {
								v67 = v172;
								break 'b8;
							}
						} else {
							v67 = v155;
							break 'b8;
						}
					} else {
						v67 = v138;
						break 'b8;
					}
				}
			} else {
				v67 = v75;
				break 'b8;
			}
		} else {
			v67 = v55;
			break 'b8;
		}
	}
	return v67;
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic957bdc685004f76(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95f4a92d04dfbd1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98096a45308656e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	v0 = k;
	v7 = (((a0 as u64)) as *const u64).read_unaligned();
	v9 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 2304, 24);
	v14 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v14), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 2308, 24);
	v22 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v25 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v22), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v30 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v28));
	v33 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v30), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 2316, 24);
	v36 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v38 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v36));
	v41 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v38), 1);
	v42 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v41, v42), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 2320, 24);
	v46 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v47 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v48 = sub_r(v46, v47);
	v49 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v48, v49), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 2324, 24);
	v53 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v54 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98f07ca2db0ebae(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v119: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v135: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v167: R<1>;
	let mut v149: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v217: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(splat(a1 as u32), and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = i839bbb3deefff09d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				if ((((((v83 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v95 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
						v96 = bsl_r(v68, v95, splat(0u32 as u32));
						v98 = bsl_w(v68, cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v102 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v68, splat(v102 as u32), splat(0u32 as u32));
						v107 = cne_r(and_r(ceq_r(v103, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v108 = and_r(v68, v107);
						v109 = bic_r(v68, v107);
						v110 = bsl_w(v108, v98, splat64(0u64 as u64));
						v111 = any(&v109);
						if v111 {
							'b17: {
								v125 = cne_r(and_r(ceq_r(v103, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v126 = and_r(v109, v125);
								v127 = bic_r(v109, v125);
								v130 = bsl_w(v126, sx64(v96), splat64(0u64 as u64));
								v131 = any(&v127);
								if v131 {
									'b19: {
										v141 = bsl_r(v127, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v144 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v141), 1);
										v145 = bsl_r(v127, v144, splat(0u32 as u32));
										if v131 {
											(v151, v152, v153, v154, v155, v156, v157, v158) = (v127, splat(0u32 as u32), v145, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v152, v153), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v151, v162);
													v164 = bic_r(v151, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v152, R(core::array::from_fn(|r| vshlq_u32(sub_r(v153, v152).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v175 = bsl_r(v163, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v154);
														v177 = add_r(add_r(v141, v175), splat(8u32 as u32));
														v180 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v177), 1);
														v182 = and_r(cle_r(v180, a3), splat(1));
														v183 = add_r(v173, splat(1u32 as u32));
														v185 = cne_r(v182, splat((0i64 as i32) as u32));
														v186 = and_r(v163, v185);
														v187 = bic_r(v163, v185);
														v189 = bsl_r(v187, v152, bsl_r(v186, v183, v155));
														v191 = bsl_r(v187, v173, bsl_r(v186, v153, v156));
														v192 = bsl_r(v163, v189, v152);
														v193 = bsl_r(v163, v191, v153);
														(v196, v197, v198, v199, v200) = (v192, v193, v175, v189, v191);
														break 'b24;
													} else {
														(v196, v197, v198, v199, v200) = (v152, v153, v154, v155, v156);
														break 'b24;
													}
												}
												v201 = bsl_r(v164, v196, v157);
												v202 = orr_r(v158, v164);
												v203 = bic_r(v151, v202);
												v204 = any(&v203);
												if v204 {
													(v151, v152, v153, v154, v155, v156, v157, v158) = (v203, v196, v197, v198, v199, v200, v201, v202);
													continue 'l18;
												} else {
													v167 = v201;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v131 {
										v210 = add_r(add_r(v141, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v213 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v210), 1);
										v217 = bsl_w(v127, orr_r(shl64(cat_w(v213, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v98), v130);
										v148 = v217;
										break 'b17;
									} else {
										v148 = v130;
										break 'b17;
									}
								} else {
									v148 = v130;
									break 'b17;
								}
							}
							v149 = bsl_w(v109, v148, v110);
							v134 = v149;
							break 'b14;
						} else {
							v134 = v110;
							break 'b14;
						}
					}
					v135 = bsl_w(v68, v134, splat64(0u64 as u64));
					v118 = v135;
					break 'b11;
				} else {
					v115 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, v85), 1);
					v116 = bsl_w(v68, v115, splat64(0u64 as u64));
					v118 = v116;
					break 'b11;
				}
			}
			v119 = bsl_w(v68, v118, v78);
			v91 = v119;
			break 'b8;
		} else {
			v91 = v78;
			break 'b8;
		}
	}
	return v91;
}

/// `ch_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic99e8c3df0729918(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v19 = (l64(a0)[first(&v1)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a3)[first(&v1)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				sta_u64(a3, v1, splat64((0i64 as i64) as u64));
				v31 = add64(a0, splat64(188u64 as u64));
				v32 = lda_u32(v31, v1);
				v33 = (words1(v32)[first(&v1)] as u32);
				v34 = i7f0fadb7018449ac(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v1, a0, v33, a1, a2);
				v36 = cne_r(v34, splat(4294967295u32 as u32));
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = lda_u32(v31, v37);
					v45 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v37, a0, v44, v34, splat(2u32 as u32));
					sta_u64(a3, v37, v45);
					(v49, v50) = (v37, 1u32);
					break 'b6;
				} else {
					(v49, v50) = (v6, v8);
					break 'b6;
				}
			}
			v51 = bic_r(v1, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(192u64 as u64));
					v55 = lda_u32(v54, v51);
					v56 = (words1(v55)[first(&v51)] as u32);
					v57 = i7f0fadb7018449ac(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v51, a0, v56, a1, a2);
					v58 = bsl_r(v51, v57, v34);
					v60 = cne_r(v58, splat(4294967295u32 as u32));
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = lda_u32(v54, v61);
						v66 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v61, a0, v65, v58, splat(2u32 as u32));
						sta_u64(a3, v61, v66);
						v68 = bsl_r(v61, splat(4u32 as u32), splat(v50 as u32));
						v69 = orr_r(v49, v61);
						(v72, v73) = (v69, v68);
						break 'b11;
					} else {
						(v72, v73) = (v49, splat(v50 as u32));
						break 'b11;
					}
				}
				v74 = bic_r(v51, v72);
				v75 = any(&v74);
				if v75 {
					'b16: {
						v77 = add64(a0, splat64(196u64 as u64));
						v78 = lda_u32(v77, v74);
						v79 = (words1(v78)[first(&v74)] as u32);
						v80 = i7f0fadb7018449ac(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v74, a0, v79, a1, a2);
						v81 = bsl_r(v74, v80, v58);
						v83 = cne_r(v81, splat(4294967295u32 as u32));
						v84 = and_r(v74, v83);
						v85 = any(&v84);
						if v85 {
							v88 = lda_u32(v77, v84);
							v89 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v84, a0, v88, v81, splat(2u32 as u32));
							sta_u64(a3, v84, v89);
							v91 = bsl_r(v84, splat(5u32 as u32), v73);
							v92 = orr_r(v72, v84);
							(v95, v96) = (v92, v91);
							break 'b16;
						} else {
							(v95, v96) = (v72, v73);
							break 'b16;
						}
					}
					v97 = bic_r(v74, v95);
					v98 = any(&v97);
					if v98 {
						v101 = lda_u32(add64(a0, splat64(200u64 as u64)), v97);
						v102 = (words1(v101)[first(&v97)] as u32);
						v103 = i7f0fadb7018449ac(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, v102, a1, a2);
						v105 = cne_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v97, v105);
						v107 = bsl_r(v106, splat(6u32 as u32), v96);
						v108 = orr_r(v95, v106);
						v109 = bic_r(v97, v108);
						v110 = bsl_r(v109, splat(0u32 as u32), v107);
						v42 = v110;
						break 'b5;
					} else {
						v42 = v96;
						break 'b5;
					}
				} else {
					v42 = v73;
					break 'b5;
				}
			} else {
				v42 = splat(v50 as u32);
				break 'b5;
			}
		} else {
			v40 = iff6e54bf57e43ff6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, a1, a2, v23);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

