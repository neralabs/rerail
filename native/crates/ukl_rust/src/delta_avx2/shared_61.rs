//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic329230dca617f99(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<2>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v59: u64;
	let mut v60: u64;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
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
	let mut v280: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v267: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u64;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v339: u64;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v361: R<1>;
	v8 = k;
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(49152);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(32256), v8, v59.wrapping_sub(v60));
	v63 = fla((fp as u64).wrapping_add(7936), 176);
	v64 = (l64(v63)[first(&v8) & 7] as u64);
	core::ptr::copy((v64 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v66 = if873a0907899c359(cx, fp.wrapping_add(32256), v8, a3, a27);
	v68 = ceq_r(v66, splat(4294967295u32 as u32));
	v69 = and_r(v8, v68);
	v70 = bic_r(v8, v69);
	v71 = any(&v70);
	if v71 {
		v73 = (words1(v66)[first(&v70) & 7] as u32);
		v74 = i27891ce86ca6cef4(cx, fp.wrapping_add(32256), v70, a3, v73);
		v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v70);
		v77 = mul_r(v66, v76);
		v80 = add64(splat64(a1 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v82 = lda_u32(add64(a3, splat64(16u64 as u64)), v70);
		v83 = mul_r(v66, v82);
		v85 = add64(splat64(a2 as u64), cat_w(v83, R([vdupq_n_u32(0); 1])));
		v89 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v91 = mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v92 = add64(splat64(a4 as u64), v91);
		v93 = add64(splat64(a5 as u64), v91);
		v95 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v89.0[r], v70.0[r]) }]);
		v96 = cne_r(v95, splat(0u32 as u32));
		v97 = v96;
		v98 = bic_r(v70, v97);
		v100 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v89.0[r], v98.0[r]) }]);
		v103 = orr_r(v96, cne_r(v100, splat(0u32 as u32)));
		v104 = and_r(v70, v103);
		v105 = orr_r(v69, v104);
		v106 = bic_r(v70, v105);
		v107 = any(&v106);
		if v107 {
			v112 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
			v113 = lda_u32(a3, v106);
			v118 = lda_u32_o(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v106);
			v120 = cge_r(v112, v118);
			v121 = and_r(v106, v120);
			v122 = orr_r(v105, v121);
			v123 = bic_r(v106, v122);
			v124 = any(&v123);
			if v124 {
				v128 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v77.0[r], v123.0[r]) }]);
				v129 = i6c2029adf23c09f0(cx, fp.wrapping_add(32256), v123, v59, v128);
				v131 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v77.0[r], v123.0[r]) }]);
				v132 = i6c2029adf23c09f0(cx, fp.wrapping_add(32256), v123, v59, v131);
				v134 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v123, v83), 1);
				v136 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v123, v83), 1);
				v137 = (words1(v134)[first(&v123) & 7] as u32);
				v138 = (words1(v136)[first(&v123) & 7] as u32);
				v139 = ia48e6370cb6ee608(cx, fp.wrapping_add(32256), v123, v129, v132, v112, v137, v138);
				v140 = mul_r(splat(8u32 as u32), v112);
				v146 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v123);
				v147 = ceq_r(v139, splat(4294967295u32 as u32));
				v150 = orr_r(v147, ceq_r(v146, splat(268435455u32 as u32)));
				v151 = and_r(v123, v150);
				v152 = orr_r(v122, v151);
				v153 = bic_r(v123, v152);
				v154 = any(&v153);
				if v154 {
					v161 = add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
					v162 = lda_u32(v161, v153);
					v168 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
					v169 = mul_r(splat(8u32 as u32), v168);
					v175 = lda_u32_o(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
					v181 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
					v187 = lda_u32_o(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v153);
					v188 = cne_r(v162, splat(6u32 as u32));
					v189 = ceq_r(v162, splat(6u32 as u32));
					v190 = ceq_r(v162, splat(7u32 as u32));
					v191 = orr_r(v189, v190);
					v192 = v190;
					v193 = and_r(v153, v192);
					v194 = bic_r(v153, v192);
					v200 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v193);
					v201 = bsl_r(v194, v146, v200);
					v203 = ceq_r(v201, splat(268435455u32 as u32));
					v204 = and_r(v153, v203);
					v205 = orr_r(v152, v204);
					v206 = bic_r(v153, v205);
					v207 = any(&v206);
					if v207 {
						v214 = lda_u32_o(add64(v80, mul64(cat_w(add_r(splat(2u32 as u32), v139), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v206);
						v215 = i6c2029adf23c09f0(cx, fp.wrapping_add(32256), v206, v59, v214);
						(v218, v219) = (v206, 0u32);
						'l11: loop {
							'b16: {
								v220 = any(&v218);
								if v220 {
									v227 = clt_r(splat(v219 as u32), v187);
									v228 = and_r(v218, v227);
									v229 = any(&v228);
									if v229 {
										'b21: {
											v232 = i096c3b317d3598f7(cx, fp.wrapping_add(32256), v228, v59, v175, v181, v219);
											v233 = v219.wrapping_add(1u32);
											v235 = clt_r(splat(v233 as u32), v187);
											v236 = and_r(v228, v235);
											v237 = any(&v236);
											if v237 {
												v240 = fla((fp as u64).wrapping_add(23808), 128);
												v242 = ((v219 as u64)).wrapping_mul(8u64);
												stj_u64(v236, v232, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v242 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b21;
											} else {
												break 'b21;
											}
										}
										'b27: {
											v247 = v188;
											v248 = and_r(v228, v247);
											v249 = any(&v248);
											if v249 {
												i85863e8d580394d4(cx, fp.wrapping_add(32256), v248, v215, v146, splat(v219 as u32), v232);
												break 'b27;
											} else {
												break 'b27;
											}
										}
										'b33: {
											v254 = v191;
											v255 = and_r(v228, v254);
											v256 = any(&v255);
											if v256 {
												v259 = ceq_r(splat(v233 as u32), v187);
												v260 = and_r(v255, v259);
												v261 = bic_r(v255, v259);
												v267 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v260);
												i85863e8d580394d4(cx, fp.wrapping_add(32256), v255, v215, v201, splat(v219 as u32), bsl_w(v261, v232, cat_w(sub_r(splat(4294967295u32 as u32), v267), R([vdupq_n_u32(0); 1]))));
												break 'b33;
											} else {
												break 'b33;
											}
										}
										v274 = bic_r(v228, v205);
										v275 = any(&v274);
										if v275 {
											(v218, v219) = (v274, v233);
											continue 'l11;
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
							'b22: {
								v222 = v188;
								v223 = and_r(v206, v222);
								v224 = any(&v223);
								if v224 {
									v280 = lda_u64(add64(v215, splat64(600u64 as u64)), v223);
									sta_u32_o(add64(v215, add64(v280, cat_w(mul_r(splat(4u32 as u32), v146), R([vdupq_n_u32(0); 1])))), v223, splat((-1i64 as i32) as u32));
									id975a4156e7c67d8(cx, fp.wrapping_add(33792), v223, v215, v146, splat((-1i64 as i32) as u32));
									break 'b22;
								} else {
									break 'b22;
								}
							}
							'b28: {
								v290 = v191;
								v291 = and_r(v206, v290);
								v292 = any(&v291);
								if v292 {
									v295 = lda_u64(add64(v215, splat64(600u64 as u64)), v291);
									sta_u32_o(add64(v215, add64(v295, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1])))), v291, splat((1i64 as i32) as u32));
									id975a4156e7c67d8(cx, fp.wrapping_add(33792), v291, v215, v201, splat((1i64 as i32) as u32));
									break 'b28;
								} else {
									break 'b28;
								}
							}
							v306 = cne_r(v136, splat(4u32 as u32));
							v307 = and_r(v206, v306);
							v308 = orr_r(v205, v307);
							v309 = bic_r(v206, v308);
							v310 = any(&v309);
							if v310 {
								'b38: {
									v312 = add64(v80, splat64(40u64 as u64));
									v313 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v77.0[r], v309.0[r]) }]);
									v314 = i6c2029adf23c09f0(cx, fp.wrapping_add(32256), v309, v59, v313);
									v315 = (l64(v132)[first(&v309) & 7] as u64);
									v317 = eq64(v132, splat64(v315 as u64));
									v318 = bic_r(v309, v317);
									v319 = (l64(v314)[first(&v309) & 7] as u64);
									v321 = eq64(v314, splat64(v319 as u64));
									v322 = bic_r(v309, v321);
									v323 = orr_r(v318, v322);
									v324 = any(&v323);
									if v324 {
										v327 = (l64(v80)[first(&v309) & 7] as u64);
										v328 = (words1(v134)[first(&v309) & 7] as u32);
										v329 = (words1(v136)[first(&v309) & 7] as u32);
										v330 = (fp as u64).wrapping_add(27904);
										v331 = (fp as u64).wrapping_add(35840);
										i012cb8e6f104af88(cx, fp.wrapping_add(32256), v309, v327, v132, v314, 2u32, v328, v329, splat64(0u64 as u64), v330.wrapping_sub(v331));
										break 'b38;
									} else {
										v335 = (l64(v80)[first(&v309) & 7] as u64);
										v336 = (words1(v134)[first(&v309) & 7] as u32);
										v337 = (words1(v136)[first(&v309) & 7] as u32);
										v338 = (fp as u64).wrapping_add(27904);
										v339 = (fp as u64).wrapping_add(35840);
										i457f0031d8d30ec0(cx, fp.wrapping_add(32256), v309, v335, v315, v319, 2u32, v336, v337, 0u64, v338.wrapping_sub(v339));
										break 'b38;
									}
								}
								v343 = fla((fp as u64).wrapping_add(27904), 56);
								v344 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v77.0[r], v309.0[r]) }]);
								v345 = i6c2029adf23c09f0(cx, fp.wrapping_add(32256), v309, v59, v344);
								v346 = fla((fp as u64).wrapping_add(23808), 128);
								v347 = sub_r(v187, splat(1u32 as u32));
								v348 = R([{ let r = 0usize; vshlq_u32(v139.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
								ie337dd998a90dbd5(cx, fp.wrapping_add(32256), v309, splat64(v59 as u64), v129, v343, v345, v139, v346, v347, splat(if true { u32::MAX } else { 0 }), orr_r(v348, add_r(v201, splat(1u32 as u32))));
								v352 = bic_r(v309, v290);
								sta_u32(v161, v309, bsl_r(v352, splat(3u32 as u32), splat(4u32 as u32)));
								v355 = and_r(v309, v290);
								v356 = any(&v355);
								if v356 {
									v358 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v77.0[r], v355.0[r]) }]);
									v359 = i6c2029adf23c09f0(cx, fp.wrapping_add(32256), v355, v59, v358);
									v361 = lda_u32_o(add64(v132, splat64(360u64 as u64)), v355);
									i0060d3e856252c5c(cx, fp.wrapping_add(32256), v355, v359, v361, v139, v215, v201);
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
	} else {
		return ;
	}
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic32e6ad244b8435d(cx: Cx) {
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
	i53ce6cb5331dc88e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33996bc12edc626(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	v1 = k;
	v10 = i64f98241c5359661(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4c6a4ddfdf41267b(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i9a3e481a69398d33(cx, fp.wrapping_add(3072), v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic373679971217eaf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = iaadc88d09790bfe9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i0bed76659b814a69(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3769cb257134eb6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v19 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v23 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v26 = cne_r(v23, splat(0u32 as u32));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v34 = lda_u64_o(add64(a0, add64(v19, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v27);
			v40 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28);
			v42 = bsl_w(v28, sx64(v40), v34);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i7c7f584ce0973c87(cx, fp.wrapping_add(0), v0, v9, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic37d843eea7eb416(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	v2 = k;
	(v17, v18, v19, v20, v21, v22, v23) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v24 = any(&v17);
			if v24 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v17);
				v42 = lda_u32(add64(v38, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v17);
				v43 = clt_r(splat(v18 as u32), v42);
				v46 = and_r(v43, clt_r(v19, splat(2u32 as u32)));
				v47 = and_r(v17, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(46592), v47, v52, a3, splat(v18 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i1b1f4e6e9e430634(cx, fp.wrapping_add(46592), v56, a0, a1, a2, v18);
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 1])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v19, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v20);
									v85 = i3b13a21caf7cf869(cx, fp.wrapping_add(46592), v73, a0, a1, a2, v18);
									v86 = bsl_w(v73, v85, v21);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v20, v21);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v22);
									v94 = i3b13a21caf7cf869(cx, fp.wrapping_add(46592), v74, a0, a1, a2, v18);
									v95 = bsl_w(v74, v94, v23);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v22, v23);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v19, splat(1u32 as u32)), v19);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v19, v20, v21, v22, v23);
							break 'b17;
						}
					}
					if v48 {
						v103 = v18.wrapping_add(1u32);
						(v17, v18, v19, v20, v21, v22, v23) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v26, v27, v28, v29, v30) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
					break 'b6;
				}
			} else {
				(v26, v27, v28, v29, v30) = (v19, v20, v22, v21, v23);
				break 'b6;
			}
		}
		'b12: {
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				v106 = (fp as u64).wrapping_add(11264);
				v107 = (fp as u64).wrapping_add(64512);
				ia388d1c4fd47638b(cx, fp.wrapping_add(46592), v2, a0, a4, v106.wrapping_sub(v107));
				break 'b12;
			} else {
				v111 = (fp as u64).wrapping_add(11264);
				v112 = (fp as u64).wrapping_add(64512);
				ia4566d0e3873dd41(cx, fp.wrapping_add(46592), v2, v31, a4, v111.wrapping_sub(v112));
				break 'b12;
			}
		}
		v116 = fla((fp as u64).wrapping_add(11568), 368);
		stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 368)) as *mut u8);
		v118 = fla((fp as u64).wrapping_add(11544), 368);
		v119 = cat_w(v27, R([vdupq_n_u32(0); 1]));
		stj_u64(v2, orr_r(v119, shl64(cat_w(v28, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 368)) as *mut u8);
		v124 = fla((fp as u64).wrapping_add(11528), 368);
		stj_u64(v2, v29, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 368)) as *mut u8);
		v126 = fla((fp as u64).wrapping_add(11536), 368);
		stj_u64(v2, v30, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 368)) as *mut u8);
		v128 = fla((fp as u64).wrapping_add(11264), 368);
		v129 = fla((fp as u64).wrapping_add(34816), 368);
		cpyb((fp as u64).wrapping_add(34816).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic40d464542a5e34a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	v1 = k;
	v24 = (!63u32);
	v27 = add64(a0, splat64(((((623u32 & v24)) as u64)) as u64));
	v30 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	v31 = mul_r(splat(4u32 as u32), a1);
	v34 = and_r(add_r(add_r(splat(64u32 as u32), v31), splat(63u32 as u32)), splat(v24 as u32));
	v37 = and_r(add_r(add_r(v34, v31), splat(63u32 as u32)), splat(v24 as u32));
	v40 = and_r(add_r(add_r(v37, v31), splat(63u32 as u32)), splat(v24 as u32));
	v42 = mul_r(splat(4u32 as u32), add_r(v30, splat(1u32 as u32)));
	v45 = and_r(add_r(add_r(v40, v42), splat(63u32 as u32)), splat(v24 as u32));
	v48 = and_r(add_r(add_r(v45, v42), splat(63u32 as u32)), splat(v24 as u32));
	v51 = and_r(add_r(add_r(v48, v31), splat(63u32 as u32)), splat(v24 as u32));
	v54 = and_r(add_r(add_r(v51, v31), splat(63u32 as u32)), splat(v24 as u32));
	v57 = and_r(add_r(add_r(v54, v31), splat(63u32 as u32)), splat(v24 as u32));
	v59 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v62 = and_r(add_r(add_r(v57, v59), splat(63u32 as u32)), splat(v24 as u32));
	v65 = and_r(add_r(add_r(v62, v31), splat(63u32 as u32)), splat(v24 as u32));
	v68 = and_r(add_r(add_r(v65, v59), splat(63u32 as u32)), splat(v24 as u32));
	v69 = fla((fp as u64).wrapping_add(3072), 64);
	v70 = add64(splat64(a2 as u64), v69);
	stj_u64(v1, v27, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v30, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v34, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v37, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v40, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v45, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v48, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v54, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v57, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v62, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v65, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic42343ed8b7c7b86(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v57: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: u64;
	let mut v79: u64;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	v1 = k;
	v17 = fla((fp as u64).wrapping_add(13568), 24);
	v18 = (fp as u64).wrapping_add(13568);
	v19 = (fp as u64).wrapping_add(19968);
	i97bcb00c07ddb155(cx, fp.wrapping_add(16896), v1, a1, a4, v18.wrapping_sub(v19));
	v23 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v25 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v27 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v29 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v31 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v33 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v34 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v36 = ia0c4c2739b7a7418(cx, fp.wrapping_add(16896), v1, a0, a1, v23);
	{ let v: R<2> = v36; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v38 = fla((fp as u64).wrapping_add(14592), 4);
	v39 = i97deb0b2daf68b5d(cx, fp.wrapping_add(16896), v1, a1, a2, v25);
	v40 = i97deb0b2daf68b5d(cx, fp.wrapping_add(16896), v1, a1, a2, v23);
	{ let v: R<2> = sub64(v39, v40); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v44 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<2> = cat_w(v29, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v47 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<2> = cat_w(v31, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v50 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<2> = cat_w(v27, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v53 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<2> = cat_w(v33, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v57 = 0u32;
	'l1: loop {
		v59 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v60 = lo::<1, 2>(v59);
		v62 = ((v57 as u64)).wrapping_mul(8u64);
		v79 = v62.wrapping_shl(5u64 as u32);
		v64 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v65 = add_r(v60, splat(40u32 as u32));
		v67 = i518cbfeb7a5c6e70(cx, fp.wrapping_add(18944), v1, a3, v65, a4, v57, v64);
		v68 = any(&v1);
		if v68 {
			v70 = v57.wrapping_add(1u32);
			if v68 {
				if ((v70 < 6u32)) {
					v57 = v70;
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

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic42ae1faad1f46a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b4: {
		v1 = k;
		v14 = (fp as u64).wrapping_add(7168);
		v15 = (fp as u64).wrapping_add(16384);
		v16 = (fp as u64).wrapping_add(44032);
		i8be99e67e4606fc5(cx, fp.wrapping_add(34304), v1, a0, v15.wrapping_sub(v16));
		v19 = fla((fp as u64).wrapping_add(16384), 20);
		v20 = (l64(v19)[first(&v1) & 7] as u64);
		core::ptr::copy((v20 as u64) as *const u8, (v15 as u64) as *mut u8, 20);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 20);
		v24 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v25 = (v24 as u32);
		v26 = v14.wrapping_add(40u64);
		v27 = (fp as u64).wrapping_add(17152);
		v28 = (fp as u64).wrapping_add(51712);
		ic0ae043ee8f5df4c(cx, fp.wrapping_add(34304), v1, a0, a1, v27.wrapping_sub(v28));
		v31 = fla((fp as u64).wrapping_add(17152), 248);
		v32 = (l64(v31)[first(&v1) & 7] as u64);
		core::ptr::copy((v32 as u64) as *const u8, (v27 as u64) as *mut u8, 248);
		core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 248);
		v35 = i2764854be46f575a(cx, fp.wrapping_add(34304), v1, v26);
		v39 = (((a1.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v35)) {
			v42 = 1u32;
			'l3: loop {
				v43 = v42.wrapping_mul(2u32);
				v44 = any(&v1);
				if v44 {
					if ((v43 < v35)) {
						v42 = v43;
						continue 'l3;
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	v47 = fla((fp as u64).wrapping_add(25088), 288);
	v48 = add64(splat64(a2 as u64), v47);
	v49 = add64(v48, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 288), [(v14.wrapping_add(0u64) as u64); 8], &v1, 20);
	cpy(at((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(40u64), iota(0), 288), [(v26 as u64); 8], &v1, 248);
	stj_u32(v1, splat(v25 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v1, splat(v35 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v1, splat(v39 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v1, splat(v46 as u32), |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43c29c008827f0f(cx: Cx) {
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
	i87dab44203d440ca(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43f8030f35ccf52(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = (((base_on(&v35, (a4.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = cne_r(v44, splat(v48 as u32));
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic46203bfd44404bf(cx: Cx) {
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
	i2ae353e92f00b1d5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `i128_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48ce579c099fd04(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: u64) {
	let mut v5: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v5 = k;
	v11 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v12 = a1;
	v13 = mul64(v11, v12);
	v14 = { let w0 = l64(v11); let w1 = l64(v12); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
	v16 = lt64s(a1, splat64((0i64 as i64) as u64));
	v17 = bic_r(v5, v16);
	v19 = sub64(v14, bsl_w(v17, splat64(0u64 as u64), v11));
	v20 = shr64(v13, (16u64 as u32) % 64);
	v22 = orr_r(v20, shl64(v19, (48u64 as u32) % 64));
	v24 = sar64(v19, ((16i64 as i64) as u32) % 64);
	v25 = fla((fp as u64).wrapping_add(1536), 16);
	v26 = add64(splat64(a2 as u64), v25);
	stj_u64(v5, v22, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v5, v24, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4f8be6c6f6548b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v25: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ic2fb090a73853aa0(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = ifd89d7f4b90916b7(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ic7cffc1bc0392afa(cx, fp.wrapping_add(1536), v43, a0, splat(a1 as u32), v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5583dcf0a8a70b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v45: i64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v250: R<1>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v247: u32;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v211: R<1>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v280: u32;
	let mut v282: u32;
	let mut v283: u32;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u64;
	let mut v299: u32;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: bool;
	let mut v305: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: bool;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v309: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u32;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u64;
	let mut v368: i64;
	let mut v370: i64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v232: u32;
	let mut v378: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v715: R<1>;
	let mut v716: u32;
	let mut v717: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v313: u32;
	let mut v381: R<2>;
	let mut v385: bool;
	let mut v424: bool;
	let mut v705: u32;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u64;
	let mut v723: u64;
	let mut v724: u32;
	let mut v725: u32;
	let mut v728: u32;
	let mut v729: u64;
	let mut v730: u64;
	let mut v731: u64;
	let mut v733: u64;
	let mut v735: u64;
	let mut v737: u64;
	let mut v738: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: bool;
	let mut v224: u32;
	let mut v314: bool;
	let mut v389: u32;
	let mut v390: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v406: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v413: u64;
	let mut v415: u32;
	let mut v676: u32;
	let mut v677: u32;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v756: R<1>;
	let mut v760: R<1>;
	let mut v758: bool;
	let mut v317: R<1>;
	let mut v434: u64;
	let mut v427: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v764: u32;
	let mut v766: u32;
	let mut v777: u64;
	let mut v779: bool;
	let mut v435: u64;
	let mut v436: bool;
	let mut v693: u32;
	let mut v694: u32;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v816: u32;
	let mut v783: R<1>;
	let mut v438: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v786: u32;
	let mut v788: u32;
	let mut v790: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v807: u64;
	let mut v809: bool;
	let mut v813: R<1>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v448: bool;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v574: u32;
	let mut v575: bool;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: u32;
	let mut v596: u32;
	let mut v597: u64;
	let mut v599: u32;
	let mut v600: u32;
	let mut v613: u64;
	let mut v615: u64;
	let mut v618: u64;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v623: u32;
	let mut v625: u32;
	let mut v626: u32;
	let mut v640: u64;
	let mut v642: R<2>;
	let mut v645: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v648: bool;
	let mut v649: u64;
	let mut v650: u64;
	let mut v478: bool;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v656: u32;
	let mut v657: R<1>;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v664: u32;
	let mut v665: R<1>;
	let mut v488: u32;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v554: u32;
	let mut v494: u32;
	let mut v522: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v516: u64;
	let mut v519: u32;
	let mut v542: u64;
	let mut v535: u64;
	let mut v536: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v540: u64;
	let mut v544: u64;
	let mut v546: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v45 = 0i64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(248u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (fp as u64).wrapping_add(12800);
						v87 = (fp as u64).wrapping_add(49152);
						i3621b3955dded18d(cx, fp.wrapping_add(44032), v9, v50, v75, v85, v86.wrapping_sub(v87));
						v90 = (fp as u64).wrapping_add(44032);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (fp as u64).wrapping_add(44080);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						if432794341ddcf19(cx, fp.wrapping_add(44032), v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v18);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (fp as u64).wrapping_add(44032);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (fp as u64).wrapping_add(44072);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (fp as u64).wrapping_add(44128);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (fp as u64).wrapping_add(46592);
								v189 = (fp as u64).wrapping_add(55296);
								ic1404beefdabbc52(cx, fp.wrapping_add(51712), v9, v51, v187, v188.wrapping_sub(v189));
								v192 = (fp as u64).wrapping_add(51712);
								core::ptr::copy((v188 as u64) as *const u8, (v192 as u64) as *mut u8, 88);
								v194 = (fp as u64).wrapping_add(54528);
								i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v9, v192, 4294967295u32, v194);
								v196 = (fp as u64).wrapping_add(62464);
								v197 = (fp as u64).wrapping_add(79360);
								i8bc7d036814ac328(cx, fp.wrapping_add(66560), v9, v194, v196.wrapping_sub(v197));
								v200 = (fp as u64).wrapping_add(64512);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (fp as u64).wrapping_add(44544);
								core::ptr::copy((v196 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v196 as u64) as *const u8, (v204 as u64) as *mut u8, 64);
								v206 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v196 as u64) as *const u8, (v206 as u64) as *mut u8, 64);
								v208 = ib6ae236d43957a12(cx, fp.wrapping_add(44032), v9, a1, v50, v175, v206, 0u32, v153, 0u32, v172, a2);
								if ((!v208)) {
									v217 = orr_r(v173, v9);
									v220 = v217;
									break 'b52;
								} else {
									v220 = v173;
									break 'b52;
								}
							}
							v221 = bic_r(v9, v220);
							v222 = any(&v221);
							if v222 {
								v224 = v172.wrapping_add(1u32);
								if v222 {
									if ((v224 < v61)) {
										(v172, v173) = (v224, v220);
										continue 'l32;
									} else {
										v211 = v220;
										break 'b33;
									}
								} else {
									v211 = v220;
									break 'b33;
								}
							} else {
								v211 = v220;
								break 'b33;
							}
						}
					} else {
						v211 = v154;
						break 'b33;
					}
				}
				v212 = bic_r(v9, v211);
				v213 = any(&v212);
				if v213 {
					v232 = v153.wrapping_add(1u32);
					if v213 {
						if ((v232 < v59)) {
							(v153, v154) = (v232, v211);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v240, v241, v242, v243, v244, v245) = (v9, 0u32, splat(v36 as u32), v18, splat64(v45 as u64), splat64(v45 as u64));
				'l18: loop {
					'b49: {
						v247 = v140.wrapping_add(v241.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v263 = v55.wrapping_add(v241);
								v264 = (fp as u64).wrapping_add(44032);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v264 as u64) as *mut u8, 104); }
								v266 = (fp as u64).wrapping_add(44072);
								v267 = (((base_on(&v240, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v268 = (fp as u64).wrapping_add(44128);
								v269 = (((base_on(&v240, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v275 = v267.wrapping_add(v241.wrapping_mul(v269).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v276 = (fp as u64).wrapping_add(17920);
								v277 = (fp as u64).wrapping_add(47616);
								ic1404beefdabbc52(cx, fp.wrapping_add(44032), v240, v51, v275, v276.wrapping_sub(v277));
								v280 = v59.wrapping_add(v263);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v264 as u64) as *mut u8, 104); }
								v282 = (((base_on(&v240, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v283 = (((base_on(&v240, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v293 = (((base_on(&v240, (v51.wrapping_add(((v282.wrapping_add(v280.wrapping_mul(v283).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v294 = (fp as u64).wrapping_add(13824);
								v295 = (fp as u64).wrapping_add(59392);
								i2eafe1d5e1952f02(cx, fp.wrapping_add(44032), v240, v276, v293, v294.wrapping_sub(v295));
								v299 = (((base_on(&v240, (v294.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v300 = bsl_r(v240, splat(v299 as u32), v242);
								v301 = v247.wrapping_add(8u32);
								v302 = v299;
								v303 = (v302 == 5u32);
								if v303 {
									v309 = 2u32;
									break 'b46;
								} else {
									v309 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v303 {
									v313 = v263;
									break 'b67;
								} else {
									v313 = 0u32;
									break 'b67;
								}
							}
							v314 = ib6ae236d43957a12(cx, fp.wrapping_add(44032), v240, a1, v50, v301, v294, v309, v241, v313, 0u32, a2);
							if ((!v314)) {
								v317 = orr_r(v243, v240);
								(v256, v257, v258, v259) = (v317, v300, v244, v245);
								break 'b49;
							} else {
								(v256, v257, v258, v259) = (v243, v300, v244, v245);
								break 'b49;
							}
						} else {
							v305 = any(&v240);
							if v305 {
								'b59: {
									v320 = (fp as u64).wrapping_add(44032);
									core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(44072);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(44128);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v241.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(46592);
									v333 = (fp as u64).wrapping_add(55296);
									v334 = v332.wrapping_sub(v333);
									ic1404beefdabbc52(cx, fp.wrapping_add(51712), v240, v51, v331, v334);
									v336 = (fp as u64).wrapping_add(51712);
									core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v338 = (fp as u64).wrapping_add(54528);
									i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v240, v336, 4294967295u32, v338);
									v340 = (fp as u64).wrapping_add(62464);
									v341 = (fp as u64).wrapping_add(79360);
									v342 = v340.wrapping_sub(v341);
									i8bc7d036814ac328(cx, fp.wrapping_add(66560), v240, v338, v342);
									v344 = (fp as u64).wrapping_add(64512);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(44544);
									core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									v348 = (fp as u64).wrapping_add(13568);
									core::ptr::copy((v340 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v340 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v348 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v355 = (((v322 as u64)) as *const u32).read_unaligned();
									v356 = (((v324 as u64)) as *const u32).read_unaligned();
									v362 = v355.wrapping_add(v241.wrapping_mul(v356).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v363 = (fp as u64).wrapping_add(25600);
									v364 = (fp as u64).wrapping_add(47616);
									ic1404beefdabbc52(cx, fp.wrapping_add(44032), v240, v51, v362, v363.wrapping_sub(v364));
									v368 = (((v363.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v370 = (((v363.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v371 = bsl_w(v240, splat64(v368 as u64), v244);
									v372 = bsl_w(v240, splat64(v370 as u64), v245);
									v373 = ie2dff35391d317a7(cx, fp.wrapping_add(44032), v240, v49, v59, v241);
									if ((v63 > 16u32)) {
										v378 = (words1(ge64s(v372, v371))[first(&v240) & 7] != 0);
										if v378 {
											v381 = v372;
											v385 = (words1(ge64(sub64(v381, v371), splat64(262144u64 as u64)))[first(&v240) & 7] != 0);
											if v385 {
												'b91: {
													core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v389 = (((v322 as u64)) as *const u32).read_unaligned();
													v390 = (((v324 as u64)) as *const u32).read_unaligned();
													v396 = v389.wrapping_add(v241.wrapping_mul(v390).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v397 = (fp as u64).wrapping_add(31488);
													v398 = (fp as u64).wrapping_add(67072);
													ib2345fd8e7cc0ca6(cx, fp.wrapping_add(44032), v240, a0, v241, 0u32, v63, v396, v397.wrapping_sub(v398));
													v401 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v397 as u64) as *const u8, (v401 as u64) as *mut u8, 88);
													v403 = (fp as u64).wrapping_add(46848);
													i7da12cfeac72bd62(cx, fp.wrapping_add(58880), v240, v401, 4294967295u32, v403);
													v405 = (fp as u64).wrapping_add(54784);
													v406 = (fp as u64).wrapping_add(71680);
													v407 = v405.wrapping_sub(v406);
													i8bc7d036814ac328(cx, fp.wrapping_add(58880), v240, v403, v407);
													v409 = (fp as u64).wrapping_add(56832);
													core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
													v411 = (fp as u64).wrapping_add(29440);
													v413 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v405 as u64) as *const u8, (v413 as u64) as *mut u8, 64);
													v415 = (((v413 as u64)) as *const u32).read_unaligned();
													if ((v415 == 0u32)) {
														v434 = 0u64;
														break 'b91;
													} else {
														v427 = (fp as u64).wrapping_add(44080);
														v428 = (((v427 as u64)) as *const u64).read_unaligned();
														v429 = (fp as u64).wrapping_add(44088);
														v430 = (((v429 as u64)) as *const u64).read_unaligned();
														v432 = 8u64.wrapping_mul(v428.wrapping_add(v430));
														v434 = v432;
														break 'b91;
													}
												}
												'b105: {
													v435 = v434.wrapping_add(128u64);
													v436 = (v373 != 0u32);
													if v436 {
														v438 = i0a4a66e4fbd00dfe(cx, fp.wrapping_add(44032), v240, a0, v241, v63);
														v439 = bsl_r(v240, splat(if v438 { u32::MAX } else { 0 }), splat(if v436 { u32::MAX } else { 0 }));
														v442 = v439;
														break 'b105;
													} else {
														v442 = splat(if v436 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v305 {
														(v444, v445, v446, v447) = (v240, 0u32, splat64(v435 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v448 = (v445 > 0u32);
																if v448 {
																	v457 = bsl_r(v444, splat(if ((v373 == 0u32)) { u32::MAX } else { 0 }), splat(if v448 { u32::MAX } else { 0 }));
																	v460 = v457;
																	break 'b118;
																} else {
																	v460 = splat(if v448 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v461 = v460;
																v462 = bic_r(v444, v461);
																v463 = (v445 == 1u32);
																if v463 {
																	v466 = bsl_r(v462, splat(if ((v373 != 2u32)) { u32::MAX } else { 0 }), splat(if v463 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b125;
																} else {
																	v469 = splat(if v463 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v472 = orr_r(v460, and_r(v469, v442));
																v473 = and_r(v444, v472);
																v474 = bic_r(v444, v473);
																v475 = bic_r(v474, v243);
																v476 = any(&v475);
																if v476 {
																	'b134: {
																		v478 = (v445 == 0u32);
																		if v478 {
																			v488 = 1u32;
																			break 'b134;
																		} else {
																			if v463 {
																				v488 = 3u32;
																				break 'b134;
																			} else {
																				v488 = 4u32;
																				break 'b134;
																			}
																		}
																	}
																	'b143: {
																		if v478 {
																			v494 = 3u32;
																			break 'b143;
																		} else {
																			if v463 {
																				v494 = 4u32;
																				break 'b143;
																			} else {
																				v494 = 6u32;
																				break 'b143;
																			}
																		}
																	}
																	'b152: {
																		if v476 {
																			if ((v488 < v494)) {
																				(v498, v499) = (v488, 0u64);
																				'l153: loop {
																					'b156: {
																						core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v241.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(37632);
																						ib2345fd8e7cc0ca6(cx, fp.wrapping_add(44032), v475, a0, v241, v498, v63, v508, v509.wrapping_sub(v398));
																						core::ptr::copy((v509 as u64) as *const u8, (v401 as u64) as *mut u8, 88);
																						i7da12cfeac72bd62(cx, fp.wrapping_add(58880), v475, v401, 4294967295u32, v403);
																						i8bc7d036814ac328(cx, fp.wrapping_add(58880), v475, v403, v407);
																						core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
																						v516 = (fp as u64).wrapping_add(35584);
																						core::ptr::copy((v405 as u64) as *const u8, (v516 as u64) as *mut u8, 64);
																						core::ptr::copy((v405 as u64) as *const u8, (v413 as u64) as *mut u8, 64);
																						v519 = (((v413 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v542 = 0u64;
																							break 'b156;
																						} else {
																							v535 = (fp as u64).wrapping_add(44080);
																							v536 = (((v535 as u64)) as *const u64).read_unaligned();
																							v537 = (fp as u64).wrapping_add(44088);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v540 = 8u64.wrapping_mul(v536.wrapping_add(v538));
																							v542 = v540;
																							break 'b156;
																						}
																					}
																					v544 = v499.wrapping_add(v542.wrapping_add(128u64));
																					if v476 {
																						v546 = v498.wrapping_add(1u32);
																						if v476 {
																							if ((v546 < v494)) {
																								(v498, v499) = (v546, v544);
																								continue 'l153;
																							} else {
																								v522 = v544;
																								break 'b152;
																							}
																						} else {
																							v522 = v544;
																							break 'b152;
																						}
																					} else {
																						v522 = v544;
																						break 'b152;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b152;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b152;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v446);
																	v525 = and_r(v475, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v446);
																	v527 = bsl_r(v525, splat(v445 as u32), v447);
																	(v481, v482) = (v526, v527);
																	break 'b133;
																} else {
																	(v481, v482) = (v446, v447);
																	break 'b133;
																}
															}
															v483 = bic_r(v444, v243);
															v484 = any(&v483);
															if v484 {
																v554 = v445.wrapping_add(1u32);
																if v484 {
																	if ((v554 < 3u32)) {
																		(v444, v445, v446, v447) = (v483, v554, v481, v482);
																		continue 'l112;
																	} else {
																		v450 = v482;
																		break 'b113;
																	}
																} else {
																	v450 = v482;
																	break 'b113;
																}
															} else {
																v450 = v482;
																break 'b113;
															}
														}
													} else {
														v450 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v451 = bic_r(v240, v243);
												v452 = any(&v451);
												if v452 {
													core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v563 = (((v322 as u64)) as *const u32).read_unaligned();
													v564 = (((v324 as u64)) as *const u32).read_unaligned();
													v574 = (((v51.wrapping_add(((v563.wrapping_add(v241.wrapping_mul(v564).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v575 = (v574 != 0u32);
													v576 = clt_r(v450, splat(3u32 as u32));
													v577 = ceq_r(v450, splat(1u32 as u32));
													v583 = and_r(v576, ceq_r(and_r(and_r(v577, splat(if ((v373 != 2u32)) { u32::MAX } else { 0 })), splat(if v575 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v584 = and_r(v451, v583);
													v585 = any(&v584);
													if v585 {
														'b126: {
															v589 = ceq_r(v450, splat(0u32 as u32));
															v590 = bic_r(v584, v589);
															v591 = v577;
															v592 = bic_r(v590, v591);
															v594 = (words1(bsl_r(v592, splat(4u32 as u32), splat(3u32 as u32)))[first(&v590) & 7] as u32);
															v596 = (words1(bsl_r(v590, splat(v594 as u32), splat(1u32 as u32)))[first(&v584) & 7] as u32);
															v597 = (fp as u64).wrapping_add(35072);
															core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v599 = (((v322 as u64)) as *const u32).read_unaligned();
															v600 = (((v324 as u64)) as *const u32).read_unaligned();
															ic1404beefdabbc52(cx, fp.wrapping_add(51712), v584, v51, v599.wrapping_add(v241.wrapping_mul(v600).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v596).wrapping_mul(128u32)), v334);
															core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v584, v336, 4294967295u32, v338);
															i8bc7d036814ac328(cx, fp.wrapping_add(66560), v584, v338, v342);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(49664);
															core::ptr::copy((v340 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															v615 = (fp as u64).wrapping_add(37120);
															core::ptr::copy((v340 as u64) as *const u8, (v615 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v597 as u64) as *mut u8, 64);
															v618 = (fp as u64).wrapping_add(39168);
															v619 = bic_r(v584, v591);
															v620 = any(&v619);
															if v620 {
																v623 = v596.wrapping_add(1u32);
																core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																ic1404beefdabbc52(cx, fp.wrapping_add(51712), v619, v51, v625.wrapping_add(v241.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v623).wrapping_mul(128u32)), v334);
																core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v619, v336, 4294967295u32, v338);
																i8bc7d036814ac328(cx, fp.wrapping_add(66560), v619, v338, v342);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
																v640 = (fp as u64).wrapping_add(41216);
																core::ptr::copy((v340 as u64) as *const u8, (v640 as u64) as *mut u8, 64);
																v642 = bsl_w(v619, splat64(v640 as u64), splat64(v597 as u64));
																v645 = v642;
																break 'b126;
															} else {
																v645 = splat64(v597 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v645); core::ptr::copy(f[first(&v584) & 7] as *const u8, (v618 as u64) as *mut u8, 64); }
														v648 = (words1(cne_r(v450, splat(1u32 as u32)))[first(&v584) & 7] != 0);
														v649 = i690f108a04510f03(cx, fp.wrapping_add(44032), v584, v597, v618, v648);
														v650 = i690f108a04510f03(cx, fp.wrapping_add(44032), v584, v348, v348, false);
														if ((v649 < v650)) {
															core::ptr::copy((v597 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v618 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v656 = (words1(bsl_r(v619, splat(18u32 as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v657 = bsl_r(v584, splat(v656 as u32), splat(0u32 as u32));
															v659 = (words1(bsl_r(v590, splat(1u32 as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v660 = bsl_r(v584, splat(v659 as u32), splat(0u32 as u32));
															v661 = bsl_r(v584, splat(v596 as u32), splat(0u32 as u32));
															v664 = (words1(bsl_r(v619, splat(v596.wrapping_add(1u32) as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v665 = bsl_r(v584, splat(v664 as u32), splat(0u32 as u32));
															(v419, v420, v421, v422, v423) = (v451, v657, v660, v661, v665);
															break 'b59;
														} else {
															(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v424 = any(&v419);
								if v424 {
									(((a1.wrapping_add(((v247.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v419)] as u32));
									(((a1.wrapping_add(((v247.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v419)] as u32));
									v676 = v247.wrapping_add(8u32);
									v677 = (words1(v422)[first(&v419) & 7] as u32);
									v678 = i2ad4302e74654df3(cx, fp.wrapping_add(44032), v419, a1, v50, v676, v350, 0u32, v241, v677, 0u32, a2);
									v680 = ceq_r(v678, R([vdupq_n_u32(0); 1]));
									v681 = and_r(v419, v680);
									v682 = orr_r(v243, v681);
									v683 = bic_r(v419, v682);
									v684 = any(&v683);
									if v684 {
										'b100: {
											v687 = cne_r(v420, splat(0u32 as u32));
											v688 = v687;
											v689 = and_r(v683, v688);
											v690 = any(&v689);
											if v690 {
												v693 = v247.wrapping_add(72u32);
												v694 = (words1(v423)[first(&v689) & 7] as u32);
												v695 = i2ad4302e74654df3(cx, fp.wrapping_add(44032), v689, a1, v50, v693, v352, 0u32, v241, v694, 0u32, a2);
												v697 = bsl_r(v689, ceq_r(v695, R([vdupq_n_u32(0); 1])), v687);
												v700 = v697;
												break 'b100;
											} else {
												v700 = v687;
												break 'b100;
											}
										}
										v701 = v700;
										v702 = and_r(v683, v701);
										v703 = orr_r(v682, v702);
										(v256, v257, v258, v259) = (v703, v242, v371, v372);
										break 'b49;
									} else {
										(v256, v257, v258, v259) = (v682, v242, v371, v372);
										break 'b49;
									}
								} else {
									(v256, v257, v258, v259) = (v243, v242, v371, v372);
									break 'b49;
								}
							} else {
								(v256, v257, v258, v259) = (v243, v242, v244, v245);
								break 'b49;
							}
						}
					}
					v260 = bic_r(v240, v256);
					v261 = any(&v260);
					if v261 {
						v705 = v241.wrapping_add(1u32);
						if v261 {
							if ((v705 < v59)) {
								(v240, v241, v242, v243, v244, v245) = (v260, v705, v257, v256, v258, v259);
								continue 'l18;
							} else {
								v250 = v256;
								break 'b19;
							}
						} else {
							v250 = v256;
							break 'b19;
						}
					} else {
						v250 = v256;
						break 'b19;
					}
				}
			} else {
				v250 = v18;
				break 'b19;
			}
		}
		v251 = bic_r(v9, v250);
		v252 = any(&v251);
		if v252 {
			if v252 {
				if v73 {
					(v715, v716, v717) = (v251, 0u32, v250);
					'l62: loop {
						'b86: {
							v719 = v150.wrapping_add(v716.wrapping_mul(200u32));
							v720 = v719.wrapping_add(8u32);
							v721 = (fp as u64).wrapping_add(44032);
							if any(&v715) { core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104); }
							v723 = (fp as u64).wrapping_add(44080);
							v724 = (((base_on(&v715, (v723 as u64)) as u64)) as *const u32).read_unaligned();
							v725 = 2u32.wrapping_mul(v716);
							v728 = v724.wrapping_add(v725.wrapping_add(0u32).wrapping_mul(128u32));
							v729 = (fp as u64).wrapping_add(46592);
							v730 = (fp as u64).wrapping_add(55296);
							v731 = v729.wrapping_sub(v730);
							ic1404beefdabbc52(cx, fp.wrapping_add(51712), v715, v51, v728, v731);
							v733 = (fp as u64).wrapping_add(51712);
							if any(&v715) { core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88); }
							v735 = (fp as u64).wrapping_add(54528);
							i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v715, v733, 4294967295u32, v735);
							v737 = (fp as u64).wrapping_add(62464);
							v738 = (fp as u64).wrapping_add(79360);
							v739 = v737.wrapping_sub(v738);
							i8bc7d036814ac328(cx, fp.wrapping_add(66560), v715, v735, v739);
							v741 = (fp as u64).wrapping_add(64512);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64); }
							v743 = (fp as u64).wrapping_add(44544);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v745 = (fp as u64).wrapping_add(49664);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(13568);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = ib6ae236d43957a12(cx, fp.wrapping_add(44032), v715, a1, v50, v720, v747, 1u32, v716, 0u32, 0u32, a2);
							if ((!v749)) {
								v756 = orr_r(v717, v715);
								v760 = v756;
								break 'b86;
							} else {
								v758 = any(&v715);
								if v758 {
									v764 = v719.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104);
									v766 = (((v723 as u64)) as *const u32).read_unaligned();
									ic1404beefdabbc52(cx, fp.wrapping_add(51712), v715, v51, v766.wrapping_add(v725.wrapping_add(1u32).wrapping_mul(128u32)), v731);
									core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88);
									i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v715, v733, 4294967295u32, v735);
									i8bc7d036814ac328(cx, fp.wrapping_add(66560), v715, v735, v739);
									core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64);
									core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64);
									v777 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v737 as u64) as *const u8, (v777 as u64) as *mut u8, 64);
									v779 = ib6ae236d43957a12(cx, fp.wrapping_add(44032), v715, a1, v50, v764, v777, 1u32, v716, 1u32, 0u32, a2);
									if ((!v779)) {
										v783 = orr_r(v717, v715);
										v760 = v783;
										break 'b86;
									} else {
										if v758 {
											v786 = v719.wrapping_add(136u32);
											v788 = v59.wrapping_add(v65).wrapping_add(v716);
											core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104);
											v790 = (fp as u64).wrapping_add(44072);
											v791 = (((v790 as u64)) as *const u32).read_unaligned();
											v792 = (fp as u64).wrapping_add(44128);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											ic1404beefdabbc52(cx, fp.wrapping_add(51712), v715, v51, v791.wrapping_add(v788.wrapping_mul(v793).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)), v731);
											core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88);
											i7da12cfeac72bd62(cx, fp.wrapping_add(66560), v715, v733, 4294967295u32, v735);
											i8bc7d036814ac328(cx, fp.wrapping_add(66560), v715, v735, v739);
											core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64);
											core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64);
											v807 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v737 as u64) as *const u8, (v807 as u64) as *mut u8, 64);
											v809 = ib6ae236d43957a12(cx, fp.wrapping_add(44032), v715, a1, v50, v786, v807, 0u32, v788, 0u32, 0u32, a2);
											if ((!v809)) {
												v813 = orr_r(v717, v715);
												v760 = v813;
												break 'b86;
											} else {
												v760 = v717;
												break 'b86;
											}
										} else {
											v760 = v717;
											break 'b86;
										}
									}
								} else {
									v760 = v717;
									break 'b86;
								}
							}
						}
						v761 = bic_r(v715, v760);
						v762 = any(&v761);
						if v762 {
							v816 = v716.wrapping_add(1u32);
							if v762 {
								if ((v816 < v55)) {
									(v715, v716, v717) = (v761, v816, v760);
									continue 'l62;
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

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic55ce7b7c50afece(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R([{ let r = 0usize; vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R([{ let r = 0usize; vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))) }])));
				v35 = { let mut b = bits(&v27); let mut o = [0; 8]; if b != 0 { let _ix = words1(v11); let _ab: u64 = 0u64.wrapping_add((v9 as u64)); let xs = words1(v19); let ys = words1(orr_r(v32, R([{ let r = 0usize; vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))) }]))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5bb0c19ce7e1e72(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = i06eb4fff08c6e271(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i136a5158ff019922(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

