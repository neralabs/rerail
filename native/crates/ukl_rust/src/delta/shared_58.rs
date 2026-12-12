//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower_fn`, called.
pub(super) unsafe extern "C" fn i9877c652e0001817(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u64, a10: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v3: R<2>;
	let mut v381: R<4>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: u64;
	let mut v387: u64;
	let mut v388: R<4>;
	let mut v15: R<2>;
	let mut v20: u32;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v391: u64;
	let mut v48: R<4>;
	let mut v389: u64;
	let mut v49: R<4>;
	let mut v390: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v145: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v165: R<4>;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v185: R<4>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v374: R<2>;
	let mut v378: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v267: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v367: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v369: u32;
	'b3: {
		v3 = k;
		v381 = fla((fp as u64).wrapping_add(0), 4);
		v382 = (fp as u64).wrapping_add(0);
		v383 = a9.wrapping_sub(v382);
		v384 = add64(v381, splat64(v383 as u64));
		v385 = fla((fp as u64).wrapping_add(0), 4);
		v386 = (fp as u64).wrapping_add(0);
		v387 = a10.wrapping_sub(v386);
		v388 = add64(v385, splat64(v387 as u64));
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v39 = add64(a0, splat64(180u64 as u64));
		v40 = lda_u32(v39, v3);
		v41 = { let c0: R<2> = splat(2u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(25088), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v40[0], v40[1], a8[0], a8[1], c0[0], c0[1]) };
		v42 = lda_u32(v39, v3);
		v43 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(25088), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v42[0], v42[1], a8[0], a8[1], c0[0], c0[1]) };
		v44 = ie8f48e4d3a0ee8f4(cx, fp.wrapping_add(17408), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a7[0], a7[1], a8[0], a8[1]);
		v45 = i3c2556354f96313b(cx, fp.wrapping_add(17408), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a7[0], a7[1], a8[0], a8[1]);
		v46 = fla((fp as u64).wrapping_add(12544), 4);
		v391 = (fp as u64).wrapping_add(12544);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v48 = fla((fp as u64).wrapping_add(12032), 4);
		v389 = (fp as u64).wrapping_add(12032);
		v49 = fla((fp as u64).wrapping_add(12288), 4);
		v390 = (fp as u64).wrapping_add(12288);
		v50 = ibf15ef40d13a158e(cx, fp.wrapping_add(17408), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a7[0], a7[1], a8[0], a8[1], v45[0], v45[1], v389, v390);
		v51 = v50;
		v52 = and_r(v3, v51);
		v53 = bic_r(v3, v51);
		v54 = any(&v52);
		if v54 {
			v56 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v58 = i472de7c1742b33ae(cx, fp.wrapping_add(17408), v52[0], v52[1], a1[0], a1[1], a1[2], a1[3], v44[0], v44[1], v44[2], v44[3], v45[0], v45[1], v56[0], v56[1], v57[0], v57[1], v391);
			v61 = v58;
			break 'b3;
		} else {
			v61 = splat(v20 as u32);
			break 'b3;
		}
	}
	'b6: {
		v62 = bsl_r(v53, splat(4294967295u32 as u32), v61);
		v64 = ceq_r(v62, splat(4294967295u32 as u32));
		v65 = and_r(v3, v64);
		v66 = any(&v65);
		if v66 {
			v69 = ceq_r(v45, splat(0u32 as u32));
			v70 = bic_r(v65, v69);
			v73 = { let c0: R<2> = bsl_r(v70, sub_r(v45, splat(1u32 as u32)), splat(0u32 as u32)); i09ff125e40cbf617(cx, fp.wrapping_add(17408), v65[0], v65[1], a1[0], a1[1], a1[2], a1[3], v44[0], v44[1], v44[2], v44[3], c0[0], c0[1]) };
			v75 = ceq_r(v73, splat(4294967295u32 as u32));
			v76 = bic_r(v65, v75);
			v77 = bsl_r(v76, splat(11u32 as u32), splat(10u32 as u32));
			(v80, v81) = (v65, v77);
			break 'b6;
		} else {
			(v80, v81) = (v15, splat(v20 as u32));
			break 'b6;
		}
	}
	'b11: {
		v82 = bic_r(v3, v80);
		v83 = any(&v82);
		if v83 {
			'b12: {
				v85 = sub_r(v45, splat(1u32 as u32));
				v86 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v87 = i67be828f8f2f82a0(cx, fp.wrapping_add(17408), v82[0], v82[1], a1[0], a1[1], a1[2], a1[3], v86[0], v86[1]);
				v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v94 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), v88)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v82);
				v95 = and_r(v94, splat(255u32 as u32));
				v97 = cne_r(v62, splat(0u32 as u32));
				v98 = and_r(v82, v97);
				v99 = any(&v98);
				if v99 {
					v104 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v105 = add_r(splat(1u32 as u32), v62);
					v107 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), v104));
					v112 = lda_u32_o(add64(a1, cat_w(add_r(v107, mul_r(splat(4u32 as u32), v105)), R([vdupq_n_u32(0); 2]))), v98);
					v115 = bsl_r(v98, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v95);
					v118 = bsl_r(v98, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v112.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)), v85);
					v120 = bsl_r(v98, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v112.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(528u32 as u32));
					v122 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v112.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
					v125 = and_r(v87, clt_r(v122, splat(2u32 as u32)));
					v126 = bic_r(v98, v125);
					v129 = bsl_r(v98, bsl_r(v126, v122, sub_r(splat(1u32 as u32), v122)), v85);
					(v132, v133, v134, v135) = (v118, v115, v120, v129);
					break 'b12;
				} else {
					(v132, v133, v134, v135) = (v85, v95, splat(528u32 as u32), v85);
					break 'b12;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v82, splat(9u32 as u32));
			v145 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v145, v82, (lo::<2, 4>(v44)));
			v152 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v153 = add_r(v132, splat(1u32 as u32));
			sta_u32_o(v152, v82, v153);
			sta_u32_o(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v82, v133);
			v165 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v165, v82, (lo::<2, 4>(v41)));
			v172 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v172, v82, (lo::<2, 4>(v43)));
			v179 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v179, v82, splat(4294967295u32 as u32));
			v185 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v185, v82, splat(0u32 as u32));
			(v188, v189, v190, v191, v192, v193) = (v82, 0u32, splat(4294967295u32 as u32), v81, v80, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v194 = any(&v188);
					if v194 {
						v204 = cle_r(splat(v189 as u32), v132);
						v205 = and_r(v188, v204);
						v206 = any(&v205);
						if v206 {
							'b25: {
								v209 = add_r(a4, splat(8u32 as u32));
								v210 = 4u32.wrapping_mul(v189);
								v211 = add_r(v209, splat(v210 as u32));
								v215 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), v211)), R([vdupq_n_u32(0); 2])));
								sta_u32(v215, v205, splat(0u32 as u32));
								v218 = ceq_r(splat(v189 as u32), v132);
								v219 = bic_r(v205, v218);
								v222 = bsl_r(v219, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v134.0[r], vdupq_n_s32(-(((v210 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v223 = fla((fp as u64).wrapping_add(16384), 8);
								{ let o = ld64n((fp as u64).wrapping_add(16384) as u64); st64n((fp as u64).wrapping_add(16384) as u64, bsl_w(v205, splat64((0i64 as i64) as u64), o)); }
								v226 = cne_r(v222, splat(15u32 as u32));
								v227 = and_r(v205, v226);
								v228 = any(&v227);
								if v228 {
									'b28: {
										v231 = bic_r(v227, v218);
										v232 = any(&v231);
										if v232 {
											'b31: {
												v243 = ceq_r(v222, splat(14u32 as u32));
												v244 = bic_r(v231, v243);
												v245 = any(&v244);
												if v245 {
													v259 = and_r(v87, clt_r(v222, splat(2u32 as u32)));
													v260 = bic_r(v244, v259);
													v263 = bsl_r(v244, bsl_r(v260, v222, sub_r(splat(1u32 as u32), v222)), v85);
													v266 = v263;
													break 'b31;
												} else {
													v266 = v85;
													break 'b31;
												}
											}
											v267 = bsl_r(v231, v266, v135);
											v248 = v267;
											break 'b28;
										} else {
											v248 = v135;
											break 'b28;
										}
									}
									v249 = i9646c184d3b00891(cx, fp.wrapping_add(17408), v227[0], v227[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a7[0], a7[1], a8[0], a8[1], v248[0], v248[1], v223[0], v223[1], v223[2], v223[3]);
									v250 = bsl_r(v227, v249, splat(7u32 as u32));
									v252 = ceq_r(v250, splat(254u32 as u32));
									v253 = and_r(v227, v252);
									v254 = bsl_r(v253, splat(0u32 as u32), v250);
									{ let o = ld64n((fp as u64).wrapping_add(16384) as u64); st64n((fp as u64).wrapping_add(16384) as u64, bsl_w(v253, splat64((0i64 as i64) as u64), o)); }
									v235 = v254;
									break 'b25;
								} else {
									v235 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b34: {
								v237 = ceq_r(v235, splat(1u32 as u32));
								v238 = and_r(v205, v237);
								v239 = bic_r(v205, v237);
								v240 = any(&v238);
								if v240 {
									v269 = ld64n((fp as u64).wrapping_add(16384) as u64);
									v270 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(17408), v238[0], v238[1], a1[0], a1[1], a1[2], a1[3], a3[0], a3[1], v211[0], v211[1], v269[0], v269[1], v269[2], v269[3]);
									v272 = cne_r(v270, splat(4294967295u32 as u32));
									v273 = and_r(v238, v272);
									v274 = bic_r(v238, v272);
									v275 = bsl_r(v273, splat(2u32 as u32), v235);
									v281 = lda_u32(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v270, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v273);
									v282 = bsl_r(v273, v281, splat(0u32 as u32));
									v283 = any(&v274);
									if v283 {
										'b39: {
											v308 = and_r(v274, v218);
											v309 = bic_r(v274, v218);
											v310 = any(&v308);
											if v310 {
												v313 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v314 = bsl_r(v308, v313, v190);
												v315 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												{ let v = add_r(v315, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v308, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v320 = bsl_r(v308, orr_r(orr_r(v314, splat(64768u32 as u32)), splat(0u32 as u32)), v282);
												(v323, v324) = (v320, v314);
												break 'b39;
											} else {
												(v323, v324) = (v282, v190);
												break 'b39;
											}
										}
										v325 = bsl_r(v309, splat(11u32 as u32), v191);
										v326 = orr_r(v192, v309);
										(v286, v287, v288, v289, v290) = (v275, v325, v326, v323, v324);
										break 'b34;
									} else {
										(v286, v287, v288, v289, v290) = (v275, v191, v192, v282, v190);
										break 'b34;
									}
								} else {
									(v286, v287, v288, v289, v290) = (v235, v191, v192, splat(0u32 as u32), v190);
									break 'b34;
								}
							}
							'b40: {
								v292 = ceq_r(v286, splat(6u32 as u32));
								v293 = and_r(v239, v292);
								v294 = bic_r(v239, v292);
								v296 = cne_r(splat(v189 as u32), v132);
								v297 = and_r(v293, v296);
								v298 = bsl_r(v297, splat(11u32 as u32), v287);
								v299 = orr_r(v288, v297);
								v301 = ceq_r(v286, splat(0u32 as u32));
								v302 = and_r(v294, v301);
								v303 = bsl_r(v302, splat(8u32 as u32), v298);
								v304 = orr_r(v299, v302);
								v305 = bic_r(v205, v304);
								v306 = any(&v305);
								if v306 {
									v328 = ceq_r(v286, splat(2u32 as u32));
									v330 = orr_r(v328, ceq_r(v286, splat(4u32 as u32)));
									v332 = orr_r(v330, ceq_r(v286, splat(5u32 as u32)));
									v335 = orr_r(v332, ceq_r(v286, splat(7u32 as u32)));
									v336 = and_r(v305, v335);
									v339 = bsl_r(v336, orr_r(v193, splat(1u32.wrapping_shl(v189 as u32) as u32)), v193);
									sta_u32(v215, v305, v286);
									sta_u32(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v211, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v305, v289);
									v351 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v211, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v352 = ld64n((fp as u64).wrapping_add(16384) as u64);
									sta_u32(v351, v305, (lo::<2, 4>(v352)));
									v359 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v211, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v360 = ld64n((fp as u64).wrapping_add(16384) as u64);
									sta_u32(v359, v305, (lo::<2, 4>(shr64(v360, (32u64 as u32) % 64))));
									v367 = v339;
									break 'b40;
								} else {
									v367 = v193;
									break 'b40;
								}
							}
							if v306 {
								v369 = v189.wrapping_add(1u32);
								(v188, v189, v190, v191, v192, v193) = (v305, v369, v290, v303, v304, v367);
								continue 'l13;
							} else {
								(v196, v197, v198, v199) = (v304, v290, v367, v303);
								break 'b18;
							}
						} else {
							(v196, v197, v198, v199) = (v192, v190, v193, v191);
							break 'b18;
						}
					} else {
						(v196, v197, v198, v199) = (v192, v190, v193, v191);
						break 'b18;
					}
				}
				v200 = bic_r(v82, v196);
				v201 = any(&v200);
				if v201 {
					sta_u32(v179, v200, v197);
					sta_u32(v185, v200, v198);
					v374 = add_r(a4, splat(8u32 as u32));
					{ let v = add_r(v374, mul_r(splat(4u32 as u32), v153)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v387 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v387 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v378 = bsl_r(v200, splat(0u32 as u32), v199);
					v102 = v378;
					break 'b11;
				} else {
					v102 = v199;
					break 'b11;
				}
			}
		} else {
			v102 = v81;
			break 'b11;
		}
	}
	return v102;
}

