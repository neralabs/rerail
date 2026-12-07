//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower_fn`, called.
pub(super) unsafe extern "C" fn iae1eb8749465484f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u64, a11: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v3: R<2>;
	let mut v382: R<4>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: u64;
	let mut v388: u64;
	let mut v389: R<4>;
	let mut v16: R<2>;
	let mut v21: u32;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v392: u64;
	let mut v49: R<4>;
	let mut v390: u64;
	let mut v50: R<4>;
	let mut v391: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v146: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v166: R<4>;
	let mut v173: R<4>;
	let mut v180: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v393: u64;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v375: R<2>;
	let mut v379: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v268: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v368: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v370: u32;
	'b3: {
		v3 = k;
		v382 = fla((fp as u64).wrapping_add(0), 4);
		v383 = (fp as u64).wrapping_add(0);
		v384 = a10.wrapping_sub(v383);
		v385 = add64(v382, splat64(v384 as u64));
		v386 = fla((fp as u64).wrapping_add(0), 4);
		v387 = (fp as u64).wrapping_add(0);
		v388 = a11.wrapping_sub(v387);
		v389 = add64(v386, splat64(v388 as u64));
		v16 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v40 = add64(a0, splat64(180u64 as u64));
		v41 = lda_u32(v40, v3);
		v42 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(24064), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v41[0], v41[1], a9[0], a9[1], c0[0], c0[1]) };
		v43 = lda_u32(v40, v3);
		v44 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(24064), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v43[0], v43[1], a9[0], a9[1], c0[0], c0[1]) };
		v45 = i678639019a4d11b5(cx, fp.wrapping_add(16384), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a8[0], a8[1], a9[0], a9[1]);
		v46 = i4bb68cdb645656b5(cx, fp.wrapping_add(16384), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a8[0], a8[1], a9[0], a9[1]);
		v47 = fla((fp as u64).wrapping_add(11264), 4);
		v392 = (fp as u64).wrapping_add(11264);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v49 = fla((fp as u64).wrapping_add(10752), 4);
		v390 = (fp as u64).wrapping_add(10752);
		v50 = fla((fp as u64).wrapping_add(11008), 4);
		v391 = (fp as u64).wrapping_add(11008);
		v51 = idba06655ca812fab(cx, fp.wrapping_add(16384), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a8[0], a8[1], a9[0], a9[1], v46[0], v46[1], v390, v391);
		v52 = v51;
		v53 = and_r(v3, v52);
		v54 = bic_r(v3, v52);
		v55 = any(&v53);
		if v55 {
			v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v58 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v59 = i0f377fce481fa2cc(cx, fp.wrapping_add(16384), v53[0], v53[1], a1[0], a1[1], a1[2], a1[3], v45[0], v45[1], v45[2], v45[3], v46[0], v46[1], v57[0], v57[1], v58[0], v58[1], v392);
			v62 = v59;
			break 'b3;
		} else {
			v62 = splat(v21 as u32);
			break 'b3;
		}
	}
	'b6: {
		v63 = bsl_r(v54, splat(4294967295u32 as u32), v62);
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v3, v65);
		v67 = any(&v66);
		if v67 {
			v70 = ceq_r(v46, splat(0u32 as u32));
			v71 = bic_r(v66, v70);
			v74 = { let c0: R<2> = bsl_r(v71, sub_r(v46, splat(1u32 as u32)), splat(0u32 as u32)); if628269b5d873025(cx, fp.wrapping_add(16384), v66[0], v66[1], a1[0], a1[1], a1[2], a1[3], v45[0], v45[1], v45[2], v45[3], c0[0], c0[1]) };
			v76 = ceq_r(v74, splat(4294967295u32 as u32));
			v77 = bic_r(v66, v76);
			v78 = bsl_r(v77, splat(11u32 as u32), splat(10u32 as u32));
			(v81, v82) = (v66, v78);
			break 'b6;
		} else {
			(v81, v82) = (v16, splat(v21 as u32));
			break 'b6;
		}
	}
	'b11: {
		v83 = bic_r(v3, v81);
		v84 = any(&v83);
		if v84 {
			'b12: {
				v86 = sub_r(v46, splat(1u32 as u32));
				v87 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v88 = if5cd3c2433ed993b(cx, fp.wrapping_add(16384), v83[0], v83[1], a1[0], a1[1], a1[2], a1[3], v87[0], v87[1]);
				v89 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v95 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v89)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
				v96 = and_r(v95, splat(255u32 as u32));
				v98 = cne_r(v63, splat(0u32 as u32));
				v99 = and_r(v83, v98);
				v100 = any(&v99);
				if v100 {
					v105 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v106 = add_r(splat(1u32 as u32), v63);
					v108 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v105));
					v113 = lda_u32_o(add64(a1, cat_w(add_r(v108, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v99);
					v116 = bsl_r(v99, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v96);
					v119 = bsl_r(v99, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)), v86);
					v121 = bsl_r(v99, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(528u32 as u32));
					v123 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
					v126 = and_r(v88, clt_r(v123, splat(2u32 as u32)));
					v127 = bic_r(v99, v126);
					v130 = bsl_r(v99, bsl_r(v127, v123, sub_r(splat(1u32 as u32), v123)), v86);
					(v133, v134, v135, v136) = (v119, v116, v121, v130);
					break 'b12;
				} else {
					(v133, v134, v135, v136) = (v86, v96, splat(528u32 as u32), v86);
					break 'b12;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v83, splat(9u32 as u32));
			v146 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v146, v83, (lo::<2, 4>(v45)));
			v153 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v154 = add_r(v133, splat(1u32 as u32));
			sta_u32_o(v153, v83, v154);
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83, v134);
			v166 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v166, v83, (lo::<2, 4>(v42)));
			v173 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v173, v83, (lo::<2, 4>(v44)));
			v180 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v180, v83, splat(4294967295u32 as u32));
			v186 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v186, v83, splat(0u32 as u32));
			(v189, v190, v191, v192, v193, v194) = (v83, 0u32, splat(4294967295u32 as u32), v82, v81, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v195 = any(&v189);
					if v195 {
						v205 = cle_r(splat(v190 as u32), v133);
						v206 = and_r(v189, v205);
						v207 = any(&v206);
						if v207 {
							'b25: {
								v210 = add_r(a3, splat(8u32 as u32));
								v211 = 4u32.wrapping_mul(v190);
								v212 = add_r(v210, splat(v211 as u32));
								v216 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 2])));
								sta_u32(v216, v206, splat(0u32 as u32));
								v219 = ceq_r(splat(v190 as u32), v133);
								v220 = bic_r(v206, v219);
								v223 = bsl_r(v220, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v135.0[r], vdupq_n_s32(-(((v211 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v224 = fla((fp as u64).wrapping_add(15104), 4);
								v393 = (fp as u64).wrapping_add(15104);
								{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v206, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v206, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								v227 = cne_r(v223, splat(15u32 as u32));
								v228 = and_r(v206, v227);
								v229 = any(&v228);
								if v229 {
									'b28: {
										v232 = bic_r(v228, v219);
										v233 = any(&v232);
										if v233 {
											'b31: {
												v244 = ceq_r(v223, splat(14u32 as u32));
												v245 = bic_r(v232, v244);
												v246 = any(&v245);
												if v246 {
													v260 = and_r(v88, clt_r(v223, splat(2u32 as u32)));
													v261 = bic_r(v245, v260);
													v264 = bsl_r(v245, bsl_r(v261, v223, sub_r(splat(1u32 as u32), v223)), v86);
													v267 = v264;
													break 'b31;
												} else {
													v267 = v86;
													break 'b31;
												}
											}
											v268 = bsl_r(v232, v267, v136);
											v249 = v268;
											break 'b28;
										} else {
											v249 = v136;
											break 'b28;
										}
									}
									v250 = i2381b0153df98804(cx, fp.wrapping_add(16384), v228[0], v228[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a8[0], a8[1], a9[0], a9[1], v249[0], v249[1], v393);
									v251 = bsl_r(v228, v250, splat(7u32 as u32));
									v253 = ceq_r(v251, splat(254u32 as u32));
									v254 = and_r(v228, v253);
									v255 = bsl_r(v254, splat(0u32 as u32), v251);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v254, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v254, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v236 = v255;
									break 'b25;
								} else {
									v236 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b34: {
								v238 = ceq_r(v236, splat(1u32 as u32));
								v239 = and_r(v206, v238);
								v240 = bic_r(v206, v238);
								v241 = any(&v239);
								if v241 {
									v270 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v271 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(16384), v239[0], v239[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v212[0], v212[1], v270[0], v270[1], v270[2], v270[3]);
									v273 = cne_r(v271, splat(4294967295u32 as u32));
									v274 = and_r(v239, v273);
									v275 = bic_r(v239, v273);
									v276 = bsl_r(v274, splat(2u32 as u32), v236);
									v282 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v274);
									v283 = bsl_r(v274, v282, splat(0u32 as u32));
									v284 = any(&v275);
									if v284 {
										'b39: {
											v309 = and_r(v275, v219);
											v310 = bic_r(v275, v219);
											v311 = any(&v309);
											if v311 {
												v314 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v384 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v315 = bsl_r(v309, v314, v191);
												v316 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v384 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												{ let v = add_r(v316, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v384 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v309, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v384 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v321 = bsl_r(v309, orr_r(orr_r(v315, splat(64768u32 as u32)), splat(0u32 as u32)), v283);
												(v324, v325) = (v321, v315);
												break 'b39;
											} else {
												(v324, v325) = (v283, v191);
												break 'b39;
											}
										}
										v326 = bsl_r(v310, splat(11u32 as u32), v192);
										v327 = orr_r(v193, v310);
										(v287, v288, v289, v290, v291) = (v276, v326, v327, v324, v325);
										break 'b34;
									} else {
										(v287, v288, v289, v290, v291) = (v276, v192, v193, v283, v191);
										break 'b34;
									}
								} else {
									(v287, v288, v289, v290, v291) = (v236, v192, v193, splat(0u32 as u32), v191);
									break 'b34;
								}
							}
							'b40: {
								v293 = ceq_r(v287, splat(6u32 as u32));
								v294 = and_r(v240, v293);
								v295 = bic_r(v240, v293);
								v297 = cne_r(splat(v190 as u32), v133);
								v298 = and_r(v294, v297);
								v299 = bsl_r(v298, splat(11u32 as u32), v288);
								v300 = orr_r(v289, v298);
								v302 = ceq_r(v287, splat(0u32 as u32));
								v303 = and_r(v295, v302);
								v304 = bsl_r(v303, splat(8u32 as u32), v299);
								v305 = orr_r(v300, v303);
								v306 = bic_r(v206, v305);
								v307 = any(&v306);
								if v307 {
									v329 = ceq_r(v287, splat(2u32 as u32));
									v331 = orr_r(v329, ceq_r(v287, splat(4u32 as u32)));
									v333 = orr_r(v331, ceq_r(v287, splat(5u32 as u32)));
									v336 = orr_r(v333, ceq_r(v287, splat(7u32 as u32)));
									v337 = and_r(v306, v336);
									v340 = bsl_r(v337, orr_r(v194, splat(1u32.wrapping_shl(v190 as u32) as u32)), v194);
									sta_u32(v216, v306, v287);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v306, v290);
									v352 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v353 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									sta_u32(v352, v306, (lo::<2, 4>(v353)));
									v360 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v361 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									sta_u32(v360, v306, (lo::<2, 4>(shr64(v361, (32u64 as u32) % 64))));
									v368 = v340;
									break 'b40;
								} else {
									v368 = v194;
									break 'b40;
								}
							}
							if v307 {
								v370 = v190.wrapping_add(1u32);
								(v189, v190, v191, v192, v193, v194) = (v306, v370, v291, v304, v305, v368);
								continue 'l13;
							} else {
								(v197, v198, v199, v200) = (v305, v291, v368, v304);
								break 'b18;
							}
						} else {
							(v197, v198, v199, v200) = (v193, v191, v194, v192);
							break 'b18;
						}
					} else {
						(v197, v198, v199, v200) = (v193, v191, v194, v192);
						break 'b18;
					}
				}
				v201 = bic_r(v83, v197);
				v202 = any(&v201);
				if v202 {
					sta_u32(v180, v201, v198);
					sta_u32(v186, v201, v199);
					v375 = add_r(a3, splat(8u32 as u32));
					{ let v = add_r(v375, mul_r(splat(4u32 as u32), v154)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v388 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v201, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v388 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v379 = bsl_r(v201, splat(0u32 as u32), v200);
					v103 = v379;
					break 'b11;
				} else {
					v103 = v200;
					break 'b11;
				}
			}
		} else {
			v103 = v82;
			break 'b11;
		}
	}
	return v103;
}

