//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfd3366915ecfb41(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v175: R<1>;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v240: R<2>;
	let mut v242: u64;
	let mut v279: u32;
	let mut v281: R<2>;
	let mut v286: R<2>;
	let mut v287: i32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v267: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: u64;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u32;
	let mut v342: u64;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v360: R<1>;
	let mut v361: R<2>;
	let mut v363: R<1>;
	v8 = k;
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = iffb9b014e026743a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	v67 = ceq_r(v65, splat(4294967295u32 as u32));
	v68 = and_r(v8, v67);
	v69 = bic_r(v8, v68);
	v70 = any(&v69);
	if v70 {
		'b5: {
			v72 = (words1(v65)[first(&v69) & 7] as u32);
			v73 = ie0f58b2c791ca5c8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v69, a5, a3, v72);
			v75 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
			v76 = mul_r(v65, v75);
			v79 = add64(splat64(a1 as u64), mul64(cat_w(v76, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v81 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
			v82 = mul_r(v65, v81);
			v84 = add64(splat64(a2 as u64), cat_w(v82, R([vdupq_n_u32(0); 1])));
			v88 = mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v91 = add64(splat64(a4 as u64), v90);
			v92 = add64(splat64(a5 as u64), v90);
			v95 = add_r(mul_r(sub_r(splat(a27 as u32), v73), splat(8u32 as u32)), a28);
			v96 = lda_u32(a3, v69);
			v101 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
			v102 = cge_r(v95, v101);
			v103 = v102;
			v104 = bic_r(v69, v103);
			v105 = any(&v104);
			if v105 {
				v109 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v104, v88), 4);
				v110 = cne_r(v109, splat(0u32 as u32));
				v111 = v110;
				v112 = bic_r(v104, v111);
				v114 = ld_u32(base_on(&v112, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v112, v88), 4);
				v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
				v120 = v117;
				break 'b5;
			} else {
				v120 = v102;
				break 'b5;
			}
		}
		v121 = v120;
		v122 = and_r(v69, v121);
		v123 = orr_r(v68, v122);
		v124 = bic_r(v69, v123);
		v125 = any(&v124);
		if v125 {
			v128 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v124, v76), 4);
			v129 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v59, v128);
			v131 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v124, v76), 4);
			v132 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v59, v131);
			v134 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v124, v82), 1);
			v136 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v124, v82), 1);
			v137 = (words1(v134)[first(&v124) & 7] as u32);
			v138 = (words1(v136)[first(&v124) & 7] as u32);
			v139 = id5446d41e0ea6d90(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v129, v132, v95, v137, v138);
			v140 = mul_r(splat(8u32 as u32), v95);
			v146 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v124);
			v147 = ceq_r(v139, splat(4294967295u32 as u32));
			v150 = orr_r(v147, ceq_r(v146, splat(268435455u32 as u32)));
			v151 = and_r(v124, v150);
			v152 = orr_r(v123, v151);
			v153 = bic_r(v124, v152);
			v154 = any(&v153);
			if v154 {
				v161 = add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v162 = lda_u32(v161, v153);
				v168 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v169 = mul_r(splat(8u32 as u32), v168);
				v175 = lda_u32(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v181 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v187 = lda_u32(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
				v188 = cne_r(v162, splat(6u32 as u32));
				v189 = ceq_r(v162, splat(6u32 as u32));
				v190 = ceq_r(v162, splat(7u32 as u32));
				v191 = orr_r(v189, v190);
				v192 = v190;
				v193 = and_r(v153, v192);
				v194 = bic_r(v153, v192);
				v200 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v193);
				v201 = bsl_r(v194, v146, v200);
				v203 = ceq_r(v201, splat(268435455u32 as u32));
				v204 = and_r(v153, v203);
				v205 = orr_r(v152, v204);
				v206 = bic_r(v153, v205);
				v207 = any(&v206);
				if v207 {
					v214 = lda_u32(add64(v79, mul64(cat_w(add_r(splat(2u32 as u32), v139), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v206);
					v215 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v59, v214);
					(v218, v219) = (v206, 0u32);
					'l12: loop {
						'b17: {
							v220 = any(&v218);
							if v220 {
								v227 = clt_r(splat(v219 as u32), v187);
								v228 = and_r(v218, v227);
								v229 = any(&v228);
								if v229 {
									'b22: {
										v232 = i0b984359b2555884(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v228, v59, v175, v181, v219);
										v233 = v219.wrapping_add(1u32);
										v235 = clt_r(splat(v233 as u32), v187);
										v236 = and_r(v228, v235);
										v237 = any(&v236);
										if v237 {
											v240 = fla((cx.fp as u64).wrapping_add(23808), 128);
											v242 = ((v219 as u64)).wrapping_mul(8u64);
											{ let i = words1(iota(0)); stj_u64(v236, v232, |j| (((cx.fp as u64).wrapping_add(23808).wrapping_add((v242 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
											break 'b22;
										} else {
											break 'b22;
										}
									}
									'b28: {
										v247 = v188;
										v248 = and_r(v228, v247);
										v249 = any(&v248);
										if v249 {
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v248, v215, v146, splat(v219 as u32), v232);
											break 'b28;
										} else {
											break 'b28;
										}
									}
									'b34: {
										v254 = v191;
										v255 = and_r(v228, v254);
										v256 = any(&v255);
										if v256 {
											v259 = ceq_r(splat(v233 as u32), v187);
											v260 = and_r(v255, v259);
											v261 = bic_r(v255, v259);
											v267 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v260);
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v255, v215, v201, splat(v219 as u32), bsl_w(v261, v232, cat_w(sub_r(splat(4294967295u32 as u32), v267), R([vdupq_n_u32(0); 1]))));
											break 'b34;
										} else {
											break 'b34;
										}
									}
									v274 = bic_r(v228, v205);
									v275 = any(&v274);
									if v275 {
										(v218, v219) = (v274, v233);
										continue 'l12;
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
						'b23: {
							v222 = v188;
							v223 = and_r(v206, v222);
							v224 = any(&v223);
							if v224 {
								v279 = ((-1i64 as i32) as u32);
								v281 = lda_u64(add64(v215, splat64(600u64 as u64)), v223);
								v286 = add64(v215, add64(v281, cat_w(mul_r(splat(4u32 as u32), v146), R([vdupq_n_u32(0); 1]))));
								v287 = (v279 as i32);
								sta_u32(v286, v223, splat(v287 as u32));
								i30440cc288236ee5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v223, v215, v146, splat(v287 as u32));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						'b29: {
							v292 = v191;
							v293 = and_r(v206, v292);
							v294 = any(&v293);
							if v294 {
								v297 = lda_u64(add64(v215, splat64(600u64 as u64)), v293);
								sta_u32(add64(v215, add64(v297, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1])))), v293, splat((1i64 as i32) as u32));
								i30440cc288236ee5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v293, v215, v201, splat((1i64 as i32) as u32));
								break 'b29;
							} else {
								break 'b29;
							}
						}
						v308 = cne_r(v136, splat(4u32 as u32));
						v309 = and_r(v206, v308);
						v310 = orr_r(v205, v309);
						v311 = bic_r(v206, v310);
						v312 = any(&v311);
						if v312 {
							'b39: {
								v314 = fla((cx.fp as u64).wrapping_add(27904), 56);
								v315 = add64(v79, splat64(40u64 as u64));
								v316 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v311, v76), 4);
								v317 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v311, v59, v316);
								v318 = fla((cx.fp as u64).wrapping_add(29696), 56);
								v319 = (l64(v132)[first(&v311) & 7] as u64);
								v321 = eq64(v132, splat64(v319 as u64));
								v322 = bic_r(v311, v321);
								v323 = (l64(v317)[first(&v311) & 7] as u64);
								v325 = eq64(v317, splat64(v323 as u64));
								v326 = bic_r(v311, v325);
								v327 = orr_r(v322, v326);
								v328 = any(&v327);
								if v328 {
									v331 = (l64(v79)[first(&v311) & 7] as u64);
									v332 = (words1(v134)[first(&v311) & 7] as u32);
									v333 = (words1(v136)[first(&v311) & 7] as u32);
									i7208ef0cea75e6ea(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v311, v331, v132, v317, 2u32, v332, v333, splat64(0u64 as u64));
									v335 = fla((cx.fp as u64).wrapping_add(35840), 56);
									cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(35840), &v311, 56);
									break 'b39;
								} else {
									v338 = (l64(v79)[first(&v311) & 7] as u64);
									v339 = (words1(v134)[first(&v311) & 7] as u32);
									v340 = (words1(v136)[first(&v311) & 7] as u32);
									i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v311, v338, v319, v323, 2u32, v339, v340, 0u64);
									v342 = (cx.fp as u64).wrapping_add(35840);
									cpy(at((cx.fp as u64).wrapping_add(29696), iota(0), 56), [(v342 as u64); 8], &v311, 56);
									break 'b39;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(29696), &v311, 56);
							v346 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v311, v76), 4);
							v347 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v311, v59, v346);
							v348 = fla((cx.fp as u64).wrapping_add(23808), 128);
							v349 = sub_r(v187, splat(1u32 as u32));
							v350 = R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i2c11faed2f9604e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v311, splat64(v59 as u64), v129, v314, v347, v139, v348, v349, splat(if true { u32::MAX } else { 0 }), orr_r(v350, add_r(v201, splat(1u32 as u32))));
							v354 = bic_r(v311, v292);
							sta_u32(v161, v311, bsl_r(v354, splat(3u32 as u32), splat(4u32 as u32)));
							v357 = and_r(v311, v292);
							v358 = any(&v357);
							if v358 {
								v360 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v357, v76), 4);
								v361 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v357, v59, v360);
								v363 = lda_u32(add64(v132, splat64(360u64 as u64)), v357);
								i6619accf46ebb491(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v357, v361, v363, v139, v215, v201);
								return ;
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
	} else {
		return ;
	}
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic04bcd93d32b364f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic05174aa85cc987e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v30);
				v58 = ida216bef1fc59db5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = if19c5866b68d99b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic05fea79657e87ba(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic09cc5e654cb990c(cx: Cx) {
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
	i48c41fbc263afc03(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0d032d79a8ef657(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v46: R<1>;
	let mut v51: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v89: u32;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v101: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	'b4: {
		v1 = k;
		v21 = lda_u32(add64(a0, splat64(180u64 as u64)), v1);
		v23 = lda_u64(add64(a1, splat64(24u64 as u64)), v1);
		v25 = lda_u64(add64(a1, splat64(32u64 as u64)), v1);
		v26 = ieca1e592c0e9e8db(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v1, a0, v23, v25, a2);
		v27 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v1, a0, v21, v26, splat(5u32 as u32));
		sta_u32(a3, v1, splat(4294967295u32 as u32));
		sta_u32(a4, v1, splat(4294967295u32 as u32));
		v30 = lda_u64(a1, v1);
		v31 = ie637b2dd4a167023(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
		v32 = i1f2cbef78739ecbd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v30, v27, v31);
		v34 = cne_r(v32, splat(4294967295u32 as u32));
		v35 = and_r(v1, v34);
		v36 = bic_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			v39 = lo::<1, 2>(v27);
			v40 = add64(a1, splat64(8u64 as u64));
			v41 = lda_u64(v40, v36);
			v43 = lda_u32(add64(v41, splat64(320u64 as u64)), v36);
			(v48, v49, v50) = (v36, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v48);
					if v51 {
						v61 = clt_r(splat(v49 as u32), v43);
						v64 = and_r(v61, ceq_r(v50, splat(4294967295u32 as u32)));
						v65 = and_r(v48, v64);
						v66 = any(&v65);
						if v66 {
							v69 = cne_r(v39, splat(0u32 as u32));
							v70 = v69;
							v71 = and_r(v65, v70);
							v72 = lda_u64(v40, v71);
							v79 = lda_u32(add64(v72, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v49).wrapping_add(0u32))) as u64)) as u64)), v71);
							v82 = and_r(v69, ceq_r(v79, v39));
							v83 = and_r(v65, v82);
							v84 = bsl_r(v83, splat(v49 as u32), v50);
							v85 = bic_r(v65, v35);
							v86 = any(&v85);
							if v86 {
								v89 = v49.wrapping_add(1u32);
								(v48, v49, v50) = (v85, v89, v84);
								continue 'l3;
							} else {
								v53 = v84;
								break 'b9;
							}
						} else {
							v53 = v50;
							break 'b9;
						}
					} else {
						v53 = v50;
						break 'b9;
					}
				}
				v55 = ceq_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v36, v55);
				v57 = orr_r(v35, v56);
				v58 = bic_r(v36, v57);
				v59 = any(&v58);
				if v59 {
					v92 = lda_u64(v40, v58);
					v93 = mul_r(splat(8u32 as u32), v53);
					v99 = lda_u32(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v93, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
					sta_u32(a4, v58, v99);
					v101 = lda_u64(v40, v58);
					v107 = lda_u32(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v93, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
					sta_u32(a3, v58, v107);
					v109 = bsl_r(v58, v53, splat(4294967295u32 as u32));
					v46 = v109;
					break 'b4;
				} else {
					v46 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v46 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v46;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic12662a23bc761d9(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = if00d2b267fc27365(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1347b1f20232f35(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v160: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: i64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v143: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = splat64(v77 as u64);
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i732ac21c2b300791(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, splat(a1 as u32));
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 1]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<1, 2>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<1, 2>(cat_w(v125, R([vdupq_n_u32(0); 1]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = 0u64;
								break 'b25;
							} else {
								'b34: {
									v155 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = (a1 as u64);
									v157 = (v32 as u64);
									v158 = v156.wrapping_mul(v157);
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = (v158.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v158 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v155.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v155.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = (a1 as u64);
						v165 = (v163 as i64);
						v168 = v164.wrapping_mul(((((v165 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v165.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v160 as i64)));
						v42 = splat64(v182 as u64);
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b50;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b50;
									}
								}
							}
							'b58: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b58;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b58;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b58;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = splat64(v338 as u64);
							break 'b3;
						} else {
							'b40: {
								v231 = ica69ee66a7f473ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = splat64(v404 as u64);
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic173e1aa063462a5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v46: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1941d70578c9e0d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic19cde9dd2749366(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v90), splat(3u32 as u32))));
			v135 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v109, v132), 1);
			v136 = (((v79 as u64)) as *const u32).read_unaligned();
			v139 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v140 = and_r(v109, v139);
			v141 = orr_r(v108, v140);
			v142 = bic_r(v109, v141);
			v143 = any(&v142);
			if v143 {
				v146 = v76.wrapping_add(20u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v148 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v62, v147);
				v149 = i5fb876f8ac967a10(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v123, v148, v126, v90, v136, 5u32);
				v151 = ceq_r(v149, splat(4294967295u32 as u32));
				v152 = and_r(v142, v151);
				v153 = orr_r(v141, v152);
				v154 = bic_r(v142, v153);
				v155 = any(&v154);
				if v155 {
					'b17: {
						v158 = (cx.fp as u64).wrapping_add(21248);
						v159 = v76.wrapping_add(24u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v160);
						v163 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v163);
						v166 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v168 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v171 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v170);
						v172 = (cx.fp as u64).wrapping_add(23040);
						i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v76, v161, v164, 8u32, v166, v168, v171);
						v174 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 56);
						core::ptr::copy((v172 as u64) as *const u8, (v158 as u64) as *mut u8, 56);
						v177 = i472e3da6c54709c7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v123, v126, v90, v136);
						v178 = v177;
						v179 = and_r(v154, v178);
						v180 = bic_r(v154, v178);
						v181 = any(&v179);
						if v181 {
							v185 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v186 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v62, v185);
							v189 = v186;
							break 'b17;
						} else {
							v189 = v55;
							break 'b17;
						}
					}
					'b20: {
						v190 = any(&v180);
						if v190 {
							v193 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v194 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v62, v193);
							v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
							v198 = v195;
							break 'b20;
						} else {
							v198 = splat64(v189 as u64);
							break 'b20;
						}
					}
					v199 = and_r(v135, splat(268435455u32 as u32));
					v200 = v76.wrapping_add(8u64);
					v201 = (((v200 as u64)) as *const u32).read_unaligned();
					v202 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v201);
					v203 = v76.wrapping_add(12u64);
					v204 = (((v203 as u64)) as *const u32).read_unaligned();
					v205 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v204);
					v206 = (((v146 as u64)) as *const u32).read_unaligned();
					v207 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v206);
					v208 = (((v159 as u64)) as *const u32).read_unaligned();
					v209 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v208);
					v210 = i7fd75e036d010da9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v123, v202, v205, v207, v209, v158, v126, v90, v149, 5u32);
					v211 = (((v200 as u64)) as *const u32).read_unaligned();
					v212 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v211);
					v213 = (((v203 as u64)) as *const u32).read_unaligned();
					v214 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v213);
					v215 = (((v146 as u64)) as *const u32).read_unaligned();
					v216 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v215);
					v217 = (((v159 as u64)) as *const u32).read_unaligned();
					v218 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v217);
					v219 = i0c9713e67bd5cb5d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, splat64(v62 as u64), splat64(v123 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v158 as u64), splat64(v126 as u64), v90, v149, 5u32, v198, v199);
					v220 = add_r(v199, v219);
					(v222, v223) = (v154, v220);
					'l21: loop {
						v224 = any(&v222);
						if v224 {
							v228 = clt_r(v223, add_r(v199, v210));
							v229 = and_r(v222, v228);
							v230 = any(&v229);
							if v230 {
								ib4244bc04bf21cc1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v229, v198, v223);
								v234 = bic_r(v229, v153);
								v235 = any(&v234);
								if v235 {
									v238 = add_r(v223, splat(1u32 as u32));
									(v222, v223) = (v234, v238);
									continue 'l21;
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
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2f2c771142d98f6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ie878c4913f4a5bed(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic312735a785dfdf8(cx: Cx) {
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
	i0b0d525238669a11(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33c0990f38c0725(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v12 = add64(a0, splat64(24u64 as u64));
		v13 = lda_u64(v12, v0);
		v14 = add64(a0, splat64(8u64 as u64));
		v15 = lda_u64(v14, v0);
		v16 = add64(a0, splat64(40u64 as u64));
		v17 = lda_u64(v14, v0);
		v18 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v15, v16, v17, a1);
		v23 = lda_u32(add64(v13, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v18)), R([vdupq_n_u32(0); 1]))), v0);
		v26 = ceq_r(cne_r(and_r(v23, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v27 = v26;
		v28 = and_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			v31 = lda_u64(v12, v28);
			v32 = lda_u64(v14, v28);
			v33 = lda_u64(v14, v28);
			v34 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, v32, v16, v33, a1);
			v39 = lda_u32(add64(v31, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 1]))), v28);
			v42 = bsl_r(v28, clt_r(and_r(v39, splat(65535u32 as u32)), splat(51u32 as u32)), v26);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v26;
			break 'b3;
		}
	}
	return v45;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic37377137f88882b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v7: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: u64;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	'b3: {
		v7 = k;
		v51 = fla((cx.fp as u64).wrapping_add(17664), 216);
		v52 = (l64(a1)[first(&v7) & 7] as u64);
		v54 = eq64(a1, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			i7796438beaf46f68(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v7, a1);
			v59 = fla((cx.fp as u64).wrapping_add(45568), 216);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		} else {
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v7, v52);
			v63 = (cx.fp as u64).wrapping_add(45568);
			cpy(at((cx.fp as u64).wrapping_add(17664), iota(0), 216), [(v63 as u64); 8], &v7, 216);
			break 'b3;
		}
	}
	v67 = ld_u32(((cx.fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 216);
	v69 = ld_u32(((cx.fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 216);
	v71 = ld_u32(((cx.fp as u64).wrapping_add(17664).wrapping_add(12u64)) as *const u8, iota(0), 216);
	v73 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
	v75 = mul_r(add_r(v67, v69), a2);
	v76 = (!63u32);
	v78 = ((383u32 & v76)).wrapping_add(4194304u32);
	v81 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
	v101 = and_r(add_r(add_r(v97, mul_r(splat(8u32 as u32), v75)), splat(63u32 as u32)), splat(v76 as u32));
	v102 = mul_r(splat(4u32 as u32), v75);
	v105 = and_r(add_r(add_r(v101, v102), splat(63u32 as u32)), splat(v76 as u32));
	v108 = and_r(add_r(add_r(v105, v102), splat(63u32 as u32)), splat(v76 as u32));
	v109 = add64(a1, splat64(184u64 as u64));
	v110 = lda_u64(v109, v7);
	v112 = lda_u32(add64(v110, splat64(0u64 as u64)), v7);
	v113 = lda_u64(v109, v7);
	v115 = lda_u32(add64(v113, splat64(12u64 as u64)), v7);
	v116 = add_r(a2, splat(128u32 as u32));
	v118 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	v119 = R(core::array::from_fn(|r| vshlq_u32(v116.0[r], vdupq_n_s32(-7))));
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
	v128 = ceq_r(v115, splat(0u32 as u32));
	v129 = bic_r(v7, v128);
	v132 = bsl_r(v129, add_r(v112, mul_r(splat(2u32 as u32), v69)), splat(0u32 as u32));
	v134 = mul_r(mul_r(splat(2u32 as u32), v112), v126);
	v135 = mul_r(splat(4u32 as u32), v112);
	v138 = bsl_r(v122, add_r(v135, mul_r(splat(6u32 as u32), v71)), v134);
	v143 = and_r(add_r(add_r(v108, mul_r(mul_r(splat(384u32 as u32), v132), v118)), splat(63u32 as u32)), splat(v76 as u32));
	v148 = and_r(add_r(add_r(v143, mul_r(mul_r(splat(768u32 as u32), v132), v126)), splat(63u32 as u32)), splat(v76 as u32));
	v153 = and_r(add_r(add_r(v148, mul_r(mul_r(splat(128u32 as u32), v71), v119)), splat(63u32 as u32)), splat(v76 as u32));
	v157 = and_r(add_r(add_r(v153, mul_r(splat(256u32 as u32), v71)), splat(63u32 as u32)), splat(v76 as u32));
	v158 = mul_r(splat(4u32 as u32), v69);
	v163 = and_r(add_r(add_r(v157, mul_r(v158, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v168 = and_r(add_r(add_r(v163, mul_r(mul_r(splat(8u32 as u32), v69), a2)), splat(63u32 as u32)), splat(v76 as u32));
	v169 = add_r(v168, splat(64u32 as u32));
	v173 = and_r(add_r(add_r(v169, mul_r(splat(32u32 as u32), v138)), splat(63u32 as u32)), splat(v76 as u32));
	v174 = fla((cx.fp as u64).wrapping_add(26112), 104);
	{ let i = words1(iota(0)); stj_u64(v7, a0, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, splat(v78 as u32), |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v85, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v90, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v97, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v101, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v105, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v173, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v108, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v143, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v148, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v153, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v157, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v163, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v168, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, a2, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v112, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(68u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v115, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v71, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(76u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v69, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(80u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v67, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(84u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v118, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(88u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v119, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(92u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v126, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(96u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v7, v132, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add(100u64)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	return ;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic395f21765687b52(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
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
			v30 = ie28e000b26e792db(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i3273add54b1f5b3e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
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
				v53 = fla((cx.fp as u64).wrapping_add(8448), 368);
				v54 = fla((cx.fp as u64).wrapping_add(20224), 368);
				i0f0bea9c3d89449c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, splat(v22 as u32), v20, a2, v24);
				v56 = fla((cx.fp as u64).wrapping_add(52224), 368);
				cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v50, 368);
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v50, 368);
				v59 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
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
												v107 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, add64(v53, splat64(184u64 as u64)), v63, splat(v82 as u32));
												v108 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, v20, a2, v82);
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
										v118 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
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

/// `cache_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3c9c5b1021de3fe(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = i9e8955a00d9091ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3d517d164b281c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v21, v17);
		v24 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3e3871ac97910aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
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
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v193: u32;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: u64;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v223: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v266: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v256: u32;
	let mut v260: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: u32;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<1>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v363: R<1>;
	let mut v365: u32;
	let mut v369: R<1>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (cx.fp as u64).wrapping_add(7936);
	v70 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v72 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v72 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	core::ptr::copy((v70 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v75 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v67) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v97 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v102 = (((v93.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v97, splat(v102 as u32));
			v104 = v103;
			v105 = bic_r(v16, v104);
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
		v115 = and_r(v16, v114);
		v116 = bic_r(v16, v115);
		v117 = any(&v116);
		if v117 {
			v129 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v130 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v129);
			v132 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v132);
			v135 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v136 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v135);
			v138 = (((v83.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v138);
			v141 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v141);
			v144 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v145 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v144);
			v146 = v142.wrapping_add(324u64);
			v147 = (((v146 as u64)) as *const u32).read_unaligned();
			v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v97), splat(3u32 as u32))));
			v154 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v116, v151), 1);
			v156 = cne_r(v154, splat(1610612737u32 as u32));
			v157 = and_r(v116, v156);
			v158 = orr_r(v115, v157);
			v159 = bic_r(v116, v158);
			v160 = any(&v159);
			if v160 {
				'b17: {
					v163 = (((v86 as u64)) as *const u32).read_unaligned();
					v165 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v166 = (((v146 as u64)) as *const u32).read_unaligned();
					v170 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v166 as u32), v97), splat(0u32 as u32))));
					v173 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v159, v170), 1);
					v174 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v130, v173, v163);
					v175 = i5135ffdeafc697a5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v130, v139, v142, v97, v163);
					v176 = i66c2f5ef4b5abde8(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v130, v139, v142, v97, v163, v165);
					v177 = (cx.fp as u64).wrapping_add(22784);
					v178 = v83.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v69, v179);
					v182 = (((v83.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v183 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v69, v182);
					v185 = (((v83.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v186 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v69, v185);
					v187 = (cx.fp as u64).wrapping_add(24576);
					i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v83, v180, v183, 5u32, v165, 2u32, v186);
					v189 = (cx.fp as u64).wrapping_add(32256);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
					core::ptr::copy((v187 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
					v193 = (((v187.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v195 = cne_r(v175, splat(4294967295u32 as u32));
					v196 = and_r(v159, v195);
					v197 = bic_r(v159, v195);
					v198 = any(&v196);
					if v198 {
						'b18: {
							v201 = i6f955e4c037b107b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v196, v69, v130, v133, v136, v139, v177, v142, v145, v97, v174, v176, v163, v165);
							v202 = add_r(v174, splat(8u32 as u32));
							v205 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v196, v202), 1);
							v206 = iec99c19fc473bcc2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v196, v69, v139, v145, v201, v205, v175);
							v207 = mul_r(splat(4u32 as u32), v201);
							v210 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v207, splat(1u32 as u32))));
							v213 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v196, v210), 1);
							v216 = add64(v206, sx64(v213));
							v218 = lt64s(v216, splat64((0i64 as i64) as u64));
							v219 = and_r(v196, v218);
							v220 = any(&v219);
							if v220 {
								v225 = (((v178 as u64)) as *const u32).read_unaligned();
								v226 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v219, v69, v225);
								{ let a = [(v226.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v219); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v229 = v94.wrapping_add(360u64);
								(((v229 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v232 = orr_r(v158, v219);
								v235 = v232;
								break 'b18;
							} else {
								v235 = v158;
								break 'b18;
							}
						}
						v236 = bic_r(v196, v235);
						v237 = any(&v236);
						if v237 {
							v241 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v207, splat(2u32 as u32))));
							v243 = add64(splat64(v145 as u64), cat_w(v241, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v241); stj_u32(v236, (lo::<1, 2>(v206)), |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v246 = eq64(v206, splat64((0i64 as i64) as u64));
							v247 = eq64(v216, splat64((0i64 as i64) as u64));
							v248 = and_r(v246, splat(1));
							v251 = ceq_r(v248, and_r(v247, splat(1)));
							v252 = and_r(v236, v251);
							v253 = any(&v252);
							if v253 {
								v256 = (((v146 as u64)) as *const u32).read_unaligned();
								v260 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v256 as u32), v97), splat(3u32 as u32))));
								{ let i = words1(v260); stj_u32(v252, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b17;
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
				v223 = any(&v197);
				if v223 {
					'b27: {
						v266 = (((v146 as u64)) as *const u32).read_unaligned();
						v270 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v266 as u32), v97), splat(2u32 as u32))));
						v273 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v197, v270), 1);
						v275 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v273.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v276 = v275;
						v277 = and_r(v197, v276);
						v278 = any(&v277);
						if v278 {
							v281 = i947d719fa98979b9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v277, v130, v139, v142, v97, v163);
							v283 = bsl_r(v277, cne_r(v281, splat(4294967295u32 as u32)), v275);
							v286 = v283;
							break 'b27;
						} else {
							v286 = v275;
							break 'b27;
						}
					}
					v287 = v286;
					v288 = and_r(v197, v287);
					v289 = any(&v288);
					if v289 {
						'b34: {
							v291 = i947d719fa98979b9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v288, v130, v139, v142, v97, v163);
							v292 = and_r(v176, splat(2147483647u32 as u32));
							v293 = i6f955e4c037b107b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v288, v69, v130, v133, v136, v139, v177, v142, v145, v97, v174, v292, v163, v165);
							v294 = cne_r(v293, splat(4294967295u32 as u32));
							v296 = add_r(splat(v165.wrapping_mul(8u32) as u32), v292);
							v298 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v301 = add_r(add_r(splat(v298 as u32), mul_r(splat(128u32 as u32), v296)), splat(8u32 as u32));
							v304 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v288, v301), 1);
							v305 = cne_r(v304, splat(0u32 as u32));
							v308 = and_r(v305, splat(if ((v193 != 0u32)) { u32::MAX } else { 0 }));
							v309 = and_r(v288, v308);
							v310 = any(&v309);
							if v310 {
								'b35: {
									v313 = i6f955e4c037b107b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v309, v69, v130, v133, v136, v139, v177, v142, v145, v97, v174, v176, v163, v165);
									v314 = add_r(v174, splat(8u32 as u32));
									v317 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v309, v314), 1);
									v318 = fla((cx.fp as u64).wrapping_add(28672), 176);
									cpy(at((cx.fp as u64).wrapping_add(28672), iota(0), 176), [(v69 as u64); 8], &v309, 176);
									v320 = mul_r(splat(8u32 as u32), v291);
									v323 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v320, splat(2u32 as u32))));
									v325 = add64(splat64(v139 as u64), cat_w(v323, R([vdupq_n_u32(0); 1])));
									v326 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v309, v323), 1);
									v327 = iab7490ee85dd7124(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v309, v318, splat64(v145 as u64), v313, v317, v326);
									v331 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v313), splat(2u32 as u32))));
									v334 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v309, v331), 1);
									v336 = cat_w(sub_r(splat(4294967295u32 as u32), v334), R([vdupq_n_u32(0); 1]));
									v337 = ceq_r(v327, splat(4294967295u32 as u32));
									v338 = v337;
									v339 = bic_r(v309, v338);
									v340 = any(&v339);
									if v340 {
										v349 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v339, v323), 1);
										v352 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v320, splat(1u32 as u32))));
										v355 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v339, v352), 1);
										v357 = i6a8760dbbd14004e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v339, v69, v349, v327, sub_r(v355, splat(1u32 as u32)));
										v359 = bsl_r(v339, lt64s(v357, v336), v337);
										v362 = v359;
										break 'b35;
									} else {
										v362 = v337;
										break 'b35;
									}
								}
								v363 = bsl_r(v309, v362, splat(if false { u32::MAX } else { 0 }));
								v343 = v363;
								break 'b34;
							} else {
								v343 = splat(if false { u32::MAX } else { 0 });
								break 'b34;
							}
						}
						v345 = orr_r(v294, v343);
						v346 = and_r(v288, v345);
						v347 = any(&v346);
						if v347 {
							v365 = (((v146 as u64)) as *const u32).read_unaligned();
							v369 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v365 as u32), v97), splat(3u32 as u32))));
							{ let i = words1(v369); stj_u32(v346, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
			return ;
		}
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ee4e7dc23d6e88(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i6ce0568925f38081(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