/// `consolidate_ixplaces_items_inner`, called.
pub(super) unsafe extern "C" fn i98807fcd89249971(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i788bf94b698594eb(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wn_put`, called.
pub(super) unsafe extern "C" fn i98c612fa83cc6483(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u64, a6: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: R<4>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: u64;
	let mut v76: u64;
	let mut v57: R<4>;
	let mut v59: bool;
	let mut v63: u32;
	v0 = k;
	v71 = fla((fp as u64).wrapping_add(0), 4);
	v72 = (fp as u64).wrapping_add(0);
	v73 = a5.wrapping_sub(v72);
	v74 = add64(v71, splat64(v73 as u64));
	v13 = { let c0: R<2> = splat(a4 as u32); let c1: R<2> = splat(a6 as u32); ib3d639b0ebd9d6f7(cx, fp.wrapping_add(3072), v0[0], v0[1], c0[0], c0[1], a5, c1[0], c1[1]) };
	v14 = a2.wrapping_sub(1u32);
	v15 = and_r(v13, splat(v14 as u32));
	(v17, v18) = (v0, v15);
	'l1: loop {
		'b6: {
			v19 = any(&v17);
			if v19 {
				v33 = add_r(splat(a1 as u32), mul_r(v18, splat(a3 as u32)));
				v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, v33), 1);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = and_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v45 = bsl_r(v39, and_r(add_r(v18, splat(1u32 as u32)), splat(v14 as u32)), v18);
					(v17, v18) = (v39, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = add_r(splat(a1 as u32), mul_r(v18, splat(a3 as u32)));
		stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v22, 1, v0, splat(1u32 as u32));
		v26 = add_r(v22, splat(4u32 as u32));
		stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v26, 1, v0, splat(a4 as u32));
		if ((0u32 < a6)) {
			v48 = 0u32;
			'l9: loop {
				v49 = add_r(v22, splat(8u32 as u32));
				v50 = 8u32.wrapping_mul(v48);
				v51 = add_r(v49, splat(v50 as u32));
				v53 = add64(splat64(a0 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
				v55 = ((v48 as u64)).wrapping_mul(8u64);
				v76 = v55.wrapping_shl(5u64 as u32);
				v57 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v73 as u64)).wrapping_add((v76 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v73 as u64)).wrapping_add((v76 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
				{ let i = words2(v51); stj_u64(v0, v57, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v59 = any(&v0);
				if v59 {
					v63 = v48.wrapping_add(1u32);
					if v59 {
						if ((v63 < a6)) {
							v48 = v63;
							continue 'l9;
						} else {
							return v22;
						}
					} else {
						return v22;
					}
				} else {
					return v22;
				}
			}
		} else {
			return v22;
		}
	}
}

/// `pl_kf`, called.
pub(super) unsafe extern "C" fn i98d02dd87965e9a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(15360), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), [(v41.wrapping_add(0u64) as u64); 8], &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i98f0cf52640f46f6(cx: Cx) {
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
	i2a3d6a23e26be1b8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_next`, called.
pub(super) unsafe extern "C" fn i9905545a93661909(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i445cd71769ad5813(cx, fp.wrapping_add(1536), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a3[0], a3[1]);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32_o(add64(add64(a0, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `wv_claimant`, called.
pub(super) unsafe extern "C" fn i9941942c0427c230(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u32, a10: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = iea143186463241a3(cx, fp.wrapping_add(10752), v33[0], v33[1], a1, a4, a6, a8[0], a8[1], a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = if74594e327578f6f(cx, fp.wrapping_add(10752), v44[0], v44[1], a1, v54[0], v54[1], a9);
			v56 = i4919f1ef33957372(cx, fp.wrapping_add(10752), v44[0], v44[1], a1, a4, a6, a8[0], a8[1], a9, a10);
			v57 = ibebadab1f2c2b0d7(cx, fp.wrapping_add(10752), v44[0], v44[1], a0, a1, a2, a3, a4, a5, a6, a7, a8[0], a8[1], v55[0], v55[1], v56[0], v56[1], a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ldg_u32_o(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `seq_b`, called.
pub(super) unsafe extern "C" fn i99822dae8e6b8bc9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	v0 = k;
	v26 = (((a0 as u64)) as *const u64).read_unaligned();
	v28 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v32 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v36 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v38 = ceq_r(a2, splat(0u32 as u32));
	v39 = bic_r(v0, v38);
	v40 = bsl_r(v39, splat(4u32 as u32), splat(3u32 as u32));
	v48 = add_r(add_r(splat(v30 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v28 as u32), a1), splat(v32 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v51 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v0, v48), 1);
	v52 = add_r(v51, a2);
	v58 = add_r(splat(v34 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v36 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v59 = fla((fp as u64).wrapping_add(5120), 32);
	v60 = add64(splat64(a3 as u64), v59);
	stj_u32(v0, v40, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `wv_outputs`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i9988e4b1265d2ead(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u32, a11: u64, a12: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v131: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v132: R<2>;
	let mut v188: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v190: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v225: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v219: R<2>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v25 = 0u32;
		v36 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v37 = (fp as u64).wrapping_add(10240);
		v38 = (fp as u64).wrapping_add(71168);
		icdb71bb85820b513(cx, fp.wrapping_add(43520), v4[0], v4[1], a0, a1, a2, a3, a4, a6, a7, v37.wrapping_sub(v38));
		v41 = fla((fp as u64).wrapping_add(10240), 296);
		v42 = (l64(v41)[first(&v4) & 7] as u64);
		core::ptr::copy((v42 as u64) as *const u8, (v37 as u64) as *mut u8, 296);
		v46 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v47 = ceq_r(v46, splat(6u32 as u32));
		v50 = orr_r(v47, ceq_r(v46, splat(8u32 as u32)));
		v51 = and_r(v4, v50);
		v52 = any(&v51);
		if v52 {
			if ((a11 != 0u64)) {
				{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); ib2b9bf5fd804b3b0(cx, fp.wrapping_add(43520), v51[0], v51[1], a7, a8[0], a8[1], a11, a12, c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
				(v57, v58) = (v51, 1u32);
				break 'b5;
			} else {
				(v57, v58) = (v51, 1u32);
				break 'b5;
			}
		} else {
			(v57, v58) = (v18, v25);
			break 'b5;
		}
	}
	'b10: {
		v59 = bic_r(v4, v57);
		v60 = any(&v59);
		if v60 {
			'b11: {
				v65 = i4d3c8505c0814c6f(cx, fp.wrapping_add(43520), v59[0], v59[1], a1, a7, a8[0], a8[1], a9[0], a9[1]);
				v67 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
				v68 = and_r(v59, v67);
				v69 = any(&v68);
				if v69 {
					v74 = i776186286d9c045a(cx, fp.wrapping_add(43520), v68[0], v68[1], v37, a8[0], a8[1], a5, a9[0], a9[1], a10, a11, a12);
					v75 = bsl_r(v68, v74, splat(v58 as u32));
					v76 = orr_r(v57, v68);
					(v79, v80) = (v76, v75);
					break 'b11;
				} else {
					(v79, v80) = (v57, splat(v58 as u32));
					break 'b11;
				}
			}
			v81 = bic_r(v59, v79);
			v82 = any(&v81);
			if v82 {
				'b16: {
					v85 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v89 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v85 as u32), a8), splat(1u32 as u32))));
					v92 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v81, v89), 1);
					v93 = fla((fp as u64).wrapping_add(29440), 184);
					v94 = fla((fp as u64).wrapping_add(35328), 184);
					v95 = (fp as u64).wrapping_add(35328);
					v96 = (fp as u64).wrapping_add(61952);
					ie4f5a600354e3e9c(cx, fp.wrapping_add(43520), v81[0], v81[1], a0, a2, v92[0], v92[1], a3, v36, v95.wrapping_sub(v96));
					cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(35328), &v81, 184);
					v103 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v92), splat(0u32 as u32))));
					v106 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v81, v103), 1);
					v107 = v106;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v82 {
								'b30: {
									if ((a10 == 3u32)) {
										v166 = { let c0: R<4> = splat64(v37 as u64); i3aa95856d44fb1b4(cx, fp.wrapping_add(43520), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1]) };
										v167 = lo::<2, 4>(v166);
										v169 = lo::<2, 4>(shr64(v166, (32u64 as u32) % 64));
										v170 = ia53f88d99a2de7d3(cx, fp.wrapping_add(43520), v81[0], v81[1], v93[0], v93[1], v93[2], v93[3], v169[0], v169[1], v167[0], v167[1]);
										(v185, v186, v187) = (v81, v170, splat(if false { u32::MAX } else { 0 }));
										'l29: loop {
											'b42: {
												v188 = any(&v185);
												if v188 {
													v205 = cne_r(v186, splat(4294967295u32 as u32));
													v208 = and_r(v205, ceq_r(v187, R([vdupq_n_u32(0); 2])));
													v209 = and_r(v185, v208);
													v210 = any(&v209);
													if v210 {
														v213 = { let c0: R<4> = splat64(v37 as u64); ib0cc177b6a297df7(cx, fp.wrapping_add(43520), v209[0], v209[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1], v186[0], v186[1]) };
														v214 = bsl_r(v209, v213, v187);
														v215 = bic_r(v209, v79);
														v216 = any(&v215);
														if v216 {
															v219 = i9905545a93661909(cx, fp.wrapping_add(43520), v215[0], v215[1], v93[0], v93[1], v93[2], v93[3], v169[0], v169[1], v167[0], v167[1], v186[0], v186[1]);
															(v185, v186, v187) = (v215, v219, v214);
															continue 'l29;
														} else {
															v190 = v214;
															break 'b42;
														}
													} else {
														v190 = v187;
														break 'b42;
													}
												} else {
													v190 = v187;
													break 'b42;
												}
											}
											v191 = and_r(v190, splat(1));
											v192 = add_r(a9, splat(12u32 as u32));
											v195 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v192), 1);
											v201 = cne_r(v191, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
											v202 = bic_r(v81, v201);
											v203 = bsl_r(v202, splat(0u32 as u32), splat(1u32 as u32));
											v177 = v203;
											break 'b30;
										}
									} else {
										v172 = { let c0: R<4> = splat64(v37 as u64); i27ff87aa386ae6eb(cx, fp.wrapping_add(43520), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1]) };
										v173 = v172;
										v174 = bic_r(v81, v173);
										v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
										v177 = v175;
										break 'b30;
									}
								}
								'b43: {
									v178 = ceq_r(v177, splat(1u32 as u32));
									v181 = and_r(v178, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
									v182 = and_r(v81, v181);
									v183 = any(&v182);
									if v183 {
										{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); ib2b9bf5fd804b3b0(cx, fp.wrapping_add(43520), v182[0], v182[1], a7, a8[0], a8[1], a11, a12, c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
										break 'b43;
									} else {
										break 'b43;
									}
								}
								v225 = bsl_r(v81, v177, v80);
								v72 = v225;
								break 'b10;
							} else {
								v72 = v80;
								break 'b10;
							}
						}
					}
				}
				v111 = add_r(a9, splat(24u32 as u32));
				v114 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v111), 1);
				v115 = { let c0: R<4> = splat64(v37 as u64); i3aa95856d44fb1b4(cx, fp.wrapping_add(43520), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1]) };
				v116 = lo::<2, 4>(v115);
				v118 = lo::<2, 4>(shr64(v115, (32u64 as u32) % 64));
				v119 = ia53f88d99a2de7d3(cx, fp.wrapping_add(43520), v81[0], v81[1], v93[0], v93[1], v93[2], v93[3], v118[0], v118[1], v116[0], v116[1]);
				(v126, v127, v128) = (v81, v119, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v129 = any(&v126);
						if v129 {
							v135 = cne_r(v127, splat(4294967295u32 as u32));
							v136 = and_r(v126, v135);
							v137 = any(&v136);
							if v137 {
								'b39: {
									v140 = { let c0: R<4> = splat64(v37 as u64); ib0cc177b6a297df7(cx, fp.wrapping_add(43520), v136[0], v136[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1], v127[0], v127[1]) };
									v141 = v140;
									v142 = and_r(v136, v141);
									v143 = any(&v142);
									if v143 {
										'b44: {
											if ((a11 != 0u64)) {
												{ let c0: R<2> = add_r(splat(a12 as u32), v128); let c1: R<2> = splat((1i64 as i32) as u32); i5f6287f5ee350f73(cx, fp.wrapping_add(43520), v142[0], v142[1], a7, a8[0], a8[1], a11, c0[0], c0[1], c1[0], c1[1], v114[0], v114[1], v127[0], v127[1]) };
												break 'b44;
											} else {
												break 'b44;
											}
										}
										v158 = bsl_r(v142, add_r(v128, splat(1u32 as u32)), v128);
										v149 = v158;
										break 'b39;
									} else {
										v149 = v128;
										break 'b39;
									}
								}
								v150 = bic_r(v136, v79);
								v151 = any(&v150);
								if v151 {
									v160 = i9905545a93661909(cx, fp.wrapping_add(43520), v150[0], v150[1], v93[0], v93[1], v93[2], v93[3], v118[0], v118[1], v116[0], v116[1], v127[0], v127[1]);
									(v126, v127, v128) = (v150, v160, v149);
									continue 'l19;
								} else {
									v131 = v149;
									break 'b28;
								}
							} else {
								v131 = v128;
								break 'b28;
							}
						} else {
							v131 = v128;
							break 'b28;
						}
					}
					v132 = bsl_r(v81, v131, v80);
					v72 = v132;
					break 'b10;
				}
			} else {
				v72 = v80;
				break 'b10;
			}
		} else {
			v72 = splat(v58 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `consolidate_encruns_items_inner`, called.
pub(super) unsafe extern "C" fn i998a60587150cd4c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i22edb33e65ecd88c(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `chains_place`'s chunk of every lane.
pub(super) unsafe fn i998ea9b14941162e(cx: Cx) {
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
	i8391f1db6573e36c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `change_rows_change`'s chunk of every lane.
pub(super) unsafe fn i99ba0580076270c0(cx: Cx) {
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
	i654daae4feb97792(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `ch_next_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i99bc863c6ee7d5d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = (fp as u64).wrapping_add(21248);
			v21 = (fp as u64).wrapping_add(66560);
			i648eb89deb4a7e5d(cx, fp.wrapping_add(34816), v1[0], v1[1], a0, v15, 0u32, a1, 1u32, a2, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(21248), 384);
			v25 = (l64(v24)[first(&v1) & 7] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 384), [(v20 as u64); 8], &v1, 384);
			v28 = i287fc33d2de4e71c(cx, fp.wrapping_add(34816), v1[0], v1[1], v19[0], v19[1], v19[2], v19[3]);
			(v32, v33, v34, v35, v36) = (v1, v28, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v37 = any(&v32);
				if v37 {
					v40 = cne_r(v33, splat(4294967295u32 as u32));
					v41 = and_r(v32, v40);
					v42 = any(&v41);
					if v42 {
						'b11: {
							v45 = { let c0: R<2> = splat(v15 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(34816), v41[0], v41[1], a0, c0[0], c0[1], v33[0], v33[1], c1[0], c1[1]) };
							v46 = { let c0: R<2> = splat(v15 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(34816), v41[0], v41[1], a0, c0[0], c0[1], v33[0], v33[1], c1[0], c1[1]) };
							v47 = (!a3);
							if v47 {
								v50 = lt64s(splat64(a4 as u64), v45);
								v51 = eq64(splat64(a4 as u64), v45);
								v56 = bsl_r(v41, ceq_r(orr_r(v50, and_r(v51, lt64s(splat64(a5 as u64), v46))), R([vdupq_n_u32(0); 2])), splat(if v47 { u32::MAX } else { 0 }));
								v59 = v56;
								break 'b11;
							} else {
								v59 = splat(if v47 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v41, v60);
							v62 = bic_r(v41, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v34, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v45, v35);
										v76 = eq64(v45, v35);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v46, v36))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v33, v34);
								v87 = bsl_w(v85, v45, v35);
								v88 = bsl_w(v85, v46, v36);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v34, v35, v36);
								break 'b16;
							}
						}
						if v42 {
							v90 = i287fc33d2de4e71c(cx, fp.wrapping_add(34816), v41[0], v41[1], v19[0], v19[1], v19[2], v19[3]);
							(v32, v33, v34, v35, v36) = (v41, v90, v71, v72, v73);
							continue 'l4;
						} else {
							v30 = v71;
							break 'b3;
						}
					} else {
						v30 = v34;
						break 'b3;
					}
				} else {
					v30 = v34;
					break 'b3;
				}
			}
		}
	}
	return v30;
}

/// `house_adds`, called.
pub(super) unsafe extern "C" fn i99c83f5ed37ac849(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v97: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v103: bool;
	let mut v61: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v92: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v117: u64;
	let mut v123: i32;
	let mut v124: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v84: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v177: R<2>;
	let mut v145: i64;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<4>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v171: u32;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v211: bool;
	let mut v163: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: R<4>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v249: R<4>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v268: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v23, v24, v25, v26) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v35 = clt_r(splat(v24 as u32), a5);
				v36 = and_r(v23, v35);
				v37 = any(&v36);
				if v37 {
					'b12: {
						if v37 {
							(v42, v43, v44) = (v36, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v45 = v43;
									v46 = and_r(v42, v45);
									v47 = any(&v46);
									if v47 {
										v61 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v62 = 8u32.wrapping_mul(v44);
										v66 = (((a1.wrapping_add(((v61.wrapping_add(v62) as u64))) as u64)) as *const u64).read_unaligned();
										v67 = (v66 as i64);
										v70 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v62 as u32));
										v73 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v70), 1);
										v76 = bsl_r(v46, eq64(splat64(v67 as u64), v73), v43);
										v79 = v76;
										break 'b21;
									} else {
										v79 = v43;
										break 'b21;
									}
								}
								v80 = bsl_r(v42, v79, v43);
								v81 = bic_r(v42, v25);
								v82 = any(&v81);
								if v82 {
									v84 = v44.wrapping_add(1u32);
									if v82 {
										if ((v84 < 4u32)) {
											(v42, v43, v44) = (v81, v80, v84);
											continue 'l11;
										} else {
											v49 = v80;
											break 'b12;
										}
									} else {
										v49 = v80;
										break 'b12;
									}
								} else {
									v49 = v80;
									break 'b12;
								}
							}
						} else {
							v49 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v50 = bic_r(v36, v25);
					v51 = v49;
					v52 = and_r(v50, v51);
					v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v26);
					v54 = orr_r(v25, v52);
					v55 = bic_r(v36, v54);
					v56 = any(&v55);
					if v56 {
						v92 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26) = (v55, v92, v54, v53);
						continue 'l1;
					} else {
						(v29, v30) = (v54, v53);
						break 'b6;
					}
				} else {
					(v29, v30) = (v25, v26);
					break 'b6;
				}
			} else {
				(v29, v30) = (v25, v26);
				break 'b6;
			}
		}
		'b14: {
			v31 = bic_r(v4, v29);
			v32 = any(&v31);
			if v32 {
				(v99, v100, v101, v102) = (v31, 0u32, v29, v30);
				'l13: loop {
					'b24: {
						v103 = any(&v99);
						if v103 {
							v111 = clt_r(splat(v100 as u32), a3);
							v112 = and_r(v99, v111);
							v113 = any(&v112);
							if v113 {
								'b34: {
									v117 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v123 = (((a2.wrapping_add(((v117.wrapping_add(4u64.wrapping_mul(((v100 as u64)))) as u64))) as u64)) as *const i32).read_unaligned();
									v124 = (v123 > (0i64 as i32));
									if v113 {
										(v127, v128, v129) = (v112, splat(if v124 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v130 = v128;
												v131 = and_r(v127, v130);
												v132 = any(&v131);
												if v132 {
													v145 = i1f8f171825f4db07(cx, fp.wrapping_add(32768), v131[0], v131[1], a2, v100, v129);
													v147 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v148 = 8u32.wrapping_mul(v129);
													v149 = add_r(v147, splat(v148 as u32));
													v152 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v131, v149), 1);
													v155 = bsl_r(v131, eq64(splat64(v145 as u64), v152), v128);
													v158 = v155;
													break 'b45;
												} else {
													v158 = v128;
													break 'b45;
												}
											}
											v159 = bsl_r(v127, v158, v128);
											v160 = bic_r(v127, v101);
											v161 = any(&v160);
											if v161 {
												v163 = v129.wrapping_add(1u32);
												if v161 {
													if ((v163 < 4u32)) {
														(v127, v128, v129) = (v160, v159, v163);
														continue 'l33;
													} else {
														v134 = v159;
														break 'b34;
													}
												} else {
													v134 = v159;
													break 'b34;
												}
											} else {
												v134 = v159;
												break 'b34;
											}
										}
									} else {
										v134 = splat(if v124 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v135 = bic_r(v112, v101);
								v136 = v134;
								v137 = and_r(v135, v136);
								v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v102);
								v139 = orr_r(v101, v137);
								v140 = bic_r(v112, v139);
								v141 = any(&v140);
								if v141 {
									v171 = v100.wrapping_add(1u32);
									(v99, v100, v101, v102) = (v140, v171, v139, v138);
									continue 'l13;
								} else {
									(v105, v106) = (v139, v138);
									break 'b24;
								}
							} else {
								(v105, v106) = (v101, v102);
								break 'b24;
							}
						} else {
							(v105, v106) = (v101, v102);
							break 'b24;
						}
					}
					v107 = bic_r(v31, v105);
					v108 = any(&v107);
					if v108 {
						if ((a4 == 4294967295u32)) {
							v177 = bsl_r(v107, splat(if true { u32::MAX } else { 0 }), v106);
							v97 = v177;
							break 'b14;
						} else {
							if v108 {
								v180 = fla((fp as u64).wrapping_add(6912), 384);
								v182 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v183 = add_r(v182, splat(0u32 as u32));
								v186 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v107, v183), 1);
								v187 = v186;
								v188 = (fp as u64).wrapping_add(39168);
								v189 = (fp as u64).wrapping_add(94720);
								iba8aa90b6360e46e(cx, fp.wrapping_add(76288), v107[0], v107[1], a0, a4, v188.wrapping_sub(v189));
								v192 = fla((fp as u64).wrapping_add(39472), 384);
								stj_u32(v107, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(39472)).wrapping_add(j as u64 * 384)) as *mut u8);
								v194 = fla((fp as u64).wrapping_add(39448), 384);
								stj_u64(v107, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(39448)).wrapping_add(j as u64 * 384)) as *mut u8);
								v196 = fla((fp as u64).wrapping_add(39432), 384);
								stj_u64(v107, v187, |j| (((fp as u64).wrapping_add(39432)).wrapping_add(j as u64 * 384)) as *mut u8);
								v198 = fla((fp as u64).wrapping_add(39168), 384);
								v199 = fla((fp as u64).wrapping_add(64000), 4);
								v201 = fla((fp as u64).wrapping_add(19200), 4);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(39168), &v107, 384);
								v204 = i287fc33d2de4e71c(cx, fp.wrapping_add(32768), v107[0], v107[1], v180[0], v180[1], v180[2], v180[3]);
								(v207, v208, v209, v210) = (v107, v204, v105, v106);
								'l46: loop {
									'b55: {
										v211 = any(&v207);
										if v211 {
											v219 = cne_r(v208, splat(4294967295u32 as u32));
											v220 = and_r(v207, v219);
											v221 = any(&v220);
											if v221 {
												'b61: {
													if v221 {
														(v226, v227, v228) = (v220, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v229 = v227;
																v230 = and_r(v226, v229);
																v231 = any(&v230);
																if v231 {
																	v244 = i267563597462cdb0(cx, fp.wrapping_add(32768), v230[0], v230[1], a0, a4, v208[0], v208[1], v228);
																	v245 = 8u32.wrapping_mul(v228);
																	v246 = add_r(v182, splat(v245 as u32));
																	v249 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v230, v246), 1);
																	v252 = bsl_r(v230, eq64(v244, v249), v227);
																	v255 = v252;
																	break 'b66;
																} else {
																	v255 = v227;
																	break 'b66;
																}
															}
															v256 = bsl_r(v226, v255, v227);
															v257 = bic_r(v226, v209);
															v258 = any(&v257);
															if v258 {
																v260 = v228.wrapping_add(1u32);
																if v258 {
																	if ((v260 < 4u32)) {
																		(v226, v227, v228) = (v257, v256, v260);
																		continue 'l60;
																	} else {
																		v233 = v256;
																		break 'b61;
																	}
																} else {
																	v233 = v256;
																	break 'b61;
																}
															} else {
																v233 = v256;
																break 'b61;
															}
														}
													} else {
														v233 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v234 = bic_r(v220, v209);
												v235 = v233;
												v236 = and_r(v234, v235);
												v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v210);
												v238 = orr_r(v209, v236);
												v239 = bic_r(v220, v238);
												v240 = any(&v239);
												if v240 {
													v268 = i287fc33d2de4e71c(cx, fp.wrapping_add(32768), v239[0], v239[1], v180[0], v180[1], v180[2], v180[3]);
													(v207, v208, v209, v210) = (v239, v268, v238, v237);
													continue 'l46;
												} else {
													(v213, v214) = (v238, v237);
													break 'b55;
												}
											} else {
												(v213, v214) = (v209, v210);
												break 'b55;
											}
										} else {
											(v213, v214) = (v209, v210);
											break 'b55;
										}
									}
									v215 = bic_r(v107, v213);
									v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v214);
									v97 = v216;
									break 'b14;
								}
							} else {
								v97 = v106;
								break 'b14;
							}
						}
					} else {
						v97 = v106;
						break 'b14;
					}
				}
			} else {
				v97 = v30;
				break 'b14;
			}
		}
		return v97;
	}
}

/// `wn_gremove`, called.
pub(super) unsafe extern "C" fn i99dc9c4bcb887626(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	v3 = k;
	v11 = add_r(a1, splat(8u32 as u32));
	v12 = a0.wrapping_add(384u64);
	v13 = (((v12 as u64)) as *const u32).read_unaligned();
	v14 = 8u32.wrapping_mul(v13);
	v16 = add_r(add_r(v11, splat(v14 as u32)), splat(16u32 as u32));
	v19 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
	v20 = v12.wrapping_add(48u64);
	{ let mut b = bits(&v3); if b != 0 { let a = [(v20 as u64); 8]; let xs = words2(sub_r(splat(0u32 as u32), mul_r(splat(8u32 as u32), v19)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	{ let mut b = bits(&v3); if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words2(splat(2u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
	{ let b = bits(&v3); if b != 0 { let x = (4294967295u32 as u32); let _ = AtomicU32::from_ptr((v12.wrapping_add(12u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
	return ;
}

/// `order_open_inner`, called.
pub(super) unsafe extern "C" fn i99f178c0db03e082(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v5: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v156: u64;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v192: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(51712);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(34816), v5[0], v5[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v5) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = i21caf6f2fed31640(cx, fp.wrapping_add(34816), v5[0], v5[1], a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i7ae4700ab417ae6a(cx, fp.wrapping_add(34816), v5[0], v5[1], v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v52) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(49152);
				v109 = v107.wrapping_sub(v108);
				i740cbdde8501fa90(cx, fp.wrapping_add(34816), v104[0], v104[1], v54, v69, v72, v109);
				v112 = (((v69.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v113 = ifb64803d849ff25c(cx, fp.wrapping_add(34816), v104[0], v104[1], v54, v112);
				v114 = fla((fp as u64).wrapping_add(20100), 144);
				v115 = ld_u32(((fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
				v116 = fla((fp as u64).wrapping_add(20076), 144);
				v117 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				v119 = add_r(v115, mul_r(splat(4u32 as u32), v117));
				v120 = i93ef9db115f65b45(cx, fp.wrapping_add(34816), v104[0], v104[1], v113);
				v123 = { let c0: R<4> = cat_w(add_r(v119, splat(v120 as u32)), R([vdupq_n_u32(0); 2])); idd8b07a493d32587(cx, fp.wrapping_add(34816), v104[0], v104[1], v80, 1u32, c0[0], c0[1], c0[2], c0[3]) };
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
				v126 = and_r(v104, v125);
				v127 = orr_r(v103, v126);
				v128 = bic_r(v104, v127);
				v129 = any(&v128);
				if v129 {
					'b15: {
						i3b27ae28f7faf131(cx, fp.wrapping_add(34816), v128[0], v128[1], v113);
						i740cbdde8501fa90(cx, fp.wrapping_add(34816), v128[0], v128[1], v54, v69, v72, v109);
						v134 = fla((fp as u64).wrapping_add(20084), 144);
						v135 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v137 = add64(splat64(v113 as u64), cat_w(v135, R([vdupq_n_u32(0); 2])));
						v138 = fla((fp as u64).wrapping_add(20072), 144);
						v139 = ld_u32(((fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v135, 1, v128, v139);
						v141 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v142 = add_r(v141, splat(4u32 as u32));
						v144 = add64(splat64(v113 as u64), cat_w(v142, R([vdupq_n_u32(0); 2])));
						v145 = fla((fp as u64).wrapping_add(20064), 144);
						v146 = ld_u32(((fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v142, 1, v128, v146);
						if v129 {
							v150 = 0u32;
							'l14: loop {
								v151 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
								v154 = add64(add64(splat64(v113 as u64), cat_w(v151, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v156 = (2u32.wrapping_mul(v150) as u64);
								v157 = add64(v154, splat64(v156 as u64));
								v158 = fla((fp as u64).wrapping_add(19968), 144);
								v159 = add64(v158, splat64(80u64 as u64));
								v161 = ((v150 as u64)).wrapping_mul(4u64);
								v163 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v161 as u64))) as *const u8, iota(0), 144);
								{ let i = words2(v151); stj_u16(v128, and_r(v163, splat(0xffff)), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add(8u64).wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v129 {
									v192 = v150.wrapping_add(1u32);
									if v129 {
										if ((v192 < 4u32)) {
											v150 = v192;
											continue 'l14;
										} else {
											break 'b15;
										}
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							}
						} else {
							break 'b15;
						}
					}
					v167 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v168 = add_r(v167, splat(24u32 as u32));
					v170 = add64(splat64(v113 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
					v171 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v168, 1, v128, v171);
					v173 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v174 = add_r(v173, splat(28u32 as u32));
					v176 = add64(splat64(v113 as u64), cat_w(v174, R([vdupq_n_u32(0); 2])));
					v177 = fla((fp as u64).wrapping_add(20080), 144);
					v178 = ld_u32(((fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v174, 1, v128, v178);
					v180 = fla((fp as u64).wrapping_add(20096), 144);
					v181 = ld_u32(((fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v181, 1, v128, splat(64u32 as u32));
					v185 = add_r(v181, splat(4u32 as u32));
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v185, 1, v128, splat(0u32 as u32));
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

/// `po_close`, called.
pub(super) unsafe extern "C" fn i9a36289333ddd64f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v4: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<4>;
	let mut v10: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v157: u32;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v155: R<2>;
	v4 = k;
	v162 = fla((fp as u64).wrapping_add(0), 4);
	v163 = (fp as u64).wrapping_add(0);
	v164 = a2.wrapping_sub(v163);
	v165 = add64(v162, splat64(v164 as u64));
	v166 = fla((fp as u64).wrapping_add(0), 4);
	v167 = (fp as u64).wrapping_add(0);
	v168 = a3.wrapping_sub(v167);
	v169 = add64(v166, splat64(v168 as u64));
	v170 = fla((fp as u64).wrapping_add(0), 4);
	v171 = (fp as u64).wrapping_add(0);
	v172 = a4.wrapping_sub(v171);
	v173 = add64(v170, splat64(v172 as u64));
	v10 = R([vdupq_n_u32(0); 2]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(12288), 4);
									v73 = { let c0: R<2> = splat(v29 as u32); i5750f2fda983e0a6(cx, fp.wrapping_add(16384), v67[0], v67[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], v72[2], v72[3]) };
									v74 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										v90 = { let c0: R<2> = splat(v29 as u32); ie28a158fb11eab10(cx, fp.wrapping_add(16384), v77[0], v77[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v89[0], v89[1], v89[2], v89[3]) };
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 2])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									v103 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v104 = fla((fp as u64).wrapping_add(12544), 48);
									{ let c0: R<2> = splat(v29 as u32); ic5883e199a9607a6(cx, fp.wrapping_add(31232), v100[0], v100[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v103[0], v103[1], v103[2], v103[3], v104[0], v104[1], v104[2], v104[3]) };
									v107 = ld_u64(((fp as u64).wrapping_add(12544).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v109 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v110 = bsl_w(v100, v107, v31);
									v111 = bsl_r(v100, v109, v32);
									v113 = ceq_r(v111, splat(0u32 as u32));
									v114 = and_r(v100, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v33);
									v116 = orr_r(v30, v114);
									v117 = bic_r(v100, v98);
									v118 = bic_r(v117, v116);
									v119 = any(&v118);
									if v119 {
										'b24: {
											v122 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v123 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v124 = ib75bd64a34c586c6(cx, fp.wrapping_add(16384), v118[0], v118[1], v104[0], v104[1], v104[2], v104[3], v122[0], v122[1], v122[2], v122[3], v123[0], v123[1], v123[2], v123[3]);
											{ let v: R<4> = v124; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v126 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v127 = ge64(splat64(4294967295u64 as u64), v126);
											v130 = and_r(v127, ge64(splat64(4294967295u64 as u64), v110));
											v131 = and_r(v118, v130);
											v133 = shr64(mul64(v126, v110), (16u64 as u32) % 64);
											v134 = bic_r(v118, v98);
											v135 = bic_r(v134, v131);
											v136 = any(&v135);
											if v136 {
												v140 = ge64(v126, v110);
												v141 = bic_r(v135, v140);
												v142 = bsl_w(v141, v110, v126);
												v143 = bsl_w(v141, v126, v110);
												v145 = { let c0: R<4> = shr64(v142, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(17920), v135[0], v135[1], c0[0], c0[1], c0[2], c0[3], v143[0], v143[1], v143[2], v143[3]) };
												v146 = bsl_w(v135, v145, v133);
												v149 = v146;
												break 'b24;
											} else {
												v149 = v133;
												break 'b24;
											}
										}
										{ let v: R<4> = v149; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v151 = 1u64.wrapping_shl(v60 as u32);
										v152 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										{ let v: R<4> = orr_r(v152, splat64(v151 as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v155 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v155);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v157 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v157, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