/// `merge_sketch_items`'s chunk of every lane.
pub(super) unsafe fn iae2fa886d8213de5(cx: Cx) {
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
	id12a9d01cab419b4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `probe_order`, called.
pub(super) unsafe extern "C" fn iae392fdc885c65a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v96: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v87: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v168: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v109: i64;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v177: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v120: R<2>;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v152: i64;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v197: i64;
	let mut v201: R<4>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v317: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v163: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v213: R<2>;
	let mut v326: R<2>;
	let mut v327: u32;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v341: bool;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v354: u32;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v258: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v245: R<2>;
	let mut v266: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v284: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = a1;
		v32 = sub64(v30, splat64(((v29 as i64)) as u64));
		v34 = lo::<2, 4>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v36 = add_r(v35, splat(4u32 as u32));
		v39 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v36), 1);
		v40 = add_r(v34, splat(56u32 as u32));
		v41 = add_r(v40, splat(4u32 as u32));
		v44 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v41), 1);
		v45 = a0.wrapping_add(340u64);
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v51 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v35), 1);
		(((v45 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))))[last(&v6)] as u32));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v67 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v59, v40), 1);
			v71 = lo::<2, 4>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v105 = add_r(v71, mul_r(splat(8u32 as u32), v95));
								v108 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v100, v105), 1);
								v109 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4608), v100[0], v100[1], a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, splat64(v109 as u64)), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v148 = add_r(v71, mul_r(splat(8u32 as u32), v124));
									v151 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v143, v148), 1);
									v152 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4608), v143[0], v143[1], a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, splat64(v152 as u64)), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v79 = add_r(v78, splat(4u32 as u32));
		v82 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v6, v79), 1);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = a0.wrapping_add(304u64);
		v87 = (((base_on(&v85, (v86 as u64)) as u64)) as *const u32).read_unaligned();
		v90 = and_r(v83, cge_r(splat(v87 as u32), v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4608), v193[0], v193[1], a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, splat64(((v197 as u64)) as u64)), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v183 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v91, v78), 1);
				v187 = lo::<2, 4>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<2, 4>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v221 = add_r(v187, v208);
									v224 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v217, v221), 1);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = i68adc8756aa593ce(cx, fp.wrapping_add(4608), v228[0], v228[1], a0, v208[0], v208[1], v77[0], v77[1]);
										v234 = bsl_r(v228, ceq_r(v232, splat((0i64 as i32) as u32)), v226);
										v237 = v234;
										break 'b55;
									} else {
										v237 = v226;
										break 'b55;
									}
								}
								v238 = v237;
								v239 = and_r(v217, v238);
								v240 = bsl_r(v239, v208, v209);
								v241 = orr_r(v210, v239);
								v242 = bic_r(v217, v241);
								v243 = any(&v242);
								if v243 {
									v245 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v242, v245, v240, v241);
									continue 'l33;
								} else {
									v213 = v240;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v249 = clt_r(v213, v74);
							v250 = and_r(v91, v249);
							v251 = any(&v250);
							if v251 {
								v254 = add_r(v213, splat(1u32 as u32));
								v255 = bsl_r(v250, v254, v213);
								(v264, v265) = (v250, v255);
								'l61: loop {
									'b69: {
										v266 = any(&v264);
										if v266 {
											v268 = clt_r(v265, v74);
											v269 = v268;
											v270 = and_r(v264, v269);
											v271 = add_r(v187, v265);
											v274 = ld_u8(base_on(&v270, 0u64.wrapping_add((v29 as u64))), ix_on(v270, v271), 1);
											v278 = and_r(v268, ceq_r(v274, v189));
											v279 = and_r(v264, v278);
											v280 = any(&v279);
											if v280 {
												v284 = bsl_r(v279, add_r(v265, splat(1u32 as u32)), v265);
												(v264, v265) = (v279, v284);
												continue 'l61;
											} else {
												(v287, v288) = (v250, v265);
												break 'b69;
											}
										} else {
											(v287, v288) = (v250, v265);
											break 'b69;
										}
									}
									'l69: loop {
										v289 = any(&v287);
										if v289 {
											'b74: {
												v291 = cgt_r(v288, v254);
												v292 = v291;
												v293 = and_r(v287, v292);
												v294 = any(&v293);
												if v294 {
													v298 = { let c0: R<2> = sub_r(v288, splat(1u32 as u32)); i68adc8756aa593ce(cx, fp.wrapping_add(4608), v293[0], v293[1], a0, c0[0], c0[1], v77[0], v77[1]) };
													v300 = bsl_r(v293, cne_r(v298, splat((0i64 as i32) as u32)), v291);
													v303 = v300;
													break 'b74;
												} else {
													v303 = v291;
													break 'b74;
												}
											}
											v304 = v303;
											v305 = and_r(v287, v304);
											v306 = any(&v305);
											if v306 {
												v309 = bsl_r(v305, sub_r(v288, splat(1u32 as u32)), v288);
												(v287, v288) = (v305, v309);
												continue 'l69;
											} else {
												v258 = v288;
												break 'b62;
											}
										} else {
											v258 = v288;
											break 'b62;
										}
									}
								}
							} else {
								v258 = v213;
								break 'b62;
							}
						}
						(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v213)[last(&v91)] as u32));
						(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v258)[last(&v91)] as u32));
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v314, v315, v316) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v317 = any(&v314);
				if v317 {
					v320 = clt_r(v315, v316);
					v321 = and_r(v314, v320);
					v322 = any(&v321);
					if v322 {
						v326 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v315, v316).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v327 = (((v86 as u64)) as *const u32).read_unaligned();
						v328 = ia9249a17b319f503(cx, fp.wrapping_add(4608), v321[0], v321[1], a0, v326[0], v326[1], v327);
						v330 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
						v331 = and_r(v321, v330);
						v332 = bic_r(v321, v330);
						v334 = bsl_r(v331, add_r(v326, splat(1u32 as u32)), v315);
						v335 = bsl_r(v332, v326, v316);
						v336 = bic_r(v321, v168);
						(v314, v315, v316) = (v336, v334, v335);
						continue 'l29;
					} else {
						(v339, v340) = (v169, v315);
						break 'b42;
					}
				} else {
					(v339, v340) = (v169, v315);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v341 = any(&v339);
					if v341 {
						'b58: {
							v348 = clt_r(v340, v39);
							v349 = v348;
							v350 = and_r(v339, v349);
							v351 = any(&v350);
							if v351 {
								v354 = (((v86 as u64)) as *const u32).read_unaligned();
								v355 = ia9249a17b319f503(cx, fp.wrapping_add(4608), v350[0], v350[1], a0, v340[0], v340[1], v354);
								v357 = bsl_r(v350, ceq_r(v355, splat((0i64 as i32) as u32)), v348);
								v360 = v357;
								break 'b58;
							} else {
								v360 = v348;
								break 'b58;
							}
						}
						v361 = v360;
						v362 = and_r(v339, v361);
						v363 = any(&v362);
						if v363 {
							v366 = bsl_r(v362, add_r(v340, splat(1u32 as u32)), v340);
							v367 = bic_r(v362, v168);
							(v339, v340) = (v367, v366);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v315)[last(&v169)] as u32));
				(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v340)[last(&v169)] as u32));
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn iae43cc44ce838c1f(cx: Cx) {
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
	i1143092b0deb44b1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `po_holds`, called.
pub(super) unsafe extern "C" fn iae54731c6d118189(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v51: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v22: R<2>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v12 = i196813c503f4919b(cx, fp.wrapping_add(10752), v3[0], v3[1], a0, a1, a2);
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(9984), 4);
					v51 = (fp as u64).wrapping_add(9984);
					{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v27, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v27, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v33 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(a2 as u32); i27102a7d707ed112(cx, fp.wrapping_add(10752), v27[0], v27[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v15, v51) };
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_passes_more`, called.
pub(super) unsafe extern "C" fn iae70db1c68dac225(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		i0cabbe0a0052c585(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		v22 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v3[0], v3[1], v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `order_open_inner`, called.
pub(super) unsafe extern "C" fn iae94fbc6074d6b55(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
				ifc08821054c945a1(cx, fp.wrapping_add(34816), v104[0], v104[1], v54, v69, v72, v109);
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
						i7b9c3e459c494c42(cx, fp.wrapping_add(34816), v128[0], v128[1], v113);
						ifc08821054c945a1(cx, fp.wrapping_add(34816), v128[0], v128[1], v54, v69, v72, v109);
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

/// `names_of`, called.
pub(super) unsafe extern "C" fn iae95849a80c6baca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v9 = i6da572ae8aebd7b2(cx, fp.wrapping_add(6656), v0[0], v0[1], a0, a1[0], a1[1]);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (fp as u64).wrapping_add(2560);
		v14 = (fp as u64).wrapping_add(7168);
		ia6cc9af71582808e(cx, fp.wrapping_add(5632), v0[0], v0[1], a0, a1[0], a1[1], v13.wrapping_sub(v14));
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v18 = fla((fp as u64).wrapping_add(817), 56);
		v19 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v19, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(816), 56);
		v24 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v25 = v24;
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cge_r(v10, splat(51u32 as u32));
				v30 = v29;
				v31 = and_r(v26, v30);
				v32 = any(&v31);
				if v32 {
					v45 = i55432df9bb2ba9a3(cx, fp.wrapping_add(5632), v31[0], v31[1], a0, a1[0], a1[1]);
					v46 = bsl_r(v31, v45, v29);
					v49 = v46;
					break 'b6;
				} else {
					v49 = v29;
					break 'b6;
				}
			}
			v50 = bsl_r(v26, v49, v24);
			v35 = v50;
			break 'b5;
		} else {
			v35 = v24;
			break 'b5;
		}
	}
	stj_u8(v0, and_r(v35, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(818), 56);
	v39 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = add64(v11, splat64(24u64 as u64)); i8dc546719934a267(cx, fp.wrapping_add(5632), v0[0], v0[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], c1[0], c1[1], c1[2], c1[3]) };
	stj_u8(v0, and_r(v39, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v41 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe extern "C" fn iaeede52f6f082738(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32_o(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32_o(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i0431ce63abcd48a9(cx, fp.wrapping_add(0), v3[0], v3[1], v12, a1, a2[0], a2[1], a3[0], a3[1]);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `po_price_of`, called.
pub(super) unsafe extern "C" fn iaf80ea53a6d32867(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v234: u64;
	let mut v103: R<4>;
	let mut v235: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v236: u64;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v172: R<2>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v237: u64;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v215: R<2>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v223: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	'b3: {
		v2 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v31 = fla((fp as u64).wrapping_add(9472), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(9480), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(9488), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
		v37 = fla((fp as u64).wrapping_add(9496), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
		v39 = fla((fp as u64).wrapping_add(9504), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9504)).wrapping_add(j as u64 * 48)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(9512), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
		v43 = fla((fp as u64).wrapping_add(9516), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
		v45 = i40133d5afc62a953(cx, fp.wrapping_add(15872), v2[0], v2[1], a0, a1, a2[0], a2[1]);
		v46 = fla((fp as u64).wrapping_add(11264), 4);
		v47 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i2dbdfb2fce65f870(cx, fp.wrapping_add(15872), v2[0], v2[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v46[0], v46[1], v46[2], v46[3]) };
		v48 = v27.wrapping_add(1448u32);
		v50 = add_r(splat(v48 as u32), mul_r(splat(4u32 as u32), a2));
		v53 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v50), 1);
		v54 = ceq_r(v53, v47);
		v55 = v27.wrapping_add(936u32);
		v57 = add_r(splat(v55 as u32), mul_r(splat(8u32 as u32), a2));
		v60 = ldg_u64_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v57), 1);
		v61 = ib81f95fc3c1fd05f(cx, fp.wrapping_add(15872), v2[0], v2[1], a0, a1, a2[0], a2[1]);
		v62 = ceq_r(v61, R([vdupq_n_u32(0); 2]));
		v63 = v62;
		v64 = and_r(v2, v63);
		v65 = any(&v64);
		if v65 {
			v67 = ia021af2e60b2df05(cx, fp.wrapping_add(25600), v64[0], v64[1], a0, a1, a2[0], a2[1]);
			v68 = i56aa21fd85eda3c0(cx, fp.wrapping_add(25600), v64[0], v64[1], a0, v30, v67[0], v67[1], 4u32);
			v69 = ic0a97857d6b3c425(cx, fp.wrapping_add(15872), v64[0], v64[1], v28, v68[0], v68[1], v68[2], v68[3]);
			v70 = bsl_r(v64, v69, v62);
			v73 = v70;
			break 'b3;
		} else {
			v73 = v62;
			break 'b3;
		}
	}
	'b6: {
		v74 = v73;
		v75 = and_r(v2, v74);
		v76 = any(&v75);
		if v76 {
			stj_u32(v75, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
			v79 = v54;
			v80 = and_r(v75, v79);
			v81 = bic_r(v75, v79);
			v83 = lt64(v60, splat64(65536u64 as u64));
			v84 = bic_r(v80, v83);
			stj_u64(v75, bsl_w(v81, splat64(65536u64 as u64), bsl_w(v84, splat64(65536u64 as u64), v60)), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v75, orr_r(bsl_r(v81, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
			v91 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			stj_u64(v75, v91, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
			v93 = fla((fp as u64).wrapping_add(14336), 48);
			cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v75, 48);
			v98 = v75;
			break 'b6;
		} else {
			v98 = v15;
			break 'b6;
		}
	}
	v99 = bic_r(v2, v98);
	v100 = any(&v99);
	if v100 {
		'b11: {
			v102 = fla((fp as u64).wrapping_add(12544), 4);
			v234 = (fp as u64).wrapping_add(12544);
			v103 = fla((fp as u64).wrapping_add(12800), 4);
			v235 = (fp as u64).wrapping_add(12800);
			v104 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); if2c8fc3e7ecf0fe1(cx, fp.wrapping_add(15872), v99[0], v99[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], v234, v235) };
			v105 = ceq_r(v104, splat(4294967295u32 as u32));
			v106 = v105;
			v107 = and_r(v99, v106);
			v108 = any(&v107);
			if v108 {
				v111 = ia021af2e60b2df05(cx, fp.wrapping_add(25600), v107[0], v107[1], a0, a1, a2[0], a2[1]);
				v112 = i56aa21fd85eda3c0(cx, fp.wrapping_add(25600), v107[0], v107[1], a0, v30, v111[0], v111[1], 5u32);
				v113 = i40133d5afc62a953(cx, fp.wrapping_add(15872), v107[0], v107[1], a0, a1, a2[0], a2[1]);
				v114 = i89c520f2b19b165a(cx, fp.wrapping_add(15872), v107[0], v107[1], v28, v112[0], v112[1], v112[2], v112[3], v113[0], v113[1]);
				v116 = bsl_r(v107, cne_r(v114, splat(4294967295u32 as u32)), v105);
				v119 = v116;
				break 'b11;
			} else {
				v119 = v105;
				break 'b11;
			}
		}
		v120 = v119;
		v121 = and_r(v99, v120);
		v122 = fla((fp as u64).wrapping_add(14336), 48);
		v123 = add64(splat64(a4 as u64), v122);
		cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v121, 48);
		v125 = orr_r(v98, v121);
		v126 = bic_r(v99, v125);
		v127 = any(&v126);
		if v127 {
			'b18: {
				v129 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v131 = cne_r(v129, splat(4294967295u32 as u32));
				v132 = and_r(v126, v131);
				v133 = bic_r(v126, v131);
				v134 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v135 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v136 = bsl_r(v133, v135, v134);
				v137 = fla((fp as u64).wrapping_add(11520), 4);
				v236 = (fp as u64).wrapping_add(11520);
				v138 = i1e3e3ceafd9b5f29(cx, fp.wrapping_add(15872), v126[0], v126[1], v45[0], v45[1], v47[0], v47[1], v236);
				stj_u32(v126, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
				v140 = i14b934bd3771523b(cx, fp.wrapping_add(15872), v126[0], v126[1], a0, v136[0], v136[1], 0u64, 0u32);
				stj_u64(v126, v140, |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
				v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v144 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = add64(v31, splat64(32u64 as u64)); i3d221e9e7c909c51(cx, fp.wrapping_add(15872), v126[0], v126[1], c0[0], c0[1], c0[2], c0[3], v136[0], v136[1], v138[0], v138[1], v138[2], v138[3], v142[0], v142[1], c1[0], c1[1], c1[2], c1[3]) };
				stj_u64(v126, v144, |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
				v146 = ib81f95fc3c1fd05f(cx, fp.wrapping_add(15872), v126[0], v126[1], a0, a1, a2[0], a2[1]);
				v148 = ceq_r(v146, R([vdupq_n_u32(0); 2]));
				v149 = and_r(v126, v148);
				v150 = any(&v149);
				if v150 {
					'b19: {
						stj_u64(v149, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v149, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						v155 = v54;
						v156 = and_r(v149, v155);
						v157 = any(&v156);
						if v157 {
							v165 = lt64(v60, splat64(65536u64 as u64));
							v166 = bic_r(v156, v165);
							stj_u64(v156, bsl_w(v166, splat64(65536u64 as u64), v60), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v156, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v172 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					stj_u32(v149, orr_r(v172, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v175 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v149, v175, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v149, 48);
					v178 = orr_r(v125, v149);
					v160 = v178;
					break 'b18;
				} else {
					v160 = v125;
					break 'b18;
				}
			}
			v161 = bic_r(v126, v160);
			v162 = any(&v161);
			if v162 {
				'b26: {
					v180 = ld_u64(((fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v181 = fla((fp as u64).wrapping_add(13568), 4);
					v237 = (fp as u64).wrapping_add(13568);
					v182 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i14908e456f720776(cx, fp.wrapping_add(15872), v161[0], v161[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], v136[0], v136[1], v47[0], v47[1], v180[0], v180[1], v180[2], v180[3], v237) };
					v183 = v54;
					v184 = bic_r(v161, v183);
					stj_u64(v161, bsl_w(v184, v182, v60), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
					v187 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					stj_u32(v161, bsl_r(v184, v187, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v190 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = and_r(v161, v192);
					v194 = any(&v193);
					if v194 {
						'b27: {
							v197 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v199 = lt64(splat64(65536u64 as u64), v197);
							v200 = and_r(v193, v199);
							v201 = any(&v200);
							if v201 {
								stj_u64(v200, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v215 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						stj_u32(v193, orr_r(v215, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v204 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v161, v204, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					v206 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v208 = cne_r(v206, splat(0u32 as u32));
					v209 = bic_r(v161, v208);
					v210 = any(&v209);
					if v210 {
						v219 = i79441604e4092ec5(cx, fp.wrapping_add(15872), v209[0], v209[1], a0, a1, a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v182[0], v182[1], v182[2], v182[3]);
						v220 = bsl_w(v209, v219, splat64(18446744073709551615u64 as u64));
						v223 = v220;
						break 'b30;
					} else {
						v223 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v225 = ne64(v223, splat64(18446744073709551615u64 as u64));
					v226 = and_r(v161, v225);
					v227 = any(&v226);
					if v227 {
						stj_u64(v226, v223, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v161, 48);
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
}

/// `sort_items`, called.
pub(super) unsafe extern "C" fn iaf996a846211e6ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = if1872382aa5339e4(cx, fp.wrapping_add(9728), v8[0], v8[1], a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `k0_pass_stmts_items`'s chunk of every lane.
pub(super) unsafe fn iaf9e0d3a40d4b1d8(cx: Cx) {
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
	if981463fcd47540c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_crows`, called.
pub(super) unsafe extern "C" fn iaf9e52f29bd837b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `perm_span`, called.
pub(super) unsafe extern "C" fn iafabe0702869019d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v42: R<4>;
	'b3: {
		v2 = k;
		v8 = add64(a0, splat64(8u64 as u64));
		v9 = add64(a0, splat64(72u64 as u64));
		v10 = iac9239cf03be6074(cx, fp.wrapping_add(2048), v2[0], v2[1], v8[0], v8[1], v8[2], v8[3], a1[0], a1[1], a1[2], a1[3]);
		v11 = fla((fp as u64).wrapping_add(1280), 8);
		zrob((fp as u64).wrapping_add(1280), &v2, 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
		v14 = fla((fp as u64).wrapping_add(1284), 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
		v17 = lda_u32_o(add64(v8, splat64(8u64 as u64)), v2);
		v18 = clt_r(v10, v17);
		v19 = v18;
		v20 = and_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v20[0], v20[1], v8[0], v8[1], v8[2], v8[3], v10[0], v10[1]);
			v25 = bsl_r(v20, eq64(v23, a1), v18);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v18;
			break 'b3;
		}
	}
	'b6: {
		v29 = v28;
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v30[0], v30[1], v9[0], v9[1], v9[2], v9[3], v10[0], v10[1]);
			stj_u32(v30, (lo::<2, 4>(v33)), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
			v37 = { let c0: R<2> = add_r(v10, splat(1u32 as u32)); i9d95321c1ed2d317(cx, fp.wrapping_add(2048), v30[0], v30[1], v9[0], v9[1], v9[2], v9[3], c0[0], c0[1]) };
			stj_u32(v30, (lo::<2, 4>(v37)), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v42 = fla((fp as u64).wrapping_add(1536), 8);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `claim`, called.
pub(super) unsafe extern "C" fn iafc616a39a4e7ff7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i03eb0679bee478b4(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `perm_span`, called.
pub(super) unsafe extern "C" fn iafed985ead08626e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v20: i64;
	let mut v24: i64;
	let mut v28: i64;
	let mut v33: R<4>;
	'b5: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = a0.wrapping_add(72u64);
		v10 = ibfe0bf206cb25718(cx, fp.wrapping_add(2048), v2[0], v2[1], v8, a1);
		v11 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v11 as u64) as *mut u8, 0, 8);
		(((v11 as u64)) as *mut u32).write_unaligned(0u32);
		v14 = (fp as u64).wrapping_add(1284);
		(((v14 as u64)) as *mut u32).write_unaligned(0u32);
		v17 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v10 < v17)) {
			v20 = ie33b54043a1f3105(cx, fp.wrapping_add(2048), v2[0], v2[1], v8, v10);
			if ((v20 == a1)) {
				v24 = ie33b54043a1f3105(cx, fp.wrapping_add(2048), v2[0], v2[1], v9, v10);
				(((v11 as u64)) as *mut u32).write_unaligned(((v24 as u32)));
				v28 = ie33b54043a1f3105(cx, fp.wrapping_add(2048), v2[0], v2[1], v9, v10.wrapping_add(1u32));
				(((v14 as u64)) as *mut u32).write_unaligned(((v28 as u32)));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v33 = fla((fp as u64).wrapping_add(1536), 8);
	cpy(at((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), iota(0), 8), [(v11 as u64); 8], &v2, 8);
	return ;
}

/// `wave_head_settle_inner`, called.
pub(super) unsafe extern "C" fn iaff4d28fedab3037(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v16: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: bool;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v260: u32;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v250: u32;
	let mut v254: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: u32;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v312: u64;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v337: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v357: R<2>;
	let mut v359: u32;
	let mut v363: R<2>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(45568);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(28672), v16[0], v16[1], v69.wrapping_sub(v70));
	v73 = fla((fp as u64).wrapping_add(7936), 176);
	v74 = (l64(v73)[first(&v16) & 7] as u64);
	core::ptr::copy((v74 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v76 = i21caf6f2fed31640(cx, fp.wrapping_add(28672), v16[0], v16[1], a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = i7ae4700ab417ae6a(cx, fp.wrapping_add(28672), v16[0], v16[1], v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v67) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v96 = v95.wrapping_add(360u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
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
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v16, v117);
			v119 = bic_r(v16, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (((v84.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v119[0], v119[1], v69, v123);
				v126 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v119[0], v119[1], v69, v126);
				v129 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v130 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v119[0], v119[1], v69, v129);
				v132 = (((v84.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v119[0], v119[1], v69, v132);
				v135 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v119[0], v119[1], v69, v135);
				v138 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v119[0], v119[1], v69, v138);
				v140 = v136.wrapping_add(324u64);
				v141 = (((v140 as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v141 as u32), v110), splat(3u32 as u32))));
				v148 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v119, v145), 1);
				v150 = cne_r(v148, splat(1610612737u32 as u32));
				v151 = and_r(v119, v150);
				v152 = orr_r(v118, v151);
				v153 = bic_r(v119, v152);
				v154 = any(&v153);
				if v154 {
					'b16: {
						v157 = (((v87 as u64)) as *const u32).read_unaligned();
						v159 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = (((v140 as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v110), splat(0u32 as u32))));
						v167 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v153, v164), 1);
						v168 = ibabb753c96cf243a(cx, fp.wrapping_add(28672), v153[0], v153[1], v124, v167[0], v167[1], v157);
						v169 = { let c0: R<4> = splat64(v124 as u64); i7eb7e211d8525423(cx, fp.wrapping_add(28672), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], v133, v136, v110[0], v110[1], v157) };
						v170 = id9820ac68ecd37ce(cx, fp.wrapping_add(28672), v153[0], v153[1], v124, v133, v136, v110[0], v110[1], v157, v159);
						v171 = v84.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v153[0], v153[1], v69, v172);
						v175 = (((v84.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v153[0], v153[1], v69, v175);
						v178 = (((v84.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v153[0], v153[1], v69, v178);
						v180 = (fp as u64).wrapping_add(22784);
						v181 = (fp as u64).wrapping_add(32256);
						i03e130c56ffe4eeb(cx, fp.wrapping_add(28672), v153[0], v153[1], v84, v173, v176, 5u32, v159, 2u32, v179, v180.wrapping_sub(v181));
						v184 = fla((fp as u64).wrapping_add(22784), 56);
						v185 = (l64(v184)[first(&v153) & 7] as u64);
						core::ptr::copy((v185 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v188 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = cne_r(v169, splat(4294967295u32 as u32));
						v191 = and_r(v153, v190);
						v192 = bic_r(v153, v190);
						v193 = any(&v191);
						if v193 {
							'b17: {
								v196 = ief30f2b80c6643bd(cx, fp.wrapping_add(28672), v191[0], v191[1], v69, v124, v127, v130, v133, v180, v136, v139, v110[0], v110[1], v168[0], v168[1], v170[0], v170[1], v157, v159);
								v197 = add_r(v168, splat(8u32 as u32));
								v200 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v191, v197), 1);
								v201 = ie8e5dfaf4442c868(cx, fp.wrapping_add(28672), v191[0], v191[1], v69, v133, v139, v196[0], v196[1], v200[0], v200[1], v169[0], v169[1]);
								v202 = mul_r(splat(4u32 as u32), v196);
								v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v191, v205), 1);
								v211 = add64(v201, sx64(v208));
								v213 = lt64s(v211, splat64((0i64 as i64) as u64));
								v214 = and_r(v191, v213);
								v215 = any(&v214);
								if v215 {
									v220 = (((v171 as u64)) as *const u32).read_unaligned();
									v221 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v214[0], v214[1], v69, v220);
									{ let mut b = bits(&v214); if b != 0 { let a = [(v221.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v96 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v226 = orr_r(v152, v214);
									v229 = v226;
									break 'b17;
								} else {
									v229 = v152;
									break 'b17;
								}
							}
							v230 = bic_r(v191, v229);
							v231 = any(&v230);
							if v231 {
								v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(2u32 as u32))));
								v237 = add64(splat64(v139 as u64), cat_w(v235, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((v139 as u64))) as *mut u8, v235, 1, v230, (lo::<2, 4>(v201)));
								v240 = eq64(v201, splat64((0i64 as i64) as u64));
								v241 = eq64(v211, splat64((0i64 as i64) as u64));
								v242 = and_r(v240, splat(1));
								v245 = ceq_r(v242, and_r(v241, splat(1)));
								v246 = and_r(v230, v245);
								v247 = any(&v246);
								if v247 {
									v250 = (((v140 as u64)) as *const u32).read_unaligned();
									v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v250 as u32), v110), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v254, 1, v246, splat(1879048190u32 as u32));
									break 'b16;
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
					v218 = any(&v192);
					if v218 {
						'b26: {
							v260 = (((v140 as u64)) as *const u32).read_unaligned();
							v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v260 as u32), v110), splat(2u32 as u32))));
							v267 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v192, v264), 1);
							v269 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v267.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
							v270 = v269;
							v271 = and_r(v192, v270);
							v272 = any(&v271);
							if v272 {
								v275 = i366067f2b175f516(cx, fp.wrapping_add(28672), v271[0], v271[1], v124, v133, v136, v110[0], v110[1], v157);
								v277 = bsl_r(v271, cne_r(v275, splat(4294967295u32 as u32)), v269);
								v280 = v277;
								break 'b26;
							} else {
								v280 = v269;
								break 'b26;
							}
						}
						v281 = v280;
						v282 = and_r(v192, v281);
						v283 = any(&v282);
						if v283 {
							'b33: {
								v285 = i366067f2b175f516(cx, fp.wrapping_add(28672), v282[0], v282[1], v124, v133, v136, v110[0], v110[1], v157);
								v286 = and_r(v170, splat(2147483647u32 as u32));
								v287 = ief30f2b80c6643bd(cx, fp.wrapping_add(28672), v282[0], v282[1], v69, v124, v127, v130, v133, v180, v136, v139, v110[0], v110[1], v168[0], v168[1], v286[0], v286[1], v157, v159);
								v288 = cne_r(v287, splat(4294967295u32 as u32));
								v290 = add_r(splat(v159.wrapping_mul(8u32) as u32), v286);
								v292 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v295 = add_r(add_r(splat(v292 as u32), mul_r(splat(128u32 as u32), v290)), splat(8u32 as u32));
								v298 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v282, v295), 1);
								v299 = cne_r(v298, splat(0u32 as u32));
								v302 = and_r(v299, splat(if ((v188 != 0u32)) { u32::MAX } else { 0 }));
								v303 = and_r(v282, v302);
								v304 = any(&v303);
								if v304 {
									'b34: {
										v307 = ief30f2b80c6643bd(cx, fp.wrapping_add(28672), v303[0], v303[1], v69, v124, v127, v130, v133, v180, v136, v139, v110[0], v110[1], v168[0], v168[1], v170[0], v170[1], v157, v159);
										v308 = add_r(v168, splat(8u32 as u32));
										v311 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v303, v308), 1);
										v312 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v312 as u64) as *mut u8, 176);
										v314 = mul_r(splat(8u32 as u32), v285);
										v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(2u32 as u32))));
										v319 = add64(splat64(v133 as u64), cat_w(v317, R([vdupq_n_u32(0); 2])));
										v320 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v303, v317), 1);
										v321 = i699e1469db748b01(cx, fp.wrapping_add(36352), v303[0], v303[1], v312, v139, v307[0], v307[1], v311[0], v311[1], v320[0], v320[1]);
										v325 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v307), splat(2u32 as u32))));
										v328 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v303, v325), 1);
										v330 = cat_w(sub_r(splat(4294967295u32 as u32), v328), R([vdupq_n_u32(0); 2]));
										v331 = ceq_r(v321, splat(4294967295u32 as u32));
										v332 = v331;
										v333 = bic_r(v303, v332);
										v334 = any(&v333);
										if v334 {
											v343 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v317), 1);
											v346 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
											v349 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v346), 1);
											v351 = { let c0: R<2> = sub_r(v349, splat(1u32 as u32)); if2696be006aa24a7(cx, fp.wrapping_add(28672), v333[0], v333[1], v69, v343[0], v343[1], v321[0], v321[1], c0[0], c0[1]) };
											v353 = bsl_r(v333, lt64s(v351, v330), v331);
											v356 = v353;
											break 'b34;
										} else {
											v356 = v331;
											break 'b34;
										}
									}
									v357 = bsl_r(v303, v356, splat(if false { u32::MAX } else { 0 }));
									v337 = v357;
									break 'b33;
								} else {
									v337 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v339 = orr_r(v288, v337);
							v340 = and_r(v282, v339);
							v341 = any(&v340);
							if v341 {
								v359 = (((v140 as u64)) as *const u32).read_unaligned();
								v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v359 as u32), v110), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v363, 1, v340, splat(1879048191u32 as u32));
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
}

/// `consolidate_open_items_inner`, called.
pub(super) unsafe extern "C" fn ib00f154195c254a6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

